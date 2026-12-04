//! The Aqara vibration sensor: herdsman `lumi_vibration_analog` and `lumi_vibration_sensitivity`.

use std::sync::Arc;

use serde_json::{Value as Json, json};

use super::MANUFACTURER_CODE;
use crate::devices::converters::{fz, publish_after};
use crate::devices::exposes::{Expose, access, presets};
use crate::devices::utils::{assert_number, calibrate_and_precision_round, get_from_lookup};
use crate::devices::{
    Action, Extend, MessageType, Meta, Payload, RespondImpl, Responder, SetImpl, SetResult,
    ToZigbee, ZclAction, number_json,
};
use crate::js;

const TYPES: [MessageType; 2] = [MessageType::AttributeReport, MessageType::ReadResponse];

fn options() -> Vec<Expose> {
    vec![
        Expose::numeric("vibration_timeout", access::SET)
            .with_value_min(json!(0))
            .with_description(
                "Time in seconds after which vibration is cleared after detecting it (default 90 seconds).",
            ),
        presets::calibration("x", "absolute"),
        presets::calibration("y", "absolute"),
        presets::calibration("z", "absolute"),
    ]
}

fn truthy<'a>(data: &'a Payload, key: &str) -> Option<&'a Json> {
    data.get(key).filter(|v| js::truthy(v))
}

/// `Math.round(Math.atan|acos(..) * 180 / Math.PI)`
fn degrees(radians: f64) -> Json {
    number_json(js::math_round(radians.to_degrees()))
}

/// `1288`: three little endian int16 accelerations, calibrated, and the angles they make.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "Buffer.writeUIntLE(data, 0, 6): the low 48 bits, then int16 reads"
)]
fn axes(raw: &Json, meta: &Meta, p: &mut Payload) -> anyhow::Result<()> {
    let bits = js::number(raw) as u64;
    let axis = |i: u32| f64::from((bits >> (16 * i)) as u16 as i16);
    let calibrate = |v: f64, name: &str| calibrate_and_precision_round(v, meta.options, name);
    let (x, y, z) = (
        calibrate(axis(0), "x")?,
        calibrate(axis(1), "y")?,
        calibrate(axis(2), "z")?,
    );
    p.insert("x_axis".into(), number_json(x));
    p.insert("y_axis".into(), number_json(y));
    p.insert("z_axis".into(), number_json(z));
    p.insert(
        "angle_x".into(),
        degrees((x / (y * y + z * z).sqrt()).atan()),
    );
    p.insert(
        "angle_y".into(),
        degrees((y / (x * x + z * z).sqrt()).atan()),
    );
    p.insert(
        "angle_z".into(),
        degrees((z / (x * x + y * y).sqrt()).atan()),
    );
    let r = (x * x + y * y + z * z).sqrt();
    p.insert("angle_x_absolute".into(), degrees((x / r).acos()));
    p.insert("angle_y_absolute".into(), degrees((y / r).acos()));
    Ok(())
}

fn convert(data: &Payload, meta: &Meta) -> Payload {
    let mut p = Payload::new();
    if let Some(v) = truthy(data, "85") {
        let action = match js::number(v) {
            1.0 => Some("vibration"),
            2.0 => Some("tilt"),
            3.0 => Some("drop"),
            _ => None,
        };
        if let Some(action) = action {
            p.insert("action".into(), json!(action));
        }
        if action == Some("vibration") {
            p.insert("vibration".into(), json!(true));
        }
    }
    if let Some(v) = truthy(data, "1283") {
        p.insert("angle".into(), v.clone());
    }
    if let Some(v) = truthy(data, "1285") {
        // only the first 2 bytes are relevant, byte order swapped
        let d = js::to_int32(js::number(v)) >> 8;
        p.insert(
            "strength".into(),
            json!(((d & 0xff) << 8) | ((d >> 8) & 0xff)),
        );
    }
    if let Some(v) = truthy(data, "1288") {
        // herdsman throws, so nothing of the axes is published
        if let Err(e) = axes(v, meta, &mut p) {
            tracing::error!("Failed to convert the vibration axes: {e:#}");
        }
    }
    p
}

/// `lumi_vibration_analog`: vibration / tilt / drop, strength and the accelerometer; the device
/// reports only a vibration, `vibration: false` follows after `vibration_timeout` (90 s).
pub fn vibration_analog() -> Extend {
    let from_zigbee = fz(
        "closuresDoorLock",
        TYPES,
        options(),
        Arc::new(|msg, meta| Some(convert(&msg.data, meta))),
    );
    let responder = Responder {
        cluster: "closuresDoorLock".into(),
        types: TYPES.to_vec(),
        respond: RespondImpl::Native(Arc::new(|msg, meta| {
            if truthy(&msg.data, "85").map(js::number) != Some(1.0) {
                return vec![];
            }
            let timeout = meta
                .options
                .get("vibration_timeout")
                .filter(|v| !v.is_null())
                .map_or(90.0, js::number);
            let payload = Payload::from_iter([("vibration".into(), json!(false))]);
            publish_after(
                format!("vibration_timer_{}", msg.endpoint),
                timeout,
                payload,
            )
        })),
    };
    Extend {
        from_zigbee: vec![from_zigbee],
        responders: vec![responder],
        ..Default::default()
    }
}

/// `lumi_vibration_sensitivity`: genBasic `0xFF0D`, a name or the raw value (1 highest, 21
/// lowest).
pub fn tz_vibration_sensitivity() -> ToZigbee {
    let set = SetImpl::Native(Arc::new(|_, value, _| {
        let value = match value {
            Json::String(_) => {
                let lookup = [
                    ("low", json!(0x15)),
                    ("medium", json!(0x0b)),
                    ("high", json!(0x01)),
                ];
                get_from_lookup(value, &lookup)?.clone()
            }
            other => other.clone(),
        };
        assert_number(&value, None)?;
        let write = ZclAction::write(
            "genBasic",
            vec![("65293".into(), Some(0x20), value.clone())],
        )
        .manufacturer(MANUFACTURER_CODE)
        .disable_response(true);
        Ok(SetResult {
            actions: vec![Action::Zcl(write)],
            state: Payload::from_iter([("sensitivity".into(), value)]),
        })
    }));
    ToZigbee {
        keys: vec!["sensitivity".into()],
        set: Some(set),
        ..Default::default()
    }
}
