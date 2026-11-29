//! `lumi.toZigbee.*` of wall switches and plugs: operation mode, power outage memory, LED
//! settings, mode switch and the power read.

use std::sync::Arc;

use anyhow::{Result, bail};
use serde_json::{Value as Json, json};

use super::MANUFACTURER_CODE;
use super::settings::{lumi_read, lumi_write};
use crate::devices::{Action, GetImpl, Payload, SetImpl, SetResult, ToZigbee, ZclAction};

/// `utils.getFromLookup(value, lookup)` for a lookup with names as keys.
pub(super) fn lookup_name(value: &Json, table: &[(&str, i64)]) -> Result<i64> {
    let found = match value {
        Json::String(s) => [s.clone(), s.to_lowercase(), s.to_uppercase()]
            .iter()
            .find_map(|k| table.iter().find(|(n, _)| n == k).map(|(_, v)| *v)),
        Json::Number(_) => None,
        Json::Bool(_) => bail!("Expected string or number, got: boolean"),
        _ => bail!("Expected string or number, got: object"),
    };
    found.ok_or_else(|| {
        let keys: Vec<&str> = table.iter().map(|(k, _)| *k).collect();
        let v = value
            .as_str()
            .map_or_else(|| value.to_string(), str::to_string);
        anyhow::anyhow!("Key '{v}' not found in: [{}]", keys.join(", "))
    })
}

/// `isObject(value) && value.state != null ? value.state : value`
fn state_or_value(value: &Json) -> &Json {
    value.get("state").filter(|s| !s.is_null()).unwrap_or(value)
}

fn read_no_code(attribute: u16) -> Action {
    Action::Zcl(ZclAction::Read {
        endpoint: None,
        cluster: "manuSpecificLumi".into(),
        attributes: vec![attribute.to_string()],
        manufacturer_code: None,
    })
}

fn write_basic_fff0(bytes: &[u8]) -> Action {
    Action::Zcl(ZclAction::Write {
        endpoint: None,
        cluster: "genBasic".into(),
        attributes: vec![("65520".into(), Some(0x41), json!(bytes))],
        manufacturer_code: Some(MANUFACTURER_CODE),
        disable_response: false,
    })
}

fn state(key: &str, value: &Json) -> Payload {
    Payload::from_iter([(key.to_string(), value.clone())])
}

