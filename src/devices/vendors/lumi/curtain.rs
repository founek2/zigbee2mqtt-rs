//! The Lumi curtain motors (ZNCLDJ11LM / 12LM / 14LM, ZNGZDJ11LM / 16LM): `lumi.fromZigbee.
//! lumi_curtain_*`, `lumi.toZigbee.lumi_curtain_*` and `lumiReadPositionOnReport`.
//!
//! Like herdsman the converters branch on the model. The branches of ZNCLBL01LM (its terminal
//! position bookkeeping, `goToLiftPercentage`) are not ported: that model uses other converters
//! that aren't either.

use std::str::FromStr;
use std::sync::Arc;

use anyhow::{Result, bail};
use serde_json::{Map, Value as Json, json};

use super::MANUFACTURER_CODE;
use crate::devices::converters::{cluster_command, fz, read};
use crate::devices::exposes::{Expose, access, presets};
use crate::devices::extends::invert_cover;
use crate::devices::utils::{assert_number, assert_object, get_from_lookup, table};
use crate::devices::{
    Action, ConvertTarget, Extend, Fields, FromZigbee, GetImpl, MessageType, Meta, Payload,
    PayloadExt, REPORT, RespondImpl, Responder, SetImpl, SetMeta, SetResult, ToZigbee, ZclAction,
    ZclMessage, number_json, precision_round,
};
use crate::js;
use crate::protocol::zcl::dt;
use crate::protocol::zcl::specific::closures_window_covering::Stop;

/// `manufacturerOptions.lumi`
fn lumi(action: ZclAction) -> Action {
    Action::Zcl(action.manufacturer(MANUFACTURER_CODE))
}

/// `entity.write(cluster, {attribute: value})`, the data type from the cluster.
fn write(cluster: &str, attribute: &str, value: Json) -> ZclAction {
    ZclAction::write(cluster, vec![(attribute.into(), None, value)])
}

/// `entity.write("genBasic", {id: {value, type}}, manufacturerOptions.lumi)`
fn basic_write(attribute: u16, data_type: u8, value: Json) -> Action {
    lumi(ZclAction::write(
        "genBasic",
        vec![(attribute.to_string(), Some(data_type), value)],
    ))
}

fn no_groups(set: &SetMeta) -> Result<()> {
    if matches!(set.target, ConvertTarget::Group(_)) {
        bail!("Not supported for groups");
    }
    Ok(())
}

fn open_close(closed: bool) -> Json {
    json!(if closed { "CLOSE" } else { "OPEN" })
}

/// `precisionRound(value, 2)`, NaN (published as null) for a missing value.
fn rounded(v: Option<f64>) -> f64 {
    v.map_or(f64::NAN, |v| precision_round(v, 2))
}

fn number(v: f64) -> Json {
    if v.is_nan() {
        Json::Null
    } else {
        number_json(v)
    }
}

/// `lumi_curtain_position`: `genAnalogOutput.presentValue` is the position (100 open).
pub fn fz_curtain_position() -> FromZigbee {
    fz(
        "genAnalogOutput",
        REPORT,
        vec![presets::invert_cover()],
        Arc::new(|msg, meta| {
            let value = msg.data.get_f64("presentValue");
            if meta.model == "ZNCLDJ12LM"
                && msg.msg_type == MessageType::AttributeReport
                && matches!(value, Some(v) if v == 0.0 || v == 2.0)
            {
                // incorrect reports of the device, read again by `lumiReadPositionOnReport`
                return None;
            }
            let invert = invert_cover(meta);
            let position = rounded(value);
            let position = if invert { 100.0 - position } else { position };
            let closed = if invert {
                position == 100.0
            } else {
                position == 0.0
            };
            let mut p = Payload::new();
            p.set("position", number(position));
            p.set("state", open_close(closed));
            Some(p)
        }),
    )
}

/// `lumi_curtain_position_tilt`: the window covering percentages, 100 for open (unlike
/// `fz.cover_position_tilt`).
pub fn fz_curtain_position_tilt() -> FromZigbee {
    fz(
        "closuresWindowCovering",
        REPORT,
        vec![presets::invert_cover()],
        Arc::new(|msg, meta| Some(position_tilt(msg, meta))),
    )
}

