//! Tuya ZCL curtain modules (TS130F and relatives): the Tuya attributes of
//! closuresWindowCovering (`addTuyaClosuresWindowCoveringCluster`), `tuya.fz.cover_options*`,
//! `tuya.tz.cover_calibration` / `cover_reversal` / `moes_cover_calibration`, and TS130F's
//! local position converters with the stale position fix of `_TZ3000_yruungrl`.

use std::collections::HashMap;
use std::sync::Arc;

use anyhow::Result;
use serde_json::{Value as Json, json};

use super::switch::{fz_lookup, tz_lookup};
use crate::database::DeviceRecord;
use crate::devices::converters::{fz, read};
use crate::devices::exposes::{Expose, access};
use crate::devices::extends::{CoverMeta, fz_cover_position_tilt, tz_cover_position_tilt};
use crate::devices::utils::{assert_number, assert_string, get_from_lookup};
use crate::devices::{
    Action, CustomAttribute, CustomCluster, FromZigbee, GetImpl, Meta, NativeExposes, Payload,
    REPORT, RespondImpl, Responder, SetImpl, SetResult, ToZigbee, ZclAction, number_json,
};
use crate::protocol::zcl::dt;

const COVER: &str = "closuresWindowCovering";
/// The B4Z (`_TZ3000_yruungrl`) reports a stale position after some movements.
const STALE_POSITION_MODEL: &str = "_TZ3000_yruungrl";

/// `tuya.clusters.addTuyaClosuresWindowCoveringCluster()`
pub fn cover_cluster() -> CustomCluster {
    let attr = |id: u16, name: &str, data_type: u8| CustomAttribute {
        id,
        name: name.into(),
        data_type,
        manufacturer_code: None,
    };
    CustomCluster {
        id: 0x0102,
        name: COVER.into(),
        attributes: vec![
            attr(0xf000, "tuyaMovingState", dt::ENUM8),
            attr(0xf001, "tuyaCalibration", dt::ENUM8),
            attr(0xf002, "tuyaMotorReversal", dt::ENUM8),
            attr(0xf003, "moesCalibrationTime", dt::UINT16),
            attr(0x8000, "tuyaSwitchType", dt::ENUM8),
        ],
    }
}

