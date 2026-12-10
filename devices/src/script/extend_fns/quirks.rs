//! Power source, check-in and default response quirks, link quality, custom clusters.

use rhai::{Engine, Map};

use crate::Extend;
use crate::extends::{self};
use crate::script::RhaiResult;
use crate::script::convert::{opt_int, opt_u16, strings, to_json};
use protocol::zcl;
use serde_json::Value as Json;

/// Power source, check-in interval and default response quirks.
pub(super) fn register_quirks(engine: &mut Engine) {
    // m.skipDefaultResponse()
    engine.register_fn("skip_default_response", || Extend {
        skip_default_response: true,
        ..Default::default()
    });
    // m.iasGetPanelStatusResponse({audiblenotif}): the option never applies (see the extend)
    engine.register_fn("ias_get_panel_status_response", || {
        crate::converters::ias_get_panel_status_response()
    });
    engine.register_fn("ias_get_panel_status_response", |_: Map| {
        crate::converters::ias_get_panel_status_response()
    });
    // m.iasArmCommandDefaultResponse()
    engine.register_fn(
        "ias_arm_command_default_response",
        crate::converters::ias_arm_command_default_response,
    );
    engine.register_fn("force_power_source", |p: &str| {
        extends::force_power_source(p)
    });
    // m.linkQuality({reporting, attribute, reportingConfig})
    engine.register_fn("link_quality", || extends::link_quality(None));
    engine.register_fn("link_quality", |m: Map| -> RhaiResult<Extend> {
        if !crate::script::convert::flag(&m, "reporting", false) {
            return Ok(extends::link_quality(None));
        }
        let attribute = m
            .get("attribute")
            .map_or_else(|| "zclVersion".to_string(), ToString::to_string);
        let cfg = super::args::reporting_config(
            m.get("reporting_config"),
            extends::ReportingConfig {
                min: 3600,
                max: 14400,
                change: Some(0.0),
            },
        )?;
        Ok(extends::link_quality(Some((&attribute, cfg))))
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
            let endpoint = opt_int(&m, "endpoint_id", "quirk_add_endpoint_cluster")?
                .ok_or("quirk_add_endpoint_cluster: missing endpoint_id")?;
            let list = |k: &str| m.get(k).map(strings).unwrap_or_default();
            Ok(extends::quirk_add_endpoint_cluster(
                endpoint,
                &list("input_clusters"),
                &list("output_clusters"),
            ))
        },
    );
    engine.register_fn(
        "reconfigure_reportings_on_device_announce",
        extends::reconfigure_reportings_on_device_announce,
    );
    // m.pollControl({longPollInterval, checkinInterval, endpointId = 1})
    engine.register_fn("poll_control", |m: Map| -> RhaiResult<Extend> {
        let int = |k: &str| opt_int(&m, k, "poll_control");
        let long_poll =
            int("long_poll_interval")?.ok_or("poll_control: missing long_poll_interval")?;
        Ok(extends::poll_control(
            long_poll,
            int("checkin_interval")?,
            opt_int(&m, "endpoint_id", "poll_control")?.unwrap_or(1),
        ))
    });
}

/// Custom clusters (`deviceAddCustomCluster`).
pub(super) fn register_custom_clusters(engine: &mut Engine) {
    // deviceAddCustomCluster(name, id, #{ attr: #{ id, type, manufacturer_code, write, min, max } })
    engine.register_fn(
        "custom_cluster",
        |name: &str, id: i64, attrs: Map| -> RhaiResult<Extend> {
            custom_cluster(name, id, attrs, &Map::new())
        },
    );
    // .., #{ manufacturer_code, commands, commands_response }: the cluster's own
    // `manufacturerCode`, and its commands (`commands_from`)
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
        attributes.push(crate::CustomAttribute {
            id: opt_u16(&def, "id").ok_or("custom_cluster: attribute id missing")?,
            name: attr.to_string(),
            data_type,
            manufacturer_code: opt_u16(&def, "manufacturer_code"),
            write: def
                .get("write")
                .and_then(|w| w.as_bool().ok())
                .unwrap_or(false),
            min: def.get("min").and_then(|v| v.as_int().ok()),
            max: def.get("max").and_then(|v| v.as_int().ok()),
        });
    }
    let id = u16::try_from(id).map_err(|_| "cluster id out of range")?;
    Ok(crate::CustomCluster {
        id,
        name: name.into(),
        attributes,
        manufacturer_code: opt_u16(options, "manufacturer_code"),
        commands: commands_from(options, "commands")?,
        commands_response: commands_from(options, "commands_response")?,
    }
    .into())
}

/// herdsman's `commands` / `commandsResponse` of a custom cluster:
/// `#{ name: #{ id, parameters: [#{ name, type, max, .. }], response } }`, the parameters with
/// herdsman's keys (`min`, `max`, `minLen`, `conditions`, ..) and a type number or ZCL type
/// name.
fn commands_from(options: &Map, key: &str) -> RhaiResult<Vec<zcl::Command>> {
    let Some(commands) = options.get(key) else {
        return Ok(vec![]);
    };
    let Json::Object(commands) = to_json(commands) else {
        return Err(format!("custom_cluster: {key} must be a map").into());
    };
    let mut out = vec![];
    for (name, mut c) in commands {
        let Some(command) = c.as_object_mut() else {
            return Err(format!("custom_cluster: command {name} must be a map").into());
        };
        if let Some(id) = command.remove("id") {
            command.insert("ID".into(), id);
        }
        command.insert("name".into(), Json::from(name.as_str()));
        let params = command.get_mut("parameters").and_then(Json::as_array_mut);
        for p in params.into_iter().flatten() {
            if let Some(t) = p.get("type").and_then(Json::as_str) {
                let data_type = zcl::data_type_from_name(t)
                    .ok_or_else(|| format!("custom_cluster: unknown data type '{t}'"))?;
                p["type"] = Json::from(data_type);
            }
        }
        out.push(
            serde_json::from_value(c)
                .map_err(|e| format!("custom_cluster: command {name}: {e}"))?,
        );
    }
    Ok(out)
}
