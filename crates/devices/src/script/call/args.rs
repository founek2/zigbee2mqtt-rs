//! The values a script gets: the `device` map, `meta` and `msg`.

use rhai::{Dynamic, Map};
use serde_json::Value as Json;

use super::super::convert::to_dyn;
use crate::{ConvertTarget, MessageType, Meta, Payload, PayloadExt, SetMeta, ZclMessage};
use model::database::DeviceRecord;

/// The `device` map of scripts (`meta.device`, the `device` of an exposes function): herdsman's
/// device fields; `None` is herdsman's dummy device (`{isDummyDevice: true}`, every other field
/// `undefined`), which `bridge/definitions` documents.
pub(super) fn device_json(device: Option<&DeviceRecord>) -> Json {
    let Some(d) = device else {
        return serde_json::json!({"is_dummy_device": true});
    };
    serde_json::json!({
        "ieee_address": d.ieee_addr,
        "network_address": d.nwk_addr,
        "type": d.device_type,
        "model_id": d.model_id,
        "manufacturer_name": d.manuf_name,
        "manufacturer_id": d.manuf_id,
        "power_source": d.power_source,
        "app_version": d.app_version,
        "stack_version": d.stack_version,
        "hw_version": d.hw_version,
        "zcl_version": d.zcl_version,
        "date_code": d.date_code,
        "sw_build_id": d.sw_build_id,
        "meta": d.meta,
        "endpoints": d.ep_list.iter().map(|&id| {
            let ep = d.endpoint(id);
            serde_json::json!({
                "id": id,
                "profile_id": ep.and_then(|e| e.prof_id),
                "device_id": ep.and_then(|e| e.dev_id),
                "input_clusters": ep.map(|e| e.in_cluster_list.as_slice()).unwrap_or_default(),
                "output_clusters": ep.map(|e| e.out_cluster_list.as_slice()).unwrap_or_default(),
            })
        }).collect::<Vec<_>>(),
    })
}

/// The key of an endpoint of an exposes function's `device` that holds its cached attributes
/// (`#{ <cluster>: #{ <attribute>: value } }`), which `cluster_attribute_value(ep, ..)` reads.
pub(in crate::script) const CACHED_ATTRIBUTES: &str = "cached_attributes";

/// `f` on each endpoint map of a `device` map, with the endpoint's ID.
fn each_endpoint(json: &mut Json, device: &DeviceRecord, mut f: impl FnMut(&mut Json, u8)) {
    let endpoints = json["endpoints"].as_array_mut();
    for (ep, id) in endpoints.into_iter().flatten().zip(&device.ep_list) {
        f(ep, *id);
    }
}

/// The `device` map of a script with the cached attributes of each endpoint.
pub(super) fn with_cached_attributes(json: &mut Json, device: &DeviceRecord) {
    each_endpoint(json, device, |ep, id| {
        ep[CACHED_ATTRIBUTES] = cached_attributes(device, id);
    });
}

/// herdsman `endpoint.configuredReportings` on each endpoint of a `device` map: `#{ cluster,
/// attribute, min, max, change }`, the cluster and the attribute by name (an attribute neither
/// herdsman nor the definition knows by its ID).
pub(super) fn with_reportings(
    json: &mut Json,
    device: &DeviceRecord,
    clusters: &protocol::zcl::Clusters,
) {
    each_endpoint(json, device, |ep, id| {
        let records = device
            .endpoint(id)
            .map(|e| e.configured_reportings.as_slice());
        let reportings = records.unwrap_or_default().iter().map(|r| {
            let code = r.extra.get("manufacturerCode").and_then(Json::as_u64);
            let code = code.and_then(|c| u16::try_from(c).ok());
            serde_json::json!({
                "cluster": clusters.cluster_name(r.cluster),
                "attribute": clusters.attribute_name(r.cluster, r.attribute, code),
                "min": r.min,
                "max": r.max,
                "change": r.change,
            })
        });
        ep["configured_reportings"] = Json::Array(reportings.collect());
    });
}

