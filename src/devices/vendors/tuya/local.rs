//! Converters local to herdsman's `devices/tuya.ts` (`fzLocal` / `tzLocal`) that several
//! definitions share.

use std::sync::Arc;

use serde_json::{Value as Json, json};

use crate::devices::converters::{command, fz, fz_battery, fz_ias_alarm_1_report, read};
use crate::devices::light::{Color, ColorState, LightMeta, color_set, color_temp_range, tz_color};
use crate::devices::utils::{get_from_lookup, table};
use crate::devices::{
    Action, Fields, FromZigbee, MessageType, Payload, PayloadExt, REPORT, SetImpl, SetResult,
    ToZigbee, ZclAction,
};
use crate::js;

/// `fzLocal.TS0726_action`: a scene button press (`commandTuyaAction`) as `scene_<endpoint>`.
pub fn fz_ts0726_action() -> FromZigbee {
    fz(
        "genOnOff",
        [MessageType::command("tuyaAction")],
        vec![],
        Arc::new(|msg, _| {
            Some(Payload::from_iter([(
                "action".into(),
                json!(format!("scene_{}", msg.endpoint)),
            )]))
        }),
    )
}

/// `tzLocal.TS0726_switch_mode` (set only): switch / scene, cluster 0xE001 attribute 0xD020.
pub fn tz_ts0726_switch_mode() -> ToZigbee {
    let values = table(&[("switch", 0), ("scene", 1)]);
    ToZigbee {
        keys: vec!["switch_mode".into()],
        set: Some(SetImpl::Native(Arc::new(move |_, value, _| {
            Ok(SetResult {
                actions: vec![Action::Zcl(ZclAction::write(
                    "manuSpecificTuya3",
                    vec![(
                        "53280".into(),
                        Some(0x30),
                        get_from_lookup(value, &values)?.clone(),
                    )],
                ))],
                state: Payload::from_iter([("switch_mode".into(), value.clone())]),
            })
        }))),
        ..Default::default()
    }
}

/// `tzLocal` color of TS0504B: white (RGB 1/1/1, or the white of the zigbee2mqtt frontend / Home
/// Assistant color pickers) switches the RGB channels off (`tuyaRgbMode` 0); other colors are
/// `tz.light_color` (the light's meta: red fix).
pub fn tz_ts0504b_color() -> ToZigbee {
    let lm = LightMeta {
        apply_red_fix: true,
        ..Default::default()
    };
    ToZigbee {
        keys: vec!["color".into()],
        set: Some(SetImpl::Native(Arc::new(move |_, value, set| {
            // the XY of white
            let white = match Color::from_converter_arg(value)? {
                Color::Rgb(rgb) if rgb.0 == 1.0 && rgb.1 == 1.0 && rgb.2 == 1.0 => {
                    Some(rgb.gamma_corrected().to_xy().rounded(4))
                }
                Color::Xy(xy)
                    if xy.0 == 0.3125
                        || xy.1 == 0.328_947_368_421_052_65
                        || xy.0 == 0.323
                        || xy.1 == 0.329 =>
                {
                    Some(xy)
                }
                _ => None,
            };
            let Some(xy) = white else {
                return color_set(lm, value, set);
            };
            let new = ColorState::xy(xy);
            let mut state = new.to_payload();
            state.extend(new.synced(set.meta.state, color_temp_range(set), set.meta.options));
            Ok(SetResult {
                actions: vec![command("lightingColorCtrl", 0xf0, vec![0])],
                state,
            })
        }))),
        get: tz_color(lm, true, false).get,
        ..Default::default()
    }
}

/// `fzLocal.TS0201_battery`: `fz.battery`, without the 200 % reports these sensors send below
/// 3 V (zigbee2mqtt issue 11470), except SEDEA eTH730 (`_TZ3000_lqmvrwa2`).
pub fn fz_ts0201_battery() -> FromZigbee {
    let battery = fz_battery(None, false);
    let inner = battery
        .native()
        .cloned()
        .expect("fz.battery is a native converter");
    battery.with_convert(move |msg, meta| {
        let bogus = msg.data.get_f64("batteryPercentageRemaining") == Some(200.0)
            && msg.data.get_f64("batteryVoltage").is_some_and(|v| v < 30.0)
            && meta.device.manuf_name.as_deref() != Some("_TZ3000_lqmvrwa2");
        if bogus { None } else { inner(msg, meta) }
    })
}

