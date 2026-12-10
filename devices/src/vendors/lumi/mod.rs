//! Xiaomi / Aqara (herdsman-converters `lib/lumi.ts`): the numbered Lumi attributes and the
//! `lumi.fromZigbee.*` converters built on them.

mod actions;
mod alarms;
mod attributes;
mod basic_switch;
mod buffer;
mod curtain;
mod extends;
mod helpers;
mod hold;
mod light;
mod lock;
mod occupancy;
mod opple;
mod outage;
mod p1;
mod panel;
mod segments;
mod settings;
mod switch;
mod vibration;

use anyhow::Result;
use std::sync::Arc;

use serde_json::json;

pub use actions::{fz_action, fz_action_analog, fz_action_command};
pub use alarms::{
    fz_gas_density, fz_gas_sensitivity, fz_smoke, tz_detector, tz_selftest, tz_sensitivity,
};
use attributes::{Cx, numeric_attributes};
pub use basic_switch::{fz_operation_mode_basic, tz_switch_operation_mode_basic};
pub use curtain::{
    ReadPositionOn, fz_curtain_options, fz_curtain_position, fz_curtain_position_tilt,
    fz_curtain_status, read_position_on_report, tz_curtain_hand_open,
    tz_curtain_limits_calibration_zncldj14lm, tz_curtain_options, tz_curtain_position_state,
    tz_curtain_reverse,
};
pub use extends::{
    BatteryArgs, battery, command_mode, fp1e_restart_device, fp1e_spatial_learning, knob_rotation,
    prevent_leave, slider,
};
pub use hold::fz_action_wxkg01lm;
pub use light::{
    fz_bulb_interval, rgb_effect_colors, tz_dimmer_mode, tz_light_power_outage_memory,
};
pub use lock::{fz_door_lock_low_battery, fz_door_lock_report};
pub use occupancy::{illuminance, occupancy, occupancy_illuminance};
pub use opple::{
    fz_action_move, fz_action_move_color_temp, fz_action_step, fz_action_step_color_temp,
    fz_action_stop,
};
pub use outage::outage_count_restore_bind_reporting;
pub use p1::{p1_action, p1_battery, p1_detection_distance};
pub use panel::{fz_smart_panel, tz_smart_panel};
pub use segments::{rgb_effect_segments, segment_colors, t1m_effect};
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
pub use vibration::{tz_vibration_sensitivity, vibration_analog};

use crate::converters::{VoltageToPercentage, fz, num};
use crate::{
    CustomAttribute, CustomCluster, Extend, Fields, FromZigbee, MessageType, Meta, Payload, REPORT,
    RespondImpl, Responder, ZclAction, ZclMessage, number_json,
};
use helpers::lumi;

/// herdsman `lumi.manufacturerCode`
pub const MANUFACTURER_CODE: u16 = 0x115f;

/// `lumiModernExtend.addManuSpecificLumiCluster()`: the named attributes of `manuSpecificLumi`
/// (herdsman's cluster manufacturer code applies to all of them).
pub fn manu_specific_cluster() -> Extend {
    use protocol::zcl::dt;
    let a = CustomAttribute::new;
    Extend {
        custom_clusters: vec![CustomCluster {
            id: 0xfcc0,
            name: "manuSpecificLumi".into(),
            attributes: vec![
                a(0x0009, "mode", dt::UINT8).writable(Some(0xff)),
                a(0x0112, "illuminance", dt::UINT32).writable(Some(0xffff_ffff)),
                a(0x0114, "displayUnit", dt::UINT8).writable(Some(0xff)),
                a(0x0118, "movement", dt::UINT8),
                a(0x0129, "airQuality", dt::UINT8).writable(Some(0xff)),
                a(0x0400, "curtainReverse", dt::BOOL).writable(None),
                a(0x0401, "curtainHandOpen", dt::BOOL).writable(None),
                a(0x0402, "curtainCalibrated", dt::BOOL).writable(None),
            ],
            manufacturer_code: Some(MANUFACTURER_CODE),
            commands: vec![],
            commands_response: vec![],
        }],
        ..Default::default()
    }
}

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
    logged(msg, meta, numeric_attributes(&cx, data))
}

/// The payload of a conversion, `None` (logged) when it failed.
fn logged(msg: &ZclMessage, meta: &Meta, result: Result<Payload>) -> Option<Payload> {
    result
        .inspect_err(|e| {
            tracing::error!("{}: {} conversion failed: {e:#}", meta.model, msg.cluster);
        })
        .ok()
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
        Arc::new(
            move |msg, meta| match buffer::buffer_to_data_object(msg.frame()?) {
                Ok(data) => convert(msg, meta, o, &data),
                Err(e) => logged(msg, meta, Err(e)),
            },
        ),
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
            let contact = msg.data.get_f64("onOff") == Some(0.0);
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
            let p = crate::converters::pressure(msg, meta);
            let v = p.get_f64("pressure")?;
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
            vec![lumi(
                ZclAction::write(
                    "genBasic",
                    vec![(
                        "65520".into(),
                        Some(0x41),
                        json!([0xaa, 0x10, 0x05, 0x41, 0x47, 0x01, 0x01, 0x10, 0x01]),
                    )],
                )
                .endpoint(1),
            )]
        })),
    };
    Extend {
        responders: vec![responder],
        ..Default::default()
    }
}