fn lookup_name(v: &Json, names: &[(u64, &'static str)]) -> Option<Json> {
    let v = v.as_u64()?;
    names.iter().find(|(k, _)| *k == v).map(|(_, n)| json!(n))
}

/// `tuya.fz.cover_options`: moving state, calibration, motor reversal, calibration time
/// (per endpoint for the two endpoint modules).
pub fn fz_cover_options() -> FromZigbee {
    fz(
        COVER,
        REPORT,
        vec![],
        Arc::new(|msg, meta| {
            let d = &msg.data;
            let mut p = Payload::new();
            // `lookup[value]`: undefined (not published) for an unknown value
            let mut put = |key: &str, v: Option<Json>| {
                p.insert(meta.postfix(key, msg), v.unwrap_or(Json::Null));
            };
            if let Some(v) = d.get("tuyaMovingState") {
                put(
                    "moving",
                    lookup_name(v, &[(0, "UP"), (1, "STOP"), (2, "DOWN")]),
                );
            }
            if let Some(v) = d.get("tuyaCalibration") {
                put("calibration", lookup_name(v, &[(0, "ON"), (1, "OFF")]));
            }
            if let Some(v) = d.get("tuyaMotorReversal") {
                put("motor_reversal", lookup_name(v, &[(0, "OFF"), (1, "ON")]));
            }
            if let Some(v) = d.get("moesCalibrationTime").and_then(Json::as_f64) {
                let two_endpoints = matches!(
                    meta.device.manuf_name.as_deref(),
                    Some("_TZ3000_cet6ch1r" | "_TZ3000_5iixzdo7")
                );
                let key = match (two_endpoints, msg.endpoint) {
                    (true, 1) => "calibration_time_to_open",
                    (true, 2) => "calibration_time_to_close",
                    (true, _) => "calibration_time_undefined",
                    (false, _) => "calibration_time",
                };
                put(key, Some(number_json(v / 10.0)));
            }
            p.retain(|_, v| !v.is_null());
            Some(p)
        }),
    )
}

/// `tuya.fz.cover_options_2`: calibration time in 1/100 s, motor reversal.
pub fn fz_cover_options_2() -> FromZigbee {
    fz(
        COVER,
        REPORT,
        vec![],
        Arc::new(|msg, meta| {
            let d = &msg.data;
            let mut p = Payload::new();
            if let Some(v) = d.get("moesCalibrationTime").and_then(Json::as_f64) {
                p.insert(
                    meta.postfix("calibration_time", msg),
                    number_json(v / 100.0),
                );
            }
            if let Some(v) = d
                .get("tuyaMotorReversal")
                .and_then(|v| lookup_name(v, &[(0, "OFF"), (1, "ON")]))
            {
                p.insert(meta.postfix("motor_reversal", msg), v);
            }
            Some(p)
        }),
    )
}

/// `tuya.fz.backlight_mode_off_on` (genOnOff `tuyaBacklightSwitch`)
pub fn fz_backlight_mode_off_on() -> FromZigbee {
    fz_lookup(
        "genOnOff",
        "tuyaBacklightSwitch",
        "backlight_mode",
        &[(0, "OFF"), (1, "ON")],
        false,
    )
}

/// `tuya.fz.switch_type_curtain` (manuSpecificTuya3 `switchType`)
pub fn fz_switch_type_curtain() -> FromZigbee {
    fz_lookup(
        "manuSpecificTuya3",
        "switchType",
        "switch_type_curtain",
        &[
            (0, "flip-switch"),
            (1, "sync-switch"),
            (2, "button-switch"),
            (3, "button2-switch"),
        ],
        false,
    )
}

/// `tuya.tz.switch_type_curtain`
pub fn tz_switch_type_curtain() -> ToZigbee {
    tz_lookup(
        "switch_type_curtain",
        "manuSpecificTuya3",
        "switchType",
        &[
            ("flip-switch", 0),
            ("sync-switch", 1),
            ("button-switch", 2),
            ("button2-switch", 3),
        ],
    )
}

fn write(attribute: &str, value: Json, endpoint: Option<u8>) -> Action {
    let a = ZclAction::write(COVER, vec![(attribute.into(), None, value)]);
    Action::Zcl(match endpoint {
        Some(ep) => a.endpoint(ep),
        None => a,
    })
}

fn read_on(attribute: &str, endpoint: Option<u8>) -> Action {
    let a = ZclAction::read(COVER, [attribute]);
    Action::Zcl(match endpoint {
        Some(ep) => a.endpoint(ep),
        None => a,
    })
}

fn calibration_set(key: &str, value: &Json) -> Result<SetResult> {
    // the `_to_close` keys address endpoint 2
    let endpoint = key.ends_with("_to_close").then_some(2);
    if key.starts_with("calibration_time") {
        let v = assert_number(value, Some(key))?;
        return Ok(SetResult {
            actions: vec![write(
                "moesCalibrationTime",
                number_json(v * 10.0),
                endpoint,
            )],
            state: Payload::from_iter([(key.to_string(), value.clone())]),
        });
    }
    let s = assert_string(value, Some(key))?.to_uppercase();
    let lookup = [("ON".to_string(), 0), ("OFF".to_string(), 1)];
    let calibration = *get_from_lookup(&json!(s), &lookup)?;
    Ok(SetResult {
        actions: vec![write("tuyaCalibration", json!(calibration), endpoint)],
        state: Payload::from_iter([(key.to_string(), json!(s))]),
    })
}

/// `tuya.tz.cover_calibration`
pub fn tz_cover_calibration() -> ToZigbee {
    ToZigbee {
        keys: [
            "calibration",
            "calibration_to_open",
            "calibration_to_close",
            "calibration_time",
            "calibration_time_to_open",
            "calibration_time_to_close",
        ]
        .map(String::from)
        .to_vec(),
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            calibration_set(key, value)
        }))),
        get: Some(GetImpl::Native(Arc::new(|key, _| {
            let endpoint = key.ends_with("_to_close").then_some(2);
            let attribute = if key.starts_with("calibration_time") {
                "moesCalibrationTime"
            } else {
                "tuyaCalibration"
            };
            Ok(vec![read_on(attribute, endpoint)])
        }))),
        ..Default::default()
    }
}