fn cached_attributes(device: &DeviceRecord, endpoint: u8) -> Json {
    let clusters = device.endpoint(endpoint).map(|e| &e.clusters);
    let attributes = clusters
        .into_iter()
        .flatten()
        .filter_map(|(name, c)| Some((name.clone(), c.get("attributes")?.clone())));
    Json::Object(attributes.collect())
}

/// The `meta` map of a `fromZigbee` converter or responder.
pub(super) fn meta_dyn(meta: &Meta) -> Dynamic {
    to_dyn(&Json::Object(meta_map(meta)))
}

/// The `meta` map of a `/set` / `/get` converter: also `message`, `endpoint_name` and `is_group`
/// (a request of a group, herdsman's `Array.isArray(meta.mapped)`).
pub(super) fn set_meta_dyn(set: &SetMeta) -> Dynamic {
    let mut map = meta_map(&set.meta);
    map.set("message", Json::Object(set.message.clone()));
    map.set("endpoint_name", set.endpoint_name);
    map.set("is_group", matches!(set.target, ConvertTarget::Group(_)));
    to_dyn(&Json::Object(map))
}

pub(super) fn meta_map(meta: &Meta) -> serde_json::Map<String, Json> {
    let endpoints: serde_json::Map<String, Json> = meta
        .endpoints
        .resolve(Some(meta.device))
        .into_iter()
        .map(|(n, id)| (n, Json::from(id)))
        .collect();
    let device = device_json(Some(meta.device));
    serde_json::Map::from_iter([
        ("model".into(), Json::from(meta.model)),
        ("options".into(), Json::Object(meta.options.clone())),
        ("state".into(), Json::Object(meta.state.clone())),
        ("endpoints".into(), Json::Object(endpoints)),
        (
            "endpoints_defined".into(),
            meta.endpoints.is_defined().into(),
        ),
        (
            "multi_endpoint".into(),
            meta.endpoints.multi_endpoint.into(),
        ),
        (
            "multi_endpoint_skip".into(),
            meta.endpoints.skip.clone().into(),
        ),
        ("device".into(), device),
        (
            "publish_duplicate_transaction".into(),
            meta.flags.publish_duplicate_transaction.into(),
        ),
    ])
}

pub(super) fn msg_dyn(msg: &ZclMessage, meta: &Meta) -> Dynamic {
    // herdsman hands `raw` messages to converters with the frame as `msg.data`
    let data = if msg.msg_type == MessageType::Raw {
        to_dyn(&serde_json::json!({"raw": msg.raw}))
    } else {
        attribute_values(&msg.data)
    };
    let mut map = to_dyn(&serde_json::json!({
        "cluster": msg.cluster,
        "type": msg.msg_type.to_string(),
        "endpoint": msg.endpoint,
        "endpoint_name": meta.endpoint_name_of(msg),
        "linkquality": msg.linkquality,
        "tsn": msg.tsn,
        "group_id": msg.group_id,
    }))
    .try_cast::<Map>()
    .unwrap_or_default();
    map.insert("data".into(), data);
    if let Some(frame) = msg.frame() {
        map.insert("frame".into(), Dynamic::from_blob(frame.to_vec()));
    }
    map.into()
}

/// The script's `msg.data`: herdsman's `NaN` of a type's non-value (`null` in the message,
/// as JSON has no `NaN`) is a float `NaN`, which scripts compute with as JavaScript does
/// (`NaN / 100` is `NaN`, published as `null`).
fn attribute_values(data: &Payload) -> Dynamic {
    let values: Map = data
        .iter()
        .map(|(key, value)| {
            let value = if value.is_null() {
                Dynamic::from_float(f64::NAN)
            } else {
                to_dyn(value)
            };
            (key.as_str().into(), value)
        })
        .collect();
    values.into()
}