/// `lookup[value]` of a table with integer keys: `None` (undefined) when missing.
fn lookup<T: Copy>(table: &[(&str, T)], value: &Json) -> Option<T> {
    let key = js::string(value);
    table.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
}

const SENSITIVITY: [(&str, &str); 3] = [("0", "low"), ("1", "medium"), ("2", "high")];
const KEEP_TIME: [(&str, u64); 3] = [("0", 30), ("1", 60), ("2", 120)];
/// The keep time attribute (0xF001, not in herdsman's ssIasZone)
const KEEP_TIME_ATTRIBUTE: &str = "61441";

/// `fzLocal.ZM35HQ_attr`: occupancy of `zoneStatus` (`fz.ias_occupancy_alarm_1_report`), PIR
/// sensitivity and keep time.
pub fn fz_zm35hq_attr() -> FromZigbee {
    let occupancy = fz_ias_alarm_1_report("occupancy", false);
    let occupancy = occupancy
        .native()
        .cloned()
        .expect("fz.ias_occupancy_alarm_1_report is a native converter");
    fz(
        "ssIasZone",
        REPORT,
        vec![],
        Arc::new(move |msg, meta| {
            let mut result = Payload::new();
            if msg.data.contains_key("zoneStatus") {
                result.extend(occupancy(msg, meta).unwrap_or_default());
            }
            if let Some(level) = msg.data.get("currentZoneSensitivityLevel")
                && let Some(name) = lookup(&SENSITIVITY, level)
            {
                result.set("sensitivity", name);
            }
            if let Some(keep) = msg.data.get(KEEP_TIME_ATTRIBUTE)
                && let Some(seconds) = lookup(&KEEP_TIME, keep)
            {
                result.set("keep_time", seconds);
            }
            Some(result)
        }),
    )
}

/// `tzLocal.ZM35HQ_attr`: writes PIR sensitivity and keep time (no state: the device reports
/// them); the get also reads `zoneStatus`, as reading may interfere with occupancy changes.
pub fn tz_zm35hq_attr() -> ToZigbee {
    let sensitivity = table(&[("low", 0), ("medium", 1), ("high", 2)]);
    let keep_time = table(&[("30", 0), ("60", 1), ("120", 2)]);
    ToZigbee::new(["sensitivity", "keep_time"])
        .on_set(move |key, value, _| {
            let attribute = match key {
                "sensitivity" => (
                    "currentZoneSensitivityLevel".to_string(),
                    None,
                    get_from_lookup(value, &sensitivity)?.clone(),
                ),
                _ => (
                    KEEP_TIME_ATTRIBUTE.to_string(),
                    Some(0x20),
                    get_from_lookup(value, &keep_time)?.clone(),
                ),
            };
            Ok(SetResult {
                actions: vec![Action::Zcl(ZclAction::write("ssIasZone", vec![attribute]))],
                state: Payload::new(),
            })
        })
        .get_actions(vec![read(
            "ssIasZone",
            &[
                "currentZoneSensitivityLevel",
                KEEP_TIME_ATTRIBUTE,
                "zoneStatus",
            ],
        )])
}

/// `fzLocal.scenes_recall_scene_65029`: `scene_<id>`, the id the last byte of the frame (the
/// first of model `005f0c3b`). An attribute report has no bytes: herdsman indexes the decoded
/// object, which gives `scene_undefined` (or attribute `0` for `005f0c3b`).
pub fn fz_scenes_recall_scene_65029() -> FromZigbee {
    fz(
        "65029",
        [MessageType::Raw, MessageType::AttributeReport],
        vec![],
        Arc::new(|msg, meta| {
            let first = meta.device.model_id.as_deref() == Some("005f0c3b");
            let id = if msg.msg_type == MessageType::Raw {
                let byte = if first {
                    msg.raw.first()
                } else {
                    msg.raw.last()
                };
                byte.map(ToString::to_string)
            } else if first {
                msg.data.get("0").map(js::string)
            } else {
                None
            };
            let id = id.unwrap_or_else(|| "undefined".into());
            Some(Payload::from_iter([(
                "action".into(),
                json!(format!("scene_{id}")),
            )]))
        }),
    )
}