/// `tuya.tz.cover_reversal`
pub fn tz_cover_reversal() -> ToZigbee {
    ToZigbee {
        keys: vec!["motor_reversal".into()],
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            let s = assert_string(value, Some(key))?.to_uppercase();
            let lookup = [("ON".to_string(), 1), ("OFF".to_string(), 0)];
            let reversal = *get_from_lookup(&json!(s), &lookup)?;
            Ok(SetResult {
                actions: vec![write("tuyaMotorReversal", json!(reversal), None)],
                state: Payload::from_iter([("motor_reversal".to_string(), json!(s))]),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![read(COVER, &["tuyaMotorReversal"])])
        }))),
        ..Default::default()
    }
}

/// `tuya.tz.moes_cover_calibration`
pub fn tz_moes_cover_calibration() -> ToZigbee {
    ToZigbee {
        keys: vec!["calibration_time".into()],
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            let v = assert_number(value, Some(key))?;
            Ok(SetResult {
                actions: vec![write("moesCalibrationTime", number_json(v * 10.0), None)],
                state: Payload::from_iter([("calibration_time".to_string(), value.clone())]),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![read(COVER, &["moesCalibrationTime"])])
        }))),
        ..Default::default()
    }
}

// --- TS130F ---------------------------------------------------------------------------------

/// `globalStore` `ts130f_position` of an endpoint: where a movement started, its target (when
/// commanded), the last position reported while moving and its raw value.
#[derive(Clone, Debug, Default)]
struct Movement {
    start: Option<f64>,
    target: Option<f64>,
    position: Option<f64>,
    raw: Option<Json>,
}

#[derive(Default)]
struct Ts130fState {
    moves: HashMap<u8, Movement>,
    /// raw positions to write back (the stale position correction), per endpoint
    corrections: HashMap<u8, Json>,
}

fn with_state<T>(meta: &Meta, f: impl FnOnce(&mut Ts130fState) -> T) -> T {
    meta.store
        .with(&meta.device.ieee_addr, "ts130f_position", f)
}

fn is_stale_model(dev: &DeviceRecord) -> bool {
    dev.manuf_name.as_deref() == Some(STALE_POSITION_MODEL)
}

