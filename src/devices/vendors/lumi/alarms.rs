//! The smoke and gas detectors: herdsman `lumi_smoke`, `lumi_gas_density`,
//! `lumi_gas_sensitivity`, `lumi_sensitivity` and `lumi_selftest` (Mijia Honeywell), and the
//! settings of the Aqara smart detectors (`lumi_alarm`, `lumi_buzzer`, ...).

use std::sync::Arc;

use serde_json::{Value as Json, json};

use super::MANUFACTURER_CODE;
use super::settings::{lumi_read, lumi_write};
use crate::devices::converters::{fz, fz_ias_smoke_alarm_1};
use crate::devices::utils::{assert_string, get_from_lookup};
use crate::devices::{
    Action, FromZigbee, FzImpl, GetImpl, MessageType, Payload, SetImpl, SetResult, ToZigbee,
    ZclAction, command_types,
};
use crate::js;

const REPORT_TYPES: [MessageType; 2] = [MessageType::AttributeReport, MessageType::ReadResponse];

/// herdsman `manufacturerOptions.lumi`: the Lumi code without a default response. (herdsman also
/// waits up to 35 s for the sleepy detectors; here the usual request timeout applies.)
fn ias_write(value: u32) -> Action {
    Action::Zcl(
        ZclAction::write(
            "ssIasZone",
            vec![("65521".into(), Some(0x23), json!(value))],
        )
        .manufacturer(MANUFACTURER_CODE)
        .disable_response(true),
    )
}

/// `lumi_smoke`: `fz.ias_smoke_alarm_1` of the zone status, with `test` from bit 1.
pub fn fz_smoke() -> FromZigbee {
    let smoke = fz_ias_smoke_alarm_1().convert;
    fz(
        "ssIasZone",
        command_types(["statusChangeNotification"]),
        vec![],
        Arc::new(move |msg, meta| {
            let status = msg.data.get("zonestatus").cloned().unwrap_or(Json::Null);
            let mut only_status = msg.clone();
            only_status.data = Payload::from_iter([("zonestatus".into(), status.clone())]);
            let FzImpl::Native(smoke) = &smoke else {
                return None;
            };
            let mut p = smoke(&only_status, meta)?;
            let bits = js::to_int32(js::number(&status));
            p.insert("test".into(), json!(bits & (1 << 1) > 0));
            Some(p)
        }),
    )
}

/// `lumi_gas_density`: element 100 of the genBasic Mi struct.
pub fn fz_gas_density() -> FromZigbee {
    fz(
        "genBasic",
        REPORT_TYPES,
        vec![],
        Arc::new(|msg, _| {
            let density = msg
                .data
                .get("65281")
                .filter(|v| js::truthy(v))?
                .get("100")?;
            Some(Payload::from_iter([(
                "gas_density".into(),
                density.clone(),
            )]))
        }),
    )
}

/// `lumi_gas_sensitivity`: ssIasZone `0xFFF0` reads `"0x020<n>..."`, n = 1..3.
pub fn fz_gas_sensitivity() -> FromZigbee {
    fz(
        "ssIasZone",
        REPORT_TYPES,
        vec![],
        Arc::new(|msg, _| {
            let value = msg.data.get("65520")?.as_str()?;
            if !value.starts_with("0x020") {
                return None;
            }
            // `lookup[value.charAt(5)]`: an unknown digit publishes nothing
            let name = match value.chars().nth(5) {
                Some('1') => Some("low"),
                Some('2') => Some("medium"),
                Some('3') => Some("high"),
                _ => None,
            };
            let mut p = Payload::new();
            if let Some(name) = name {
                p.insert("sensitivity".into(), json!(name));
            }
            Some(p)
        }),
    )
}

/// `lumi_sensitivity`: the detector's sensitivity, ssIasZone `0xFFF1`.
pub fn tz_sensitivity() -> ToZigbee {
    let set = SetImpl::Native(Arc::new(|key, value, _| {
        let name = assert_string(value, Some(key))?.to_lowercase();
        let lookup = [
            ("low", json!(0x0401_0000)),
            ("medium", json!(0x0402_0000)),
            ("high", json!(0x0403_0000)),
        ];
        let v = get_from_lookup(&json!(name), &lookup)?;
        let v = u32::try_from(v.as_u64().unwrap_or_default())?;
        Ok(SetResult {
            actions: vec![ias_write(v)],
            state: Payload::from_iter([("sensitivity".into(), json!(name))]),
        })
    }));
    ToZigbee {
        keys: vec!["sensitivity".into()],
        set: Some(set),
        ..Default::default()
    }
}

