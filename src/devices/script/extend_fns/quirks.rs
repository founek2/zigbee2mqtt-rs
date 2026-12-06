//! Power source, check-in and default response quirks, custom clusters.

use rhai::{Engine, Map};

use crate::devices::Extend;
use crate::devices::extends::{self};
use crate::devices::script::RhaiResult;
use crate::devices::script::convert::{opt_u8, opt_u16, strings};
use crate::protocol::zcl;

/// Power source, check-in interval and default response quirks.
pub(super) fn register_quirks(engine: &mut Engine) {
    // m.skipDefaultResponse()
    engine.register_fn("skip_default_response", || Extend {
        skip_default_response: true,
        ..Default::default()
    });
    engine.register_fn("force_power_source", |p: &str| {
        extends::force_power_source(p)
    });
    engine.register_fn("quirk_checkin_interval", |t: i64| {
        extends::quirk_checkin_interval(t.max(0) as u64)
    });
    engine.register_fn("quirk_checkin_interval", |t: &str| -> RhaiResult<Extend> {
        let secs = extends::reporting_time(t).ok_or_else(|| format!("unknown interval '{t}'"))?;
        Ok(extends::quirk_checkin_interval(secs.into()))
    });
    // m.quirkAddEndpointCluster({endpointID, inputClusters, outputClusters})
    engine.register_fn(
        "quirk_add_endpoint_cluster",
        |m: Map| -> RhaiResult<Extend> {
            let endpoint = opt_u8(&m, "endpoint_id")
                .ok_or("quirk_add_endpoint_cluster: missing or invalid endpoint_id")?;
            let list = |k: &str| m.get(k).map(strings).unwrap_or_default();
            Ok(extends::quirk_add_endpoint_cluster(
                endpoint,
                &list("input_clusters"),
                &list("output_clusters"),
            ))
        },
    );
    // m.pollControl({longPollInterval, checkinInterval, endpointId = 1})
    engine.register_fn("poll_control", |m: Map| -> RhaiResult<Extend> {
        let int = |k: &str| -> RhaiResult<Option<u32>> {
            m.get(k)
                .map(|v| {
                    v.as_int()
                        .ok()
                        .and_then(|i| u32::try_from(i).ok())
                        .ok_or_else(|| format!("poll_control: bad {k} '{v}'").into())
                })
                .transpose()
        };
        let long_poll =
            int("long_poll_interval")?.ok_or("poll_control: missing long_poll_interval")?;
        let endpoint = match m.get("endpoint_id") {
            Some(_) => opt_u8(&m, "endpoint_id").ok_or("poll_control: invalid endpoint_id")?,
            None => 1,
        };
        Ok(extends::poll_control(
            long_poll,
            int("checkin_interval")?,
            endpoint,
        ))
    });
}

/// Custom clusters (`deviceAddCustomCluster`).
pub(super) fn register_custom_clusters(engine: &mut Engine) {
    // deviceAddCustomCluster(name, id, #{ attr: #{ id, type, manufacturer_code } })
    engine.register_fn(
        "custom_cluster",
        |name: &str, id: i64, attrs: Map| -> RhaiResult<Extend> {
            custom_cluster(name, id, attrs, &Map::new())
        },
    );
    // .., #{ manufacturer_code }: the cluster's own `manufacturerCode`
    engine.register_fn(
        "custom_cluster",
        |name: &str, id: i64, attrs: Map, options: Map| -> RhaiResult<Extend> {
            custom_cluster(name, id, attrs, &options)
        },
    );
}

fn custom_cluster(name: &str, id: i64, attrs: Map, options: &Map) -> RhaiResult<Extend> {
    let mut attributes = vec![];
    for (attr, def) in attrs {
        let def = def
            .try_cast::<Map>()
            .ok_or("custom_cluster: attributes must be #{ id, type }")?;
        // a type name, or herdsman's `Zcl.DataType` number
        let data_type = match def.get("type") {
            Some(t) if t.is_int() => u8::try_from(t.as_int().unwrap_or_default()).ok(),
            Some(t) => zcl::data_type_from_name(&t.to_string()),
            None => None,
        }
        .ok_or_else(|| format!("unknown data type '{:?}'", def.get("type")))?;
        attributes.push(crate::devices::CustomAttribute {
            id: opt_u16(&def, "id").ok_or("custom_cluster: attribute id missing")?,
            name: attr.to_string(),
            data_type,
            manufacturer_code: opt_u16(&def, "manufacturer_code"),
        });
    }
    let id = u16::try_from(id).map_err(|_| "cluster id out of range")?;
    Ok(crate::devices::CustomCluster {
        id,
        name: name.into(),
        attributes,
        manufacturer_code: opt_u16(options, "manufacturer_code"),
    }
    .into())
}
