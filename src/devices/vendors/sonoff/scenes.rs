//! Local fast scene configuration (MINI-ZB1GSP / MINI-ZB1GP).

use std::sync::Arc;

use anyhow::{anyhow, bail};
use serde_json::{Value as Json, json};

use crate::devices::converters::fz;
use crate::devices::exposes::{Expose, access};
use crate::devices::{
    Action, Extend, GetImpl, Payload, REPORT, SetImpl, SetResult, ToZigbee, ZclAction, number_json,
};
use crate::protocol::zcl::dt;

use super::CLUSTER;
use super::helpers::{js_number, not_object, read, state, to_int32, u32_le};

/// `sonoffExtend.localFastSceneConfiguration({hasSwitch})`: the `power_protector` scene of
/// attribute `localFastSceneConfiguration` (a ZCL array of bytes).
pub fn local_fast_scene_configuration(has_switch: bool) -> Extend {
    const CURRENT: (f64, f64) = (0.1, 16.0);
    const POWER: (f64, f64) = (2.0, 3840.0);
    const VOLTAGE: (f64, f64) = (85.0, 277.0);
    let numeric = |name: &str, unit: &str, (min, max): (f64, f64), label: Option<&str>| {
        let e = Expose::numeric(name, access::STATE_SET)
            .with_unit(unit)
            .with_value_min(number_json(min))
            .with_value_max(number_json(max));
        match label {
            Some(l) if !has_switch => e.with_label(l),
            _ => e,
        }
    };
    let flag = |name: &str, label: Option<&str>| {
        let e = Expose::binary(name, access::STATE_SET, json!(true), json!(false));
        match label {
            Some(l) if !has_switch => e.with_label(l),
            _ => e,
        }
    };
    let mut expose = Expose::composite("power_protector", "power_protector", access::STATE_SET);
    if !has_switch {
        expose = expose.with_label("Electrical Monitoring");
    }
    expose = expose
        .with_feature(numeric(
            "max_current_protect",
            "A",
            CURRENT,
            Some("Overcurrent Monitoring"),
        ))
        .with_feature(numeric(
            "max_power_protect",
            "W",
            POWER,
            Some("Overpower Monitoring"),
        ))
        .with_feature(flag(
            "max_voltage_protect_enabled",
            Some("Overvoltage Monitoring"),
        ))
        .with_feature(numeric(
            "max_voltage_protect",
            "V",
            VOLTAGE,
            Some("Overvoltage Monitoring"),
        ))
        .with_feature(flag(
            "min_voltage_protect_enabled",
            Some("Undervoltage Monitoring"),
        ))
        .with_feature(numeric(
            "min_voltage_protect",
            "V",
            VOLTAGE,
            Some("Undervoltage Monitoring"),
        ));
    if has_switch {
        expose = expose
            .with_feature(flag("external_switch_only_recovery", None))
            .with_feature(flag("auto_recovery", None));
    }
    let from_zigbee = vec![fz(
        CLUSTER,
        REPORT,
        vec![],
        Arc::new(move |msg, _| {
            let bytes: Vec<u8> = msg
                .data
                .get("localFastSceneConfiguration")?
                .as_array()?
                .iter()
                .map(|b| to_int32(js_number(Some(b))).to_le_bytes()[0])
                .collect();
            if bytes.len() < 3 {
                return None;
            }
            let mut result = Payload::new();
            let mut index = 3;
            while index + 1 < bytes.len() {
                let (scene_type, length) = (bytes[index], usize::from(bytes[index + 1]));
                index += 2;
                let value = &bytes[index.min(bytes.len())..(index + length).min(bytes.len())];
                index += length;
                if scene_type != 0x02 {
                    continue;
                }
                if value.first() != Some(&1) {
                    tracing::error!(
                        "Local fast scene power_protector is reported as disabled. Ignoring disabled state and reporting scene data."
                    );
                }
                let max_voltage = u32_le(value, 10);
                let min_voltage = u32_le(value, 14);
                let milli = |v: u32| number_json(f64::from(v) / 1000.0);
                let mut scene = json!({
                    "max_current_protect": milli(u32_le(value, 1)),
                    "max_power_protect": milli(u32_le(value, 5)),
                    "max_voltage_protect_enabled": max_voltage & 0x8000_0000 != 0,
                    "max_voltage_protect": milli(max_voltage & 0x7fff_ffff),
                    "min_voltage_protect_enabled": min_voltage & 0x8000_0000 != 0,
                    "min_voltage_protect": milli(min_voltage & 0x7fff_ffff),
                });
                if has_switch {
                    scene["external_switch_only_recovery"] = json!(value.get(9) == Some(&1));
                    scene["auto_recovery"] = json!(value.get(18) == Some(&1));
                }
                result.insert("power_protector".into(), scene);
            }
            (!result.is_empty()).then_some(result)
        }),
    )];
    let to_zigbee = vec![ToZigbee {
        keys: vec!["power_protector".into()],
        set: Some(SetImpl::Native(Arc::new(move |key, value, meta| {
            let scene = value.as_object().ok_or_else(|| not_object(key, value))?;
            let boolean = |p: &str| {
                scene
                    .get(p)
                    .and_then(Json::as_bool)
                    .ok_or_else(|| anyhow!("Invalid {key}.{p}, expected boolean"))
            };
            // without the switch, the recovery flags keep their cached value
            let configured = |p: &str| {
                if has_switch {
                    boolean(p)
                } else {
                    Ok(meta
                        .state
                        .get("power_protector")
                        .and_then(|s| s.get(p))
                        .and_then(Json::as_bool)
                        .unwrap_or(false))
                }
            };
            let number = |p: &str| {
                scene
                    .get(p)
                    .and_then(Json::as_f64)
                    .filter(|v| v.is_finite())
                    .ok_or_else(|| anyhow!("Invalid {key}.{p}, expected number"))
            };
            let check = |p: &str, v: f64, (min, max): (f64, f64)| {
                if v < min || v > max {
                    bail!("Invalid {key}.{p}, expected value between {min} and {max}");
                }
                Ok(())
            };
            let max_current = number("max_current_protect")?;
            let max_power = number("max_power_protect")?;
            let max_voltage = number("max_voltage_protect")?;
            let min_voltage = number("min_voltage_protect")?;
            check("max_current_protect", max_current, CURRENT)?;
            check("max_power_protect", max_power, POWER)?;
            check("max_voltage_protect", max_voltage, VOLTAGE)?;
            check("min_voltage_protect", min_voltage, VOLTAGE)?;
            #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let milli = |v: f64| ((v * 1000.0).round() as i64 as u32).to_le_bytes();
            let mut scene_value = vec![1u8];
            scene_value.extend(milli(max_current));
            scene_value.extend(milli(max_power));
            scene_value.push(u8::from(configured("external_switch_only_recovery")?));
            let voltage = |enabled: bool, v: f64| {
                let bits = u32::from_le_bytes(milli(v)) & 0x7fff_ffff;
                (if enabled { 0x8000_0000 } else { 0 } | bits).to_le_bytes()
            };
            scene_value.extend(voltage(
                boolean("max_voltage_protect_enabled")?,
                max_voltage,
            ));
            scene_value.extend(voltage(
                boolean("min_voltage_protect_enabled")?,
                min_voltage,
            ));
            scene_value.push(u8::from(configured("auto_recovery")?));
            scene_value.push(1);
            let mut bytes = vec![0x00, 0x01, 0x01, 0x02, u8::try_from(scene_value.len())?];
            bytes.extend(scene_value);
            let mut state_value = scene.clone();
            state_value.remove("enabled");
            Ok(SetResult {
                actions: vec![Action::Zcl(ZclAction::Write {
                    endpoint: None,
                    cluster: CLUSTER.into(),
                    // by id like herdsman (MINI-ZB1GP's cluster doesn't name it)
                    attributes: vec![(
                        "28694".into(),
                        Some(dt::ARRAY),
                        json!({"elementType": 0x20, "elements": bytes}),
                    )],
                    manufacturer_code: None,
                    disable_response: false,
                })],
                state: state(key, Json::Object(state_value)),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![read(&["localFastSceneConfiguration"])])
        }))),
        ..Default::default()
    }];
    Extend {
        exposes: vec![expose],
        from_zigbee,
        to_zigbee,
        ..Default::default()
    }
}
