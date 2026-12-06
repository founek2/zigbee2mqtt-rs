//! Converters local to herdsman's `devices/tuya.ts` (`fzLocal` / `tzLocal`) that several
//! definitions share.

use std::sync::Arc;

use serde_json::json;

use crate::devices::converters::{command, fz};
use crate::devices::light::{Color, ColorState, LightMeta, color_set, color_temp_range, tz_color};
use crate::devices::utils::{get_from_lookup, table};
use crate::devices::{
    Action, FromZigbee, MessageType, Payload, SetImpl, SetResult, ToZigbee, ZclAction,
};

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