/// `lumi_selftest`: ssIasZone `0xFFF1` for the Honeywell detectors, else manuSpecificLumi `0x0127`.
pub fn tz_selftest() -> ToZigbee {
    let set = SetImpl::Native(Arc::new(|_, _, set| {
        let action = if ["JTYJ-GD-01LM/BW", "JTQJ-BF-01LM/BW"].contains(&set.meta.model) {
            ias_write(0x0301_0000)
        } else {
            Action::Zcl(
                ZclAction::write(
                    "manuSpecificLumi",
                    vec![("295".into(), Some(0x10), json!(true))],
                )
                .manufacturer(MANUFACTURER_CODE)
                .disable_response(true),
            )
        };
        Ok(SetResult {
            actions: vec![action],
            state: Payload::new(),
        })
    }));
    ToZigbee {
        keys: vec!["selftest".into()],
        set: Some(set),
        ..Default::default()
    }
}

fn get_only(keys: &[&str], attribute: u16) -> ToZigbee {
    ToZigbee {
        keys: keys.iter().map(|k| (*k).to_string()).collect(),
        get: Some(GetImpl::Native(Arc::new(move |_, _| {
            Ok(vec![lumi_read(attribute)])
        }))),
        ..Default::default()
    }
}

/// A `value ? 1 : 0` setting published as given.
fn flag(key: &str, attribute: u16, read: u16) -> ToZigbee {
    ToZigbee {
        keys: vec![key.into()],
        set: Some(SetImpl::Native(Arc::new(move |key, value, _| {
            Ok(SetResult {
                actions: vec![lumi_write(
                    attribute,
                    0x20,
                    json!(u8::from(js::truthy(value))),
                )],
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(move |_, _| {
            Ok(vec![lumi_read(read)])
        }))),
        ..Default::default()
    }
}

/// The getters and settings of the Aqara smart gas / smoke detectors by herdsman name:
/// `lumi_alarm`, `lumi_density`, `lumi_gas_sensitivity`, `lumi_buzzer`, `lumi_buzzer_manual`,
/// `lumi_linkage_alarm`, `lumi_state`, `lumi_power_outage_count`, `lumi_heartbeat_indicator`.
pub fn tz_detector(name: &str) -> Option<ToZigbee> {
    Some(match name {
        "alarm" => get_only(&["gas", "smoke"], 0x013a),
        "density" => get_only(
            &["gas_density", "smoke_density", "smoke_density_dbm"],
            0x013b,
        ),
        "gas_sensitivity" => tz_detector_gas_sensitivity(),
        "buzzer" => tz_buzzer(),
        "buzzer_manual" => ToZigbee {
            keys: vec!["buzzer_manual_alarm".into(), "buzzer_manual_mute".into()],
            get: Some(GetImpl::Native(Arc::new(|key, _| {
                Ok(match key {
                    "buzzer_manual_mute" => vec![lumi_read(0x0126)],
                    "buzzer_manual_alarm" => vec![lumi_read(0x013d)],
                    _ => vec![],
                })
            }))),
            ..Default::default()
        },
        "linkage_alarm" => flag("linkage_alarm", 331, 0x014b),
        "state" => get_only(&["state"], 0x0139),
        "power_outage_count" => get_only(&["power_outage_count"], 0x0002),
        "heartbeat_indicator" => flag("heartbeat_indicator", 316, 0x013c),
        _ => return None,
    })
}

/// `lumi_gas_sensitivity` (toZigbee): the alarm threshold, manuSpecificLumi `0x010C`.
fn tz_detector_gas_sensitivity() -> ToZigbee {
    ToZigbee {
        keys: vec!["gas_sensitivity".into()],
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            let name = assert_string(value, Some(key))?.to_uppercase();
            let lookup = [("15%LEL", json!(1)), ("10%LEL", json!(2))];
            let v = get_from_lookup(&json!(name), &lookup)?.clone();
            Ok(SetResult {
                actions: vec![lumi_write(268, 0x20, v)],
                state: Payload::from_iter([("gas_sensitivity".into(), json!(name))]),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![lumi_read(0x010c)])
        }))),
        ..Default::default()
    }
}

/// `lumi_buzzer`: alarm (15361) or mute (15360), then the manual mute flag `0x0126`.
fn tz_buzzer() -> ToZigbee {
    ToZigbee {
        keys: vec!["buzzer".into()],
        set: Some(SetImpl::Native(Arc::new(|key, value, set| {
            let alarm = assert_string(value, Some(key))?.to_lowercase() == "alarm";
            let attribute = if set.meta.model == "JY-GZ-01AQ" {
                0x013e
            } else {
                0x013f
            };
            Ok(SetResult {
                actions: vec![
                    lumi_write(attribute, 0x23, json!(if alarm { 15361 } else { 15360 })),
                    lumi_write(294, 0x20, json!(u8::from(!alarm))),
                ],
                state: Payload::new(),
            })
        }))),
        ..Default::default()
    }
}
