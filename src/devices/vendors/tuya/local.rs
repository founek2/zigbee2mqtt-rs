//! Converters local to herdsman's `devices/tuya.ts` (`fzLocal` / `tzLocal`) that several
//! definitions share and that need native code. The others are Rhai, in the base module
//! `devices/tuya/base/local.rhai`.

use crate::devices::converters::command;
use crate::devices::light::{Color, ColorState, LightMeta, color_set, color_temp_range, tz_color};
use crate::devices::{SetResult, ToZigbee};

/// `tzLocal` color of TS0504B: white (RGB 1/1/1, or the white of the zigbee2mqtt frontend / Home
/// Assistant color pickers) switches the RGB channels off (`tuyaRgbMode` 0); other colors are
/// `tz.light_color` (the light's meta: red fix).
pub fn tz_ts0504b_color() -> ToZigbee {
    let lm = LightMeta {
        apply_red_fix: true,
        ..Default::default()
    };
    // `tz.light_color`'s get
    let get = tz_color(lm, true, false)
        .native_get()
        .cloned()
        .expect("tz.light_color is native");
    ToZigbee::new(["color"])
        .with_get(get)
        .on_set(move |_, value, set| {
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
        })
}