/// `lumi_switch_operation_mode_opple`: control_relay / decoupled (0x0200). No state is published.
pub fn tz_switch_operation_mode_opple() -> ToZigbee {
    ToZigbee {
        keys: vec!["operation_mode".into()],
        set: Some(SetImpl::Native(Arc::new(|_, value, _| {
            let target = state_or_value(value);
            let code = lookup_name(target, &[("control_relay", 1), ("decoupled", 0)])?;
            Ok(SetResult {
                actions: vec![lumi_write(0x0200, 0x20, json!(code))],
                state: Payload::new(),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![lumi_read(0x0200)])
        }))),
        ..Default::default()
    }
}

/// Models with power outage memory at manuSpecificLumi 0x0201.
const OUTAGE_MEMORY_0201: &[&str] = &[
    "SP-EUC01",
    "ZNCZ04LM",
    "ZNCZ15LM",
    "QBCZ14LM",
    "QBCZ15LM",
    "SSM-U01",
    "SSM-U02",
    "DLKZMK11LM",
    "DLKZMK12LM",
    "WS-EUK01",
    "WS-EUK02",
    "WS-EUK03",
    "WS-EUK04",
    "QBKG17LM",
    "QBKG18LM",
    "QBKG19LM",
    "QBKG20LM",
    "QBKG25LM",
    "QBKG26LM",
    "QBKG27LM",
    "QBKG28LM",
    "QBKG29LM",
    "QBKG30LM",
    "QBKG31LM",
    "QBKG32LM",
    "QBKG33LM",
    "QBKG34LM",
    "QBKG38LM",
    "QBKG39LM",
    "QBKG40LM",
    "QBKG41LM",
    "ZNDDMK11LM",
    "ZNLDP13LM",
    "ZNQBKG31LM",
    "WS-USC02",
    "WS-USC03",
    "WS-USC04",
    "ZNQBKG24LM",
    "ZNQBKG25LM",
    "ZNQBKG26LM",
    "JWDL001A",
    "SSWQD02LM",
    "SSWQD03LM",
    "XDD11LM",
    "XDD12LM",
    "XDD13LM",
    "ZNLDP12LM",
    "ZNXDD01LM",
    "WS-USC01",
];
const Z1: &[&str] = &["ZNQBKG38LM", "ZNQBKG39LM", "ZNQBKG40LM", "ZNQBKG41LM"];

fn outage_memory_set(model: &str, value: &Json) -> Result<Vec<Action>> {
    let on = crate::util::js_truthy(value);
    Ok(if OUTAGE_MEMORY_0201.contains(&model) {
        vec![lumi_write(0x0201, 0x10, json!(u8::from(on)))]
    } else if ["ZNCZ02LM", "QBCZ11LM", "LLKZMK11LM", "QBKG11LM"].contains(&model) {
        let (a, b): (&[u8], &[u8]) = if on {
            (
                &[0xaa, 0x80, 0x05, 0xd1, 0x47, 0x07, 0x01, 0x10, 0x01],
                &[0xaa, 0x80, 0x03, 0xd3, 0x07, 0x08, 0x01],
            )
        } else {
            (
                &[0xaa, 0x80, 0x05, 0xd1, 0x47, 0x09, 0x01, 0x10, 0x00],
                &[0xaa, 0x80, 0x03, 0xd3, 0x07, 0x0a, 0x01],
            )
        };
        vec![write_basic_fff0(a), write_basic_fff0(b)]
    } else if ["ZNCZ11LM", "ZNCZ12LM"].contains(&model) {
        let b: &[u8] = if on {
            &[0xaa, 0x80, 0x05, 0xd1, 0x47, 0x00, 0x01, 0x10, 0x01]
        } else {
            &[0xaa, 0x80, 0x05, 0xd1, 0x47, 0x01, 0x01, 0x10, 0x00]
        };
        vec![write_basic_fff0(b)]
    } else if Z1.contains(&model) {
        let table = [
            ("on", 1),
            ("electric_appliances_on", 0),
            ("electric_appliances_off", 2),
            ("inverted", 3),
        ];
        let code = lookup_name(state_or_value(value), &table)?;
        vec![lumi_write(0x0517, 0x20, json!(code))]
    } else {
        bail!("Not supported")
    })
}

/// `lumi_switch_power_outage_memory`: per model 0x0201, genBasic 0xFFF0 sequences, or the Z1
/// switches' four modes (0x0517).
pub fn tz_switch_power_outage_memory() -> ToZigbee {
    ToZigbee {
        keys: vec!["power_outage_memory".into()],
        set: Some(SetImpl::Native(Arc::new(|key, value, meta| {
            Ok(SetResult {
                actions: outage_memory_set(meta.model, value)?,
                state: state(key, value),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, meta| {
            let model = meta.model;
            // herdsman reads these without the manufacturer code
            Ok(vec![if OUTAGE_MEMORY_0201.contains(&model) {
                read_no_code(0x0201)
            } else if ["ZNCZ02LM", "QBCZ11LM", "ZNCZ11LM", "ZNCZ12LM"].contains(&model) {
                read_no_code(0xfff0)
            } else if Z1.contains(&model) {
                read_no_code(0x0517)
            } else {
                bail!("Not supported")
            }])
        }))),
        ..Default::default()
    }
}

/// `lumi_flip_indicator_light`: OFF / ON (0x00F0).
pub fn tz_flip_indicator_light() -> ToZigbee {
    ToZigbee {
        keys: vec!["flip_indicator_light".into()],
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            let code = lookup_name(value, &[("OFF", 0), ("ON", 1)])?;
            Ok(SetResult {
                actions: vec![lumi_write(0x00f0, 0x20, json!(code))],
                state: state(key, value),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![lumi_read(0x00f0)])
        }))),
        ..Default::default()
    }
}

/// Models with `led_disabled_night` at manuSpecificLumi 0x0203.
const LED_NIGHT_0203: &[&str] = &[
    "ZNCZ04LM",
    "ZNCZ12LM",
    "ZNCZ15LM",
    "QBCZ14LM",
    "QBCZ15LM",
    "QBKG17LM",
    "QBKG18LM",
    "QBKG19LM",
    "QBKG20LM",
    "QBKG25LM",
    "QBKG26LM",
    "QBKG27LM",
    "QBKG28LM",
    "QBKG29LM",
    "QBKG30LM",
    "QBKG31LM",
    "QBKG32LM",
    "QBKG33LM",
    "QBKG34LM",
    "DLKZMK11LM",
    "SSM-U01",
    "WS-EUK01",
    "WS-EUK02",
    "WS-EUK03",
    "WS-EUK04",
    "SP-EUC01",
    "ZNQBKG24LM",
    "ZNQBKG25LM",
    "ZNQBKG26LM",
    "ZNQBKG38LM",
    "ZNQBKG39LM",
    "ZNQBKG40LM",
    "ZNQBKG41LM",
];

/// `lumi_led_disabled_night` (0x0203, or genBasic 0xFFF0 on ZNCZ11LM).
pub fn tz_led_disabled_night() -> ToZigbee {
    ToZigbee {
        keys: vec!["led_disabled_night".into()],
        set: Some(SetImpl::Native(Arc::new(|key, value, meta| {
            let on = crate::util::js_truthy(value);
            let actions = if LED_NIGHT_0203.contains(&meta.model) {
                vec![lumi_write(0x0203, 0x10, json!(u8::from(on)))]
            } else if meta.model == "ZNCZ11LM" {
                let b: &[u8] = if on {
                    &[0xaa, 0x80, 0x05, 0xd1, 0x47, 0x00, 0x03, 0x10, 0x00]
                } else {
                    &[0xaa, 0x80, 0x05, 0xd1, 0x47, 0x01, 0x03, 0x10, 0x01]
                };
                vec![write_basic_fff0(b)]
            } else {
                bail!("Not supported")
            };
            Ok(SetResult {
                actions,
                state: state(key, value),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, meta| {
            if !LED_NIGHT_0203.contains(&meta.model) {
                bail!("Not supported");
            }
            Ok(vec![lumi_read(0x0203)])
        }))),
        ..Default::default()
    }
}

/// `lumi_switch_mode_switch`: anti_flicker_mode / quick_mode (0x0004, uint16).
pub fn tz_switch_mode_switch() -> ToZigbee {
    ToZigbee {
        keys: vec!["mode_switch".into()],
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            let code = lookup_name(value, &[("anti_flicker_mode", 4), ("quick_mode", 1)])?;
            Ok(SetResult {
                actions: vec![lumi_write(0x0004, 0x21, json!(code))],
                state: state(key, value),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![lumi_read(0x0004)])
        }))),
        ..Default::default()
    }
}

/// `lumi_power` (get only): `presentValue` of the endpoint having genAnalogInput, else the
/// addressed one.
pub fn tz_power() -> ToZigbee {
    ToZigbee {
        keys: vec!["power".into()],
        get: Some(GetImpl::Native(Arc::new(|_, meta| {
            // `device.endpoints` in their order
            let endpoint = meta.device.ep_list.iter().copied().find(|id| {
                meta.device
                    .endpoint(*id)
                    .is_some_and(|e| e.in_cluster_list.contains(&0x000c))
            });
            Ok(vec![Action::Zcl(ZclAction::Read {
                endpoint,
                cluster: "genAnalogInput".into(),
                attributes: vec!["presentValue".into()],
                manufacturer_code: None,
            })])
        }))),
        ..Default::default()
    }
}

/// A setting written as the code of its name (`getFromLookup`), state as given.
fn name_setting(
    key: &'static str,
    attribute: u16,
    table: &'static [(&'static str, i64)],
) -> ToZigbee {
    ToZigbee {
        keys: vec![key.into()],
        set: Some(SetImpl::Native(Arc::new(move |key, value, _| {
            let code = lookup_name(value, table)?;
            Ok(SetResult {
                actions: vec![lumi_write(attribute, 0x20, json!(code))],
                state: state(key, value),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(move |_, _| {
            Ok(vec![lumi_read(attribute)])
        }))),
        ..Default::default()
    }
}

/// `lumi_socket_button_lock`: ON locks (0), OFF (1), at 0x0200.
pub fn tz_socket_button_lock() -> ToZigbee {
    name_setting("button_lock", 0x0200, &[("ON", 0), ("OFF", 1)])
}

/// `lumi_button_switch_mode`: relay / relay_and_usb (0x0226).
pub fn tz_button_switch_mode() -> ToZigbee {
    name_setting(
        "button_switch_mode",
        0x0226,
        &[("relay", 0), ("relay_and_usb", 1)],
    )
}

/// `lumi_overload_protection`: watts as a single float (0x020B).
pub fn tz_overload_protection() -> ToZigbee {
    ToZigbee {
        keys: vec!["overload_protection".into()],
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            let Some(v) = value.as_f64() else {
                bail!("'{key}' is not a number, got {value}");
            };
            Ok(SetResult {
                actions: vec![lumi_write(0x020b, 0x39, value.clone())],
                state: state(key, &crate::devices::number_json(v)),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![lumi_read(0x020b)])
        }))),
        ..Default::default()
    }
}

/// `lumi_auto_off` (0x0202, or genBasic 0xFFF0 on ZNCZ11LM).
pub fn tz_auto_off() -> ToZigbee {
    const MODELS: [&str; 3] = ["ZNCZ04LM", "ZNCZ12LM", "SP-EUC01"];
    ToZigbee {
        keys: vec!["auto_off".into()],
        set: Some(SetImpl::Native(Arc::new(|key, value, meta| {
            let on = crate::util::js_truthy(value);
            let actions = if MODELS.contains(&meta.model) {
                vec![lumi_write(0x0202, 0x10, json!(u8::from(on)))]
            } else if meta.model == "ZNCZ11LM" {
                let b: &[u8] = if on {
                    &[0xaa, 0x80, 0x05, 0xd1, 0x47, 0x00, 0x02, 0x10, 0x01]
                } else {
                    &[0xaa, 0x80, 0x05, 0xd1, 0x47, 0x01, 0x02, 0x10, 0x00]
                };
                vec![write_basic_fff0(b)]
            } else {
                bail!("Not supported")
            };
            Ok(SetResult {
                actions,
                state: state(key, value),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, meta| {
            if !MODELS.contains(&meta.model) {
                bail!("Not supported");
            }
            Ok(vec![lumi_read(0x0202)])
        }))),
        ..Default::default()
    }
}

/// `lumi_switch_type`: toggle / momentary (0x000A), lower case.
pub fn tz_switch_type() -> ToZigbee {
    ToZigbee {
        keys: vec!["switch_type".into()],
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            let Some(s) = value.as_str() else {
                bail!("'{key}' is not a string, got {value}");
            };
            let s = s.to_lowercase();
            let code = lookup_name(&json!(s), &[("toggle", 1), ("momentary", 2)])?;
            Ok(SetResult {
                actions: vec![lumi_write(0x000a, 0x20, json!(code))],
                state: state(key, &json!(s)),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![lumi_read(0x000a)])
        }))),
        ..Default::default()
    }
}

/// `lumi_interlock` (set only): genBinaryOutput 0xFF06 with the Lumi manufacturer code.
pub fn tz_interlock() -> ToZigbee {
    ToZigbee {
        keys: vec!["interlock".into()],
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            let on = crate::util::js_truthy(value);
            Ok(SetResult {
                actions: vec![Action::Zcl(ZclAction::Write {
                    endpoint: None,
                    cluster: "genBinaryOutput".into(),
                    attributes: vec![("65286".into(), Some(0x10), json!(u8::from(on)))],
                    manufacturer_code: Some(MANUFACTURER_CODE),
                    disable_response: false,
                })],
                state: state(key, value),
            })
        }))),
        ..Default::default()
    }
}