/// `fzLocal.TS130F_cover_position_tilt`: `fz.cover_position_tilt`, and on `_TZ3000_yruungrl` a
/// STOP report repeating the start position is corrected to the position reported while moving
/// (the device is told the corrected position by [`ts130f_correction_responder`]).
pub fn fz_ts130f_cover_position(cm: CoverMeta) -> FromZigbee {
    let inner = fz_cover_position_tilt(cm);
    let crate::devices::FzImpl::Native(convert) = inner.convert.clone() else {
        unreachable!("fz.cover_position_tilt is native");
    };
    FromZigbee {
        convert: crate::devices::FzImpl::Native(Arc::new(move |msg, meta| {
            let mut result = convert(msg, meta)?;
            let property = meta.postfix("position", msg);
            let position = result.get(&property).and_then(Json::as_f64);
            let moving = msg.data.get("tuyaMovingState").and_then(Json::as_u64);
            let (Some(position), Some(moving)) = (position, moving) else {
                return Some(result);
            };
            if !is_stale_model(meta.device) {
                return Some(result);
            }
            let ep = msg.endpoint;
            let current = meta.state.get(&property).and_then(Json::as_f64);
            let raw = msg.data.get("currentPositionLiftPercentage").cloned();
            let corrected = with_state(meta, |s| {
                if moving != 1 {
                    let moved = s.moves.entry(ep).or_default();
                    if moved.target.is_none() || Some(position) == moved.target {
                        moved.start = moved.start.or(current);
                        moved.position = Some(position);
                        moved.raw = raw;
                    }
                    return None;
                }
                let moved = s.moves.remove(&ep)?;
                let (to, raw) = (moved.position?, moved.raw.filter(Json::is_number)?);
                if Some(position) == moved.start && position != to {
                    s.corrections.insert(ep, raw);
                    return Some(to);
                }
                None
            });
            if let Some(to) = corrected {
                tracing::debug!("Correcting stale position {position} to {to}");
                result.insert(property, number_json(to));
                let state = if to == 0.0 { "CLOSE" } else { "OPEN" };
                result.insert(meta.postfix("state", msg), json!(state));
            }
            Some(result)
        })),
        ..inner
    }
}

/// Writes the corrected position back to the device: it keeps reporting the stale one otherwise.
pub fn ts130f_correction_responder() -> Responder {
    Responder {
        cluster: COVER.into(),
        types: REPORT.to_vec(),
        respond: RespondImpl::Native(Arc::new(|msg, meta| {
            with_state(meta, |s| s.corrections.remove(&msg.endpoint))
                .map(|raw| {
                    vec![Action::Optional(Box::new(write(
                        "currentPositionLiftPercentage",
                        raw,
                        Some(msg.endpoint),
                    )))]
                })
                .unwrap_or_default()
        })),
    }
}

/// `tzLocal.TS130F_cover_position_tilt`: remembers where a commanded movement of
/// `_TZ3000_yruungrl` starts and where it goes.
pub fn tz_ts130f_cover_position(cm: CoverMeta) -> ToZigbee {
    let mut tz = tz_cover_position_tilt(cm);
    let Some(SetImpl::Native(inner)) = tz.set.take() else {
        unreachable!("tz.cover_position_tilt is native");
    };
    tz.set = Some(SetImpl::Native(Arc::new(move |key, value, meta| {
        let start = meta.state.get("position").and_then(Json::as_f64);
        if is_stale_model(meta.device)
            && key == "position"
            && let (Some(target), Some(start)) = (value.as_f64(), start)
        {
            let ep = meta
                .endpoint_name
                .and_then(|n| meta.endpoints.id_of(Some(meta.device), n))
                .or_else(|| meta.device.ep_list.first().copied())
                .unwrap_or(1);
            with_state(meta, |s| {
                s.moves.insert(
                    ep,
                    Movement {
                        start: Some(start),
                        target: Some(target),
                        ..Default::default()
                    },
                );
            });
        }
        inner(key, value, meta)
    })));
    tz
}

fn binary(name: &str) -> Expose {
    Expose::binary(name, access::ALL, json!("ON"), json!("OFF"))
}

