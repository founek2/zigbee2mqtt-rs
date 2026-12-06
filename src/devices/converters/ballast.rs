//! `fz.lighting_ballast_configuration` / `tz.ballast_config`: the lightingBallastCfg cluster.

use std::sync::Arc;

use serde_json::{Value as Json, json};

use super::{fz, read, write};
use crate::devices::{Action, FromZigbee, GetImpl, Payload, REPORT, SetImpl, SetResult, ToZigbee};

/// Attributes published as they are: (attribute, property).
const PLAIN: [(&str, &str); 11] = [
    ("minLevel", "ballast_minimum_level"),
    ("maxLevel", "ballast_maximum_level"),
    ("powerOnLevel", "ballast_power_on_level"),
    ("powerOnFadeTime", "ballast_power_on_fade_time"),
    ("intrinsicBallastFactor", "ballast_intrinsic_ballast_factor"),
    (
        "ballastFactorAdjustment",
        "ballast_ballast_factor_adjustment",
    ),
    ("lampQuantity", "ballast_lamp_quantity"),
    ("lampType", "ballast_lamp_type"),
    ("lampManufacturer", "ballast_lamp_manufacturer"),
    ("lampRatedHours", "ballast_lamp_rated_hours"),
    ("lampBurnHours", "ballast_lamp_burn_hours"),
];

/// `fz.lighting_ballast_configuration`
pub fn fz_lighting_ballast_configuration() -> FromZigbee {
    fz(
        "lightingBallastCfg",
        REPORT,
        vec![],
        Arc::new(|msg, _| {
            let mut p = Payload::new();
            let bit = |v: &Json, mask: i64| json!(v.as_i64().unwrap_or(0) & mask != 0);
            if let Some(v) = msg.data.get("ballastStatus") {
                p.insert("ballast_status_non_operational".into(), bit(v, 1));
                p.insert("ballast_status_lamp_failure".into(), bit(v, 2));
            }
            // herdsman's order: the plain attributes, the alarm mode, the trip point
            for (attribute, property) in PLAIN {
                if let Some(v) = msg.data.get(attribute) {
                    p.insert(property.into(), v.clone());
                }
            }
            if let Some(v) = msg.data.get("lampAlarmMode") {
                p.insert("ballast_lamp_alarm_lamp_burn_hours".into(), bit(v, 1));
            }
            if let Some(v) = msg.data.get("lampBurnHoursTripPoint") {
                p.insert("ballast_lamp_burn_hours_trip_point".into(), v.clone());
            }
            Some(p)
        }),
    )
}

/// `utils.toCamelCase` of a key: `min_level` -> `minLevel`.
fn camel_case(key: &str) -> String {
    let mut out = String::with_capacity(key.len());
    let mut upper = false;
    for c in key.chars() {
        if c == '_' {
            upper = true;
        } else if upper {
            out.extend(c.to_uppercase());
            upper = false;
        } else {
            out.push(c);
        }
    }
    out
}

/// `tz.ballast_config`: `ballast_config` writes each attribute of the object on its own; the
/// get reads every attribute on its own, failures ignored.
pub fn tz_ballast_config() -> ToZigbee {
    ToZigbee {
        keys: [
            "ballast_config",
            "ballast_minimum_level",
            "ballast_maximum_level",
            "ballast_power_on_level",
        ]
        .map(String::from)
        .to_vec(),
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            let actions = match key {
                // `Object.entries(utils.toCamelCase(value))`
                "ballast_config" => value
                    .as_object()
                    .into_iter()
                    .flatten()
                    .map(|(k, v)| write("lightingBallastCfg", &camel_case(k), v.clone()))
                    .collect(),
                "ballast_minimum_level" => {
                    vec![write("lightingBallastCfg", "minLevel", value.clone())]
                }
                "ballast_maximum_level" => {
                    vec![write("lightingBallastCfg", "maxLevel", value.clone())]
                }
                _ => vec![write("lightingBallastCfg", "powerOnLevel", value.clone())],
            };
            Ok(SetResult {
                actions,
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            let attributes = [
                "ballastStatus",
                "minLevel",
                "maxLevel",
                "powerOnLevel",
                "powerOnFadeTime",
                "intrinsicBallastFactor",
                "ballastFactorAdjustment",
                "lampQuantity",
                "lampType",
                "lampManufacturer",
                "lampRatedHours",
                "lampBurnHours",
                "lampAlarmMode",
                "lampBurnHoursTripPoint",
            ];
            Ok(attributes
                .iter()
                .map(|a| Action::Optional(Box::new(read("lightingBallastCfg", &[a]))))
                .collect())
        }))),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::camel_case;

    #[test]
    fn camel_case_like_herdsman() {
        assert_eq!(camel_case("min_level"), "minLevel");
        assert_eq!(
            camel_case("lamp_burn_hours_trip_point"),
            "lampBurnHoursTripPoint"
        );
        assert_eq!(camel_case("minLevel"), "minLevel");
    }
}
