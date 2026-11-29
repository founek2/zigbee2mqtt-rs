//! Xiaomi / Aqara (herdsman-converters `lib/lumi.ts`): the numbered Lumi attributes and the
//! `lumi.fromZigbee.*` converters built on them.

mod actions;
mod attributes;
mod basic_switch;
mod buffer;
mod extends;
mod occupancy;
mod opple;
mod panel;
mod settings;
mod switch;

use std::sync::Arc;

use serde_json::json;

pub use actions::{fz_action, fz_action_analog, fz_action_command};
use attributes::{Cx, numeric_attributes};
pub use basic_switch::{fz_operation_mode_basic, tz_switch_operation_mode_basic};
pub use extends::{command_mode, knob_rotation, prevent_leave, slider};
pub use occupancy::{illuminance, occupancy, occupancy_illuminance};
pub use opple::{
    fz_action_move, fz_action_move_color_temp, fz_action_step, fz_action_step_color_temp,
    fz_action_stop,
};
pub use panel::{fz_smart_panel, tz_smart_panel};
pub use settings::{
    tz_click_mode, tz_detection_interval, tz_detection_period, tz_motion_sensitivity,
    tz_operation_mode_opple, tz_trigger_indicator, zigbee_ota,
};
pub use switch::{
    tz_auto_off, tz_button_switch_mode, tz_flip_indicator_light, tz_interlock,
    tz_led_disabled_night, tz_overload_protection, tz_power, tz_socket_button_lock,
    tz_switch_mode_switch, tz_switch_operation_mode_opple, tz_switch_power_outage_memory,
    tz_switch_type,
};

use crate::devices::converters::{VoltageToPercentage, fz, num};
use crate::devices::{
    Action, Extend, FromZigbee, MessageType, Meta, Payload, REPORT, RespondImpl, Responder,
    ZclAction, ZclMessage, number_json,
};

/// herdsman `lumi.manufacturerCode`
pub const MANUFACTURER_CODE: u16 = 0x115f;

/// What the definition tells the Lumi converters: herdsman `model.meta.battery`.
#[derive(Clone, Copy, Debug, Default)]
pub struct LumiOptions {
    /// `meta.battery.voltageToPercentage`: battery percentage from the reported voltage.
    pub voltage_to_percentage: Option<VoltageToPercentage>,
}

/// `numericAttributes2Payload` of a message's data; a conversion error publishes nothing.
fn convert(msg: &ZclMessage, meta: &Meta, o: LumiOptions, data: &Payload) -> Option<Payload> {
    let cx = Cx {
        model: meta.model,
        voltage: o.voltage_to_percentage,
        msg,
        meta,
    };
    match numeric_attributes(&cx, data) {
        Ok(p) => Some(p),
        Err(e) => {
            tracing::error!("{}: {} conversion failed: {e:#}", meta.model, msg.cluster);
            None
        }
    }
}

/// `lumi_basic`: the `genBasic` `0xFF01` / `0xFF02` structs.
pub fn fz_basic(o: LumiOptions) -> FromZigbee {
    fz(
        "genBasic",
        REPORT,
        vec![],
        Arc::new(move |msg, meta| convert(msg, meta, o, &msg.data)),
    )
}

/// `lumi_basic_raw`: raw `genBasic` frames read as a Lumi struct.
pub fn fz_basic_raw(o: LumiOptions) -> FromZigbee {
    fz(
        "genBasic",
        [MessageType::Raw],
        vec![],
        Arc::new(move |msg, meta| {
            let data = buffer::buffer_to_data_object(msg.frame()?)?;
            convert(msg, meta, o, &data)
        }),
    )
}

/// `lumi_specific`: `manuSpecificLumi` attributes.
pub fn fz_specific(o: LumiOptions) -> FromZigbee {
    fz(
        "manuSpecificLumi",
        REPORT,
        vec![],
        Arc::new(move |msg, meta| convert(msg, meta, o, &msg.data)),
    )
}

