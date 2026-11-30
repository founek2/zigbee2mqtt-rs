//! Power source and check-in quirks, custom clusters.

use rhai::{Engine, Map};

use crate::devices::Extend;
use crate::devices::extends::{self};
use crate::devices::script::RhaiResult;
use crate::devices::script::convert::opt_u16;
use crate::protocol::zcl;

/// Power source and check-in interval quirks.
pub(super) fn register_quirks(engine: &mut Engine) {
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
}

/// `m.customLocalTemperatureCalibrationRange({min, max})`: redefines the calibration attribute
/// (herdsman uses the range to validate writes; writes aren't validated here).
pub(super) fn custom_local_temperature_calibration_range() -> Extend {
    Extend {
        custom_clusters: vec![crate::devices::CustomCluster {
            id: 0x0201,
            name: "hvacThermostat".into(),
            attributes: vec![crate::devices::CustomAttribute {
                id: 0x0010,
                name: "localTemperatureCalibration".into(),
                data_type: zcl::dt::INT8,
                manufacturer_code: None,
            }],
        }],
        ..Default::default()
    }
}

/// Custom clusters (`deviceAddCustomCluster`).
pub(super) fn register_custom_clusters(engine: &mut Engine) {
    // deviceAddCustomCluster(name, id, #{ attr: #{ id, type, manufacturer_code } })
    engine.register_fn(
        "custom_cluster",
        |name: &str, id: i64, attrs: Map| -> RhaiResult<Extend> {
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
            Ok(Extend {
                custom_clusters: vec![crate::devices::CustomCluster {
                    id,
                    name: name.into(),
                    attributes,
                }],
                ..Default::default()
            })
        },
    );
}
