//! `lumi.toZigbee.*` settings written to `manuSpecificLumi` (with the Lumi manufacturer code), and
//! `lumiZigbeeOTA()`.

use std::sync::Arc;

use anyhow::Result;
use serde_json::{Value as Json, json};

use super::MANUFACTURER_CODE;
use crate::devices::utils::assert_number;
use crate::devices::utils::assert_string;
use crate::devices::utils::get_from_lookup;
use crate::devices::{Action, Extend, GetImpl, Payload, SetImpl, SetResult, ToZigbee, ZclAction};
use crate::js;

/// `entity.write("manuSpecificLumi", {attr: {value, type}}, manufacturerOptions.lumi)`
pub(crate) fn lumi_write(attribute: u16, data_type: u8, value: Json) -> Action {
    Action::Zcl(
        ZclAction::write(
            "manuSpecificLumi",
            vec![(attribute.to_string(), Some(data_type), value)],
        )
        .manufacturer(MANUFACTURER_CODE),
    )
}

/// `entity.read("manuSpecificLumi", [attr], manufacturerOptions.lumi)`
pub(crate) fn lumi_read(attribute: u16) -> Action {
    Action::Zcl(
        ZclAction::read("manuSpecificLumi", vec![attribute.to_string()])
            .manufacturer(MANUFACTURER_CODE),
    )
}

/// A Lumi setting: `set` turns the value into the written value and the published state.
fn setting(
    key: &'static str,
    attribute: u16,
    data_type: u8,
    set: fn(&str, &Json) -> Result<(Json, Json)>,
) -> ToZigbee {
    ToZigbee {
        keys: vec![key.into()],
        set: Some(SetImpl::Native(Arc::new(move |key, value, _| {
            let (written, state) = set(key, value)?;
            Ok(SetResult {
                actions: vec![lumi_write(attribute, data_type, written)],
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
    setting("detection_interval", 0x0102, 0x20, |key, value| {
        let v = assert_number(value, Some(key))?;
        Ok((value.clone(), crate::devices::number_json(v)))
    })
}

/// `lumi_detection_period` (0x0000, uint16)
pub fn tz_detection_period() -> ToZigbee {
    setting("detection_period", 0x0000, 0x21, |key, value| {
        let v = assert_number(value, Some(key))?;
        Ok((value.clone(), crate::devices::number_json(v)))
    })
}

/// `lumi_motion_sensitivity` (0x010C): low / medium / high
pub fn tz_motion_sensitivity() -> ToZigbee {
    setting("motion_sensitivity", 0x010c, 0x20, |key, value| {
        let s = assert_string(value, Some(key))?;
        let s = s.to_lowercase();
        let code = *get_from_lookup(&json!(s), &[("low", 1), ("medium", 2), ("high", 3)])?;
        Ok((json!(code), json!(s)))
    })
}

/// `lumi_trigger_indicator` (0x0152): the blue LED blinks on motion
pub fn tz_trigger_indicator() -> ToZigbee {
    setting("trigger_indicator", 0x0152, 0x20, |_, value| {
        let on = js::truthy(value);
        Ok((json!(u8::from(on)), value.clone()))
    })
}

/// `lumi_switch_click_mode`: fast / multi, 0x0286 on the Z1 switches, else 0x0125.
pub fn tz_click_mode() -> ToZigbee {
    fn attribute(model: &str) -> u16 {
        if ["ZNQBKG38LM", "ZNQBKG39LM", "ZNQBKG40LM", "ZNQBKG41LM"].contains(&model) {
            0x0286
        } else {
            0x0125
        }
    }
    ToZigbee {
        keys: vec!["click_mode".into()],
        set: Some(SetImpl::Native(Arc::new(|key, value, set| {
            let code = *get_from_lookup(value, &[("fast", 1), ("multi", 2)])?;
            Ok(SetResult {
                actions: vec![lumi_write(attribute(set.meta.model), 0x20, json!(code))],
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, set| {
            Ok(vec![lumi_read(attribute(set.meta.model))])
        }))),
        ..Default::default()
    }
}

/// `lumi_operation_mode_opple`: `command` (keys send commands, for bindings) or `event`, written
/// to the `mode` attribute of endpoint 1.
pub fn tz_operation_mode_opple() -> ToZigbee {
    ToZigbee {
        keys: vec!["operation_mode".into()],
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            let s = assert_string(value, None)?;
            let mode = s.to_lowercase();
            let code = *get_from_lookup(&json!(mode), &[("command", 0), ("event", 1)])?;
            Ok(SetResult {
                actions: vec![Action::Zcl(
                    ZclAction::write("manuSpecificLumi", vec![("mode".into(), None, json!(code))])
                        .endpoint(1)
                        .manufacturer(MANUFACTURER_CODE),
                )],
                state: Payload::from_iter([(key.to_string(), json!(mode))]),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![Action::Zcl(
                ZclAction::read("manuSpecificLumi", ["mode"])
                    .endpoint(1)
                    .manufacturer(MANUFACTURER_CODE),
            )])
        }))),
        ..Default::default()
    }
}

/// `lumiZigbeeOTA()`: many Lumi devices support OTA without listing genOta on endpoint 1
/// (zigbee2mqtt#10660), so it is added at configure. The definition still sets `ota: true`.
pub fn zigbee_ota() -> Extend {
    Extend {
        configure: vec![Action::AttachCluster {
            side: crate::devices::ClusterSide::Output,
            endpoint: 1,
            cluster: "genOta".into(),
        }],
        ..Default::default()
    }
}