/// `lumi_power`: `genAnalogInput` `presentValue` as power.
pub fn fz_power() -> FromZigbee {
    fz(
        "genAnalogInput",
        REPORT,
        vec![],
        Arc::new(|msg, _| {
            let power = msg.data.get("presentValue").cloned()?;
            Some(Payload::from_iter([("power".into(), power)]))
        }),
    )
}

/// `lumi_contact`: `genOnOff` 0 is contact.
pub fn fz_contact() -> FromZigbee {
    fz(
        "genOnOff",
        REPORT,
        vec![],
        Arc::new(|msg, _| {
            let contact = msg.data.get("onOff").and_then(serde_json::Value::as_f64) == Some(0.0);
            Some(Payload::from_iter([("contact".into(), json!(contact))]))
        }),
    )
}

/// `lumi_temperature`: non-realistic values are dropped (zigbee2mqtt#798).
pub fn fz_temperature() -> FromZigbee {
    fz(
        "msTemperatureMeasurement",
        REPORT,
        vec![],
        Arc::new(|msg, _| {
            // `undefined / 100` is NaN and fails the range check
            let t = num(&msg.data, "measuredValue")? / 100.0;
            (t > -65.0 && t < 65.0)
                .then(|| Payload::from_iter([("temperature".into(), number_json(t))]))
        }),
    )
}

/// `lumi_pressure`: `fz.pressure` within 500 - 2000 hPa.
pub fn fz_pressure() -> FromZigbee {
    fz(
        "msPressureMeasurement",
        REPORT,
        vec![],
        Arc::new(|msg, meta| {
            let p = crate::devices::converters::pressure(msg, meta);
            let v = p.get("pressure").and_then(serde_json::Value::as_f64)?;
            (v > 500.0 && v < 2000.0).then_some(p)
        }),
    )
}

/// `lumi_on_off`: wall switches use endpoints 4, 5 and 6 for button actions, not the state.
pub fn fz_on_off() -> FromZigbee {
    fz(
        "genOnOff",
        REPORT,
        vec![],
        Arc::new(|msg, meta| {
            let on_off = msg.data.get("onOff")?;
            if [4, 5, 6].contains(&msg.endpoint) {
                return None;
            }
            let state = if on_off.as_f64() == Some(1.0) {
                "ON"
            } else {
                "OFF"
            };
            Some(Payload::from_iter([(
                meta.postfix("state", msg),
                json!(state),
            )]))
        }),
    )
}

/// `lumi_action_multistate`, with the Opple switches' assumed release.
pub fn action_multistate() -> Extend {
    let (fz, responder) = actions::fz_action_multistate();
    Extend {
        from_zigbee: vec![fz],
        responders: vec![responder],
        ..Default::default()
    }
}

/// `lumiPreventReset()`: older buttons ask (genBasic `0xFFF0`) whether to reset, and are told not
/// to by writing the same attribute back with byte 4 `0x47`.
pub fn prevent_reset() -> Extend {
    const ASK: [u8; 5] = [0xaa, 0x10, 0x05, 0x41, 0x87];
    let responder = Responder {
        cluster: "genBasic".into(),
        types: vec![MessageType::AttributeReport],
        respond: RespondImpl::Native(Arc::new(|msg, _| {
            let asks = msg
                .data
                .get("65520")
                .and_then(serde_json::Value::as_array)
                .is_some_and(|b| {
                    b.len() >= ASK.len()
                        && b.iter()
                            .zip(ASK)
                            .all(|(x, y)| x.as_u64() == Some(u64::from(y)))
                });
            if !asks {
                return vec![];
            }
            vec![Action::Zcl(ZclAction::Write {
                endpoint: Some(1),
                cluster: "genBasic".into(),
                attributes: vec![(
                    "65520".into(),
                    Some(0x41),
                    json!([0xaa, 0x10, 0x05, 0x41, 0x47, 0x01, 0x01, 0x10, 0x01]),
                )],
                manufacturer_code: Some(MANUFACTURER_CODE),
                disable_response: false,
            })]
        })),
    };
    Extend {
        responders: vec![responder],
        ..Default::default()
    }
}