fn position_tilt(msg: &ZclMessage, meta: &Meta) -> Payload {
    let invert = meta.flags.cover_inverted != invert_cover(meta);
    let percent = |key: &str| msg.data.get_f64(key).filter(|v| *v <= 100.0);
    let flip = |v: f64| number_json(if invert { 100.0 - v } else { v });
    let mut p = Payload::new();
    if let Some(v) = percent("currentPositionLiftPercentage") {
        let position = if invert { 100.0 - v } else { v };
        let state = if invert {
            position <= 0.0
        } else {
            position > 0.0
        };
        p.set(&meta.postfix("position", msg), number_json(position));
        p.set(
            &meta.postfix("state", msg),
            json!(if state { "OPEN" } else { "CLOSE" }),
        );
    }
    if let Some(v) = percent("currentPositionTiltPercentage") {
        p.set(&meta.postfix("tilt", msg), flip(v));
    }
    p
}

/// `lumi_curtain_status`: `genMultistateOutput.presentValue` is the motor state.
pub fn fz_curtain_status() -> FromZigbee {
    fz(
        "genMultistateOutput",
        [MessageType::AttributeReport],
        vec![],
        Arc::new(|msg, meta| {
            let value = msg.data.get("presentValue")?;
            let names: &[&str] = match meta.model {
                "ZNCLDJ12LM" | "ZNCLDJ14LM" => &["closing", "opening", "stopped"],
                "ZNJLBL01LM" => &["closing", "opening", "stopped", "blocked"],
                _ => &[],
            };
            // `lookup[value]`: undefined (left out) for an unknown value
            let state = value
                .as_u64()
                .and_then(|v| usize::try_from(v).ok())
                .and_then(|v| names.get(v));
            let mut p = Payload::new();
            if let Some(state) = state {
                p.set("motor_state", *state);
            }
            p.set("running", value.as_f64().is_some_and(|v| v < 2.0));
            Some(p)
        }),
    )
}

/// `lumi_curtain_options` (fromZigbee): the first of the `manuSpecificLumi` curtain flags.
pub fn fz_curtain_options() -> FromZigbee {
    fz(
        "manuSpecificLumi",
        REPORT,
        vec![],
        Arc::new(|msg, _| {
            let is = |v: &Json, n: u64| v.as_u64() == Some(n);
            let mut p = Payload::new();
            if let Some(v) = msg.data.get("curtainHandOpen") {
                p.set("hand_open", is(v, 0));
            } else if let Some(v) = msg.data.get("curtainReverse") {
                p.set("reverse_direction", is(v, 1));
            } else if let Some(v) = msg.data.get("curtainCalibrated") {
                let calibrated = if is(v, 1) {
                    "calibrated"
                } else {
                    "recalibrate"
                };
                p.set("limits_calibration", calibrated);
            } else {
                return None;
            }
            Some(p)
        }),
    )
}

/// `lumi_curtain_position_state`: `state` (open / close / stop) and `position`.
pub fn tz_curtain_position_state() -> ToZigbee {
    ToZigbee {
        keys: vec!["state".into(), "position".into()],
        options: vec![presets::invert_cover()],
        set: Some(SetImpl::Native(Arc::new(position_state_set))),
        get: Some(GetImpl::Native(Arc::new(|_, set| {
            Ok(if set.meta.model == "ZNJLBL01LM" {
                // the device doesn't support reading the position (Koenkk/zigbee2mqtt#23056)
                vec![]
            } else {
                vec![read("genAnalogOutput", &["presentValue"])]
            })
        }))),
        ..Default::default()
    }
}

fn position_state_set(key: &str, value: &Json, set: &SetMeta) -> Result<SetResult> {
    no_groups(set)?;
    let model = set.meta.model;
    let lower = value.as_str().map(str::to_lowercase);
    if key == "state" && lower.as_deref() == Some("stop") {
        let mut actions = vec![if matches!(model, "ZNJLBL01LM" | "ZNCLDJ14LM") {
            Action::Zcl(write("genMultistateOutput", "presentValue", json!(2)))
        } else {
            cluster_command(Stop)
        }];
        if !matches!(model, "ZNCLDJ11LM" | "ZNCLBL01LM") {
            // the curtain doesn't report its position when it stops
            actions.push(read("genAnalogOutput", &["presentValue"]));
        }
        return Ok(SetResult {
            actions,
            state: Payload::new(),
        });
    }
    let value = match lower {
        Some(s) => {
            let lookup = table(&[("open", 100), ("close", 0), ("on", 100), ("off", 0)]);
            get_from_lookup(&json!(s), &lookup)?.clone()
        }
        None => value.clone(),
    };
    let target = assert_number(&value, None)?;
    let position = if invert_cover(&set.meta) {
        100.0 - target
    } else {
        target
    };
    let write = write("genAnalogOutput", "presentValue", number_json(position));
    let mut state = Payload::new();
    // ZNJLBL01LM reads its position back when the motor stops (Koenkk/zigbee2mqtt#33254)
    if model != "ZNJLBL01LM" {
        state.set("position", value);
    }
    Ok(SetResult {
        actions: vec![Action::Zcl(write)],
        state,
    })
}

