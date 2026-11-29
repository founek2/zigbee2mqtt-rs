//! `lumi.toZigbee.*` settings written to `manuSpecificLumi` (with the Lumi manufacturer code), and
//! `lumiZigbeeOTA()`.

use std::sync::Arc;

use anyhow::{Result, bail};
use serde_json::{Value as Json, json};

use super::MANUFACTURER_CODE;
use crate::devices::{Action, Extend, GetImpl, Payload, SetImpl, SetResult, ToZigbee, ZclAction};

/// `entity.write("manuSpecificLumi", {attr: {value, type}}, manufacturerOptions.lumi)`
pub(crate) fn lumi_write(attribute: u16, data_type: u8, value: Json) -> Action {
    Action::Zcl(ZclAction::Write {
        endpoint: None,
        cluster: "manuSpecificLumi".into(),
        attributes: vec![(attribute.to_string(), Some(data_type), value)],
        manufacturer_code: Some(MANUFACTURER_CODE),
        disable_response: false,
    })
}

/// `entity.read("manuSpecificLumi", [attr], manufacturerOptions.lumi)`
pub(crate) fn lumi_read(attribute: u16) -> Action {
    Action::Zcl(ZclAction::Read {
        endpoint: None,
        cluster: "manuSpecificLumi".into(),
        attributes: vec![attribute.to_string()],
        manufacturer_code: Some(MANUFACTURER_CODE),
    })
}

fn js_type(v: &Json) -> &'static str {
    match v {
        Json::Number(_) => "number",
        Json::String(_) => "string",
        Json::Bool(_) => "boolean",
        _ => "object",
    }
}

fn js_display(v: &Json) -> String {
    match v {
        Json::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// `utils.assertNumber(value, key)`
fn assert_number(value: &Json, key: &str) -> Result<f64> {
    match value.as_f64() {
        Some(n) => Ok(n),
        None => bail!(
            "'{key}' is not a number, got {} ({})",
            js_type(value),
            js_display(value)
        ),
    }
}

/// A Lumi setting: `set` turns the value into the written value and the published state.
fn setting(
    key: &'static str,
    attribute: u16,
    set: fn(&str, &Json) -> Result<(Json, Json)>,
) -> ToZigbee {
    ToZigbee {
        keys: vec![key.into()],
        set: Some(SetImpl::Native(Arc::new(move |key, value, _| {
            let (written, state) = set(key, value)?;
            Ok(SetResult {
                actions: vec![lumi_write(attribute, 0x20, written)],
                state: Payload::from_iter([(key.to_string(), state)]),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(move |_, _| {
            Ok(vec![lumi_read(attribute)])
        }))),
        ..Default::default()
    }
}

/// `lumi_detection_interval` (0x0102)
pub fn tz_detection_interval() -> ToZigbee {
    setting("detection_interval", 0x0102, |key, value| {
        let v = assert_number(value, key)?;
        Ok((value.clone(), crate::devices::number_json(v)))
    })
}

/// `lumi_motion_sensitivity` (0x010C): low / medium / high
pub fn tz_motion_sensitivity() -> ToZigbee {
    setting("motion_sensitivity", 0x010c, |key, value| {
        let Some(s) = value.as_str() else {
            bail!(
                "'{key}' is not a string, got {} ({})",
                js_type(value),
                js_display(value)
            );
        };
        let s = s.to_lowercase();
        let code = match s.as_str() {
            "low" => 1,
            "medium" => 2,
            "high" => 3,
            _ => bail!("Key '{s}' not found in: [low, medium, high]"),
        };
        Ok((json!(code), json!(s)))
    })
}

/// `lumi_trigger_indicator` (0x0152): the blue LED blinks on motion
pub fn tz_trigger_indicator() -> ToZigbee {
    setting("trigger_indicator", 0x0152, |_, value| {
        let on = crate::util::js_truthy(value);
        Ok((json!(u8::from(on)), value.clone()))
    })
}

/// `lumiZigbeeOTA()`: many Lumi devices support OTA without listing genOta on endpoint 1
/// (zigbee2mqtt#10660), so it is added at configure. The definition still sets `ota: true`.
pub fn zigbee_ota() -> Extend {
    Extend {
        configure: vec![Action::AttachOutputCluster {
            endpoint: 1,
            cluster: "genOta".into(),
        }],
        ..Default::default()
    }
}