/// The device dependent exposes of TS130F (and of its white labels).
pub fn ts130f_exposes() -> NativeExposes {
    Arc::new(|device, _| {
        let manuf = device.and_then(|d| d.manuf_name.as_deref()).unwrap_or("");
        let seconds = |name: &str, a: i64| Expose::numeric(name, a).with_unit("s");
        let mut exps = vec![
            Expose::cover().with_cover_feature("position"),
            Expose::enumeration(
                "moving",
                access::STATE,
                vec![json!("UP"), json!("STOP"), json!("DOWN")],
            ),
            binary("motor_reversal"),
        ];
        if [
            "_TZ3000_yruungrl",
            "_TZ3210_dwytrmda",
            "_TZ3210_xbpt8ewc",
            "_TZ3000_vw8pawxa",
        ]
        .contains(&manuf)
        {
            exps.extend([
                binary("calibration"),
                seconds("calibration_time", access::ALL),
            ]);
        } else if ["_TZ3000_cet6ch1r", "_TZ3000_5iixzdo7"].contains(&manuf) {
            exps.extend([
                binary("calibration_to_open"),
                binary("calibration_to_close"),
                seconds("calibration_time_to_open", access::ALL),
                seconds("calibration_time_to_close", access::ALL),
            ]);
        } else {
            exps.extend([
                binary("calibration"),
                seconds("calibration_time", access::STATE),
            ]);
        }
        if ![
            "_TZ3000_e3vhyirx",
            "_TZ3000_5iixzdo7",
            "_TZ3000_yruungrl",
            "_TZ3210_dwytrmda",
            "_TZ3210_xbpt8ewc",
        ]
        .contains(&manuf)
        {
            exps.push(
                Expose::enumeration(
                    "indicator_mode",
                    access::ALL,
                    vec![json!("off"), json!("off/on"), json!("on/off"), json!("on")],
                )
                .with_description("LED indicator mode")
                .with_category("config"),
            );
            exps.push(
                binary("backlight_mode")
                    .with_description("Mode of the backlight")
                    .with_category("config"),
            );
        }
        let curtain = |values: &[&str]| {
            Expose::enumeration(
                "switch_type_curtain",
                access::ALL,
                values.iter().map(|v| json!(v)).collect(),
            )
            .with_description("External switch type")
        };
        if ["_TZ3000_5iixzdo7", "_TZ3210_mldzab8w"].contains(&manuf) {
            exps.push(
                curtain(&[
                    "flip-switch",
                    "sync-switch",
                    "button-switch",
                    "button2-switch",
                ])
                .with_category("config"),
            );
        } else if manuf == "_TZ3000_yruungrl" {
            exps.push(curtain(&["flip-switch", "sync-switch", "button-switch"]));
        }
        exps
    })
}

/// `tuya.modernExtend.tuyaCoverSwitchType()`: closuresWindowCovering `tuyaSwitchType`.
pub fn cover_switch_type() -> crate::devices::Extend {
    use crate::devices::extends::{AttributeArgs, enum_lookup};
    enum_lookup(
        AttributeArgs {
            name: "switch_type".into(),
            cluster: COVER.into(),
            attribute: "tuyaSwitchType".into(),
            data_type: None,
            description: "Type of the installed switch".into(),
            access: access::ALL,
            reporting: None,
            entity_category: Some("config".into()),
            label: None,
            manufacturer_code: None,
            disable_default_response: false,
            endpoint_names: None,
            homeassistant: None,
        },
        vec![("momentary".into(), json!(0)), ("toggle".into(), json!(1))],
    )
}

/// TS130F's extends besides `tuyaBase`: the Tuya cover attributes, the device dependent exposes,
/// the stale position correction and `tuyaCoverSwitchType` (closuresWindowCovering
/// `tuyaSwitchType`, not on the Moes ZM-108M).
pub fn ts130f() -> crate::devices::Extend {
    let switch_type = cover_switch_type();
    let switch_type_exposes = switch_type.exposes;
    let device_exposes = ts130f_exposes();
    crate::devices::Extend {
        dynamic_exposes: vec![
            device_exposes,
            Arc::new(move |device, _| {
                let moes = device.and_then(|d| d.manuf_name.as_deref()) == Some("_TZ3210_mldzab8w");
                if moes {
                    vec![]
                } else {
                    switch_type_exposes.clone()
                }
            }),
        ],
        from_zigbee: switch_type.from_zigbee,
        to_zigbee: switch_type.to_zigbee,
        responders: vec![ts130f_correction_responder()],
        custom_clusters: vec![cover_cluster()],
        ..Default::default()
    }
}