/// `lumi_curtain_options` (toZigbee): the `options` object of ZNCLDJ11LM / ZNCLDJ12LM.
pub fn tz_curtain_options() -> ToZigbee {
    ToZigbee {
        keys: vec!["options".into()],
        set: Some(SetImpl::Native(Arc::new(options_set))),
        get: Some(GetImpl::Native(Arc::new(|_, set| {
            no_groups(set)?;
            if set.meta.model != "ZNCLDJ11LM" {
                bail!(
                    "lumi_curtain_options get called for not supported model: {}",
                    set.meta.model
                );
            }
            Ok(vec![lumi(ZclAction::read("genBasic", ["1025"]))])
        }))),
        ..Default::default()
    }
}

/// `{reverse_direction: false, hand_open: true, reset_limits: false, ...value}` with the legacy
/// names `auto_close` / `reset_move`.
fn curtain_options(value: &Map<String, Json>) -> Map<String, Json> {
    let mut opts = Map::new();
    opts.set("reverse_direction", false);
    opts.set("hand_open", true);
    opts.set("reset_limits", false);
    for (k, v) in value {
        opts.insert(k.clone(), v.clone());
    }
    let given = |k: &str| value.get(k).filter(|v| !v.is_null()).cloned();
    if let Some(v) = given("auto_close") {
        opts.insert("hand_open".into(), v);
    }
    if let Some(v) = given("reset_move") {
        opts.insert("reset_limits".into(), v);
    }
    opts
}

fn options_set(key: &str, value: &Json, set: &SetMeta) -> Result<SetResult> {
    let value = assert_object(value, None)?;
    no_groups(set)?;
    let mut opts = curtain_options(value);
    let flag = |k: &str| opts.get(k).is_some_and(js::truthy);
    let (reverse, hand_open, reset) = (
        flag("reverse_direction"),
        flag("hand_open"),
        flag("reset_limits"),
    );
    let actions = match set.meta.model {
        "ZNCLDJ12LM" => {
            let mut actions = vec![
                basic_write(65320, dt::BOOL, json!(reverse)),
                basic_write(65321, dt::BOOL, json!(!hand_open)),
            ];
            if reset {
                actions.push(basic_write(65319, dt::BOOL, json!(0)));
            }
            actions
        }
        "ZNCLDJ11LM" => {
            let mut payload = [
                0x07,
                0x00,
                if reset { 0x01 } else { 0x02 },
                0x00,
                u8::from(reverse),
                0x04,
                u8::from(!hand_open),
                0x12,
            ];
            let first = basic_write(1025, dt::CHAR_STR, json!(payload));
            // hand_open needs a second request with a slightly different payload
            payload[2] = 0x08;
            vec![first, basic_write(1025, dt::CHAR_STR, json!(payload))]
        }
        model => bail!("lumi_curtain_options set called for not supported model: {model}"),
    };
    // resetting the limits is an action, not a state
    opts.remove("reset_limits");
    Ok(SetResult {
        actions,
        state: Payload::from_iter([(key.to_string(), Json::Object(opts))]),
    })
}

/// A `manuSpecificLumi` flag: set writes `written(value)`, get reads it; nothing is published.
fn curtain_flag(key: &str, attribute: &'static str, written: fn(bool) -> u8) -> ToZigbee {
    ToZigbee {
        keys: vec![key.into()],
        set: Some(SetImpl::Native(Arc::new(move |_, value, _| {
            let value = json!(written(js::truthy(value)));
            Ok(SetResult {
                actions: vec![lumi(write("manuSpecificLumi", attribute, value))],
                state: Payload::new(),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(move |_, _| {
            Ok(vec![lumi(ZclAction::read("manuSpecificLumi", [attribute]))])
        }))),
        ..Default::default()
    }
}

/// `lumi_curtain_hand_open`: `curtainHandOpen` is 0 when pulling by hand starts the motor.
pub fn tz_curtain_hand_open() -> ToZigbee {
    curtain_flag("hand_open", "curtainHandOpen", |v| u8::from(!v))
}

/// `lumi_curtain_reverse`
pub fn tz_curtain_reverse() -> ToZigbee {
    curtain_flag("reverse_direction", "curtainReverse", u8::from)
}

/// `lumi_curtain_limits_calibration_ZNCLDJ14LM`: recalibrate, or move to an end.
pub fn tz_curtain_limits_calibration_zncldj14lm() -> ToZigbee {
    ToZigbee {
        keys: vec!["limits_calibration".into()],
        options: vec![
            Expose::enumeration(
                "limits_calibration",
                access::ALL,
                ["calibrated", "recalibrate", "open", "close"]
                    .map(|v| json!(v))
                    .to_vec(),
            )
            .with_description("Recalibrate the position limits"),
        ],
        set: Some(SetImpl::Native(Arc::new(|_, value, _| {
            let action = match value.as_str() {
                Some("recalibrate") => {
                    Some(write("manuSpecificLumi", "curtainCalibrated", json!(0)))
                }
                Some("open") => Some(write("genMultistateOutput", "presentValue", json!(1))),
                Some("close") => Some(write("genMultistateOutput", "presentValue", json!(0))),
                _ => None,
            };
            Ok(SetResult {
                actions: action.into_iter().map(lumi).collect(),
                state: Payload::new(),
            })
        }))),
        ..Default::default()
    }
}

/// The `type` of `lumiReadPositionOnReport(type)`: which report makes it read the position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadPositionOn {
    /// any `genAnalogOutput` report (its position is wrong, a read gives the right one)
    AnalogOutput,
    /// a `genMultistateOutput` report of a stopped motor (`presentValue > 1`)
    MultistateOutput,
    /// a `genBasic` report of a stopped motor (attribute 1028 = 0)
    Basic,
}

impl FromStr for ReadPositionOn {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        Ok(match s {
            "genAnalogOutput" => Self::AnalogOutput,
            "genMultistateOutput" => Self::MultistateOutput,
            "genBasic" => Self::Basic,
            _ => bail!("lumiReadPositionOnReport: unknown type '{s}'"),
        })
    }
}

impl ReadPositionOn {
    fn cluster(self) -> &'static str {
        match self {
            Self::AnalogOutput => "genAnalogOutput",
            Self::MultistateOutput => "genMultistateOutput",
            Self::Basic => "genBasic",
        }
    }
}

/// `lumiReadPositionOnReport(type)`: reads `genAnalogOutput.presentValue` (failures only
/// logged) after some reports.
pub fn read_position_on_report(on: ReadPositionOn) -> Extend {
    Extend {
        responders: vec![Responder {
            cluster: on.cluster().into(),
            types: vec![MessageType::AttributeReport],
            respond: RespondImpl::Native(Arc::new(move |msg, meta| {
                let endpoint = match on {
                    // `msg.device.endpoints[0]`
                    ReadPositionOn::AnalogOutput => meta.device.ep_list.first().copied(),
                    ReadPositionOn::MultistateOutput => msg
                        .data
                        .get_f64("presentValue")
                        .is_some_and(|v| v > 1.0)
                        .then_some(1),
                    ReadPositionOn::Basic => msg
                        .data
                        .get("1028")
                        .is_some_and(|v| v.as_f64() == Some(0.0))
                        .then_some(1),
                };
                endpoint
                    .map(|ep| {
                        let read =
                            ZclAction::read("genAnalogOutput", ["presentValue"]).endpoint(ep);
                        Action::Optional(Box::new(Action::Zcl(read)))
                    })
                    .into_iter()
                    .collect()
            })),
        }],
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::curtain_options;

    /// `{...defaults, ...value}` keeps the defaults' order; the legacy names override.
    #[test]
    fn curtain_options_merge() {
        let value = json!({"auto_close": false, "reverse_direction": true});
        let opts = curtain_options(value.as_object().unwrap());
        assert_eq!(
            serde_json::to_string(&opts).unwrap(),
            r#"{"reverse_direction":true,"hand_open":false,"reset_limits":false,"auto_close":false}"#
        );
    }
}
