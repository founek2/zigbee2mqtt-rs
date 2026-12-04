//! `ikeaLight()` (lib/ikea.ts): `m.light` with IKEA's defaults, the restore of reporting and
//! light options when a bulb announces itself after a power loss, the unfreezing of lights frozen
//! by a color transition, and no OFF transition for a light already OFF on newer firmware.

use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{Value as Json, json};

use crate::devices::action::DeviceActions;
use crate::devices::converters::command;
use crate::devices::exposes::{Expose, access};
use crate::devices::light::{LightArgs, NoOffTransition, light, transition, tz_via_color};
use crate::devices::{
    Action, EventHook, Extend, Meta, NativeSet, Restore, SetImpl, ToZigbee, ZclAction,
};
use crate::js;

/// `ikeaLight`'s range for `colorTemp: true`.
pub const DEFAULT_COLOR_TEMP_RANGE: [i64; 2] = [250, 454];
/// `ikeaLight`'s `levelConfig.features` without a `levelConfig`.
pub const DEFAULT_LEVEL_CONFIG: [&str; 2] = ["execute_if_off", "current_level_startup"];

/// `ikeaLight(args)`: `args` as passed to `m.light` with IKEA's defaults applied (`colorTemp:
/// true` is 250..454 mireds, `levelConfig` `execute_if_off` and `current_level_startup`);
/// `via_color` is `colorTemp.viaColor`.
pub fn ikea_light(args: &LightArgs, via_color: bool) -> Extend {
    let args = LightArgs {
        // firmware > 1.0.012 turns the light on when it is sent OFF twice with a transition
        // (zigbee2mqtt issues 19211 and 22030)
        no_off_transition_when_off: NoOffTransition::FirmwareAfter("1.0.012"),
        ..args.clone()
    };
    let mut ext = light(&args);
    if via_color {
        // `replaceToZigbeeConvertersInArray(.., [tz.light_color_colortemp], [via_color])`
        let lm = args.meta();
        for tz in &mut ext.to_zigbee {
            if tz.keys.iter().any(|k| k == "color_temp") && tz.keys.iter().any(|k| k == "color") {
                *tz = tz_via_color(lm);
            }
        }
    }
    if args.color_temp.is_some() || args.color.is_some() {
        ext.exposes.push(light_color_options());
        // all IKEA white spectrum / color lights are affected by the freezing bug (2025-04)
        for tz in &mut ext.to_zigbee {
            unfreeze_support(tz);
        }
    }
    ext.on_event
        .push(EventHook::on_announce(vec![bulb_on_announce()]));
    ext
}

/// `presets.light_color_options()`
fn light_color_options() -> Expose {
    Expose::composite("color_options", "color_options", access::ALL)
        .with_description("Advanced color behavior")
        .with_feature(
            Expose::binary("execute_if_off", access::SET, json!(true), json!(false))
                .with_description(
                    "Controls whether color and color temperature can be set while light is off",
                ),
        )
        .with_category("config")
}

/// `options.unfreeze_support()`
fn unfreeze_support_option() -> Expose {
    Expose::binary("unfreeze_support", access::SET, json!(true), json!(false)).with_description(
        "Whether to unfreeze IKEA lights (that are known to be frozen) before issuing a command, false: no unfreeze support, true: unfreeze support (default true).",
    )
}

/// A converter with options gets the `unfreeze_support` option and tracks freezing.
fn unfreeze_support(tz: &mut ToZigbee) {
    if tz.options.is_empty() {
        return;
    }
    tz.options.push(unfreeze_support_option());
    if let Some(SetImpl::Native(next)) = tz.set.take() {
        tz.set = Some(SetImpl::Native(track_freezing(next)));
    }
}

/// `globalStore` `frozenUntil` of the light.
#[derive(Default)]
struct FrozenUntil(Option<Instant>);

const STOP_VALUES: [&str; 2] = ["stop", "0"];

/// `value` is one of herdsman's `STOP_VALUES` (`"stop"`, `"0"`, `0`, strictly).
fn is_stop(value: &Json) -> bool {
    value.as_str().is_some_and(|s| STOP_VALUES.contains(&s)) || value.as_f64() == Some(0.0)
}

/// `/(^|_)(color(temp(erature)?)?|hue|saturation)($|_)/`
fn is_color_change(key: &str) -> bool {
    key.split('_').any(|part| {
        matches!(
            part,
            "color" | "colortemp" | "colortemperature" | "hue" | "saturation"
        )
    })
}

/// `willFreeze`: a color change with a transition, unless a move / step is stopped.
fn will_freeze(key: &str, transition: u16, value: &Json) -> bool {
    is_color_change(key) && transition > 0 && !is_stop(value)
}

/// `willUnfreeze`: brightness moves / steps unfreeze the light, color temperature commands may
/// not (`UNFREEZE_DEPENDS_ON_LIGHT` wins over `UNFREEZE_ALWAYS` / `UNFREEZE_WITH_STOP`, whose
/// keys all contain `color_temp`).
fn will_unfreeze(key: &str) -> bool {
    !key.contains("color_temp")
        && (key.starts_with("brightness_move") || key.starts_with("brightness_step"))
}

/// `trackFreezing`: a light frozen by a color transition (zigbee2mqtt issue 18574) is sent
/// `genLevelCtrl` `stop` before a command that doesn't unfreeze it; a color change with a
/// transition marks it frozen for the transition time (herdsman's `time * 100` ms).
fn track_freezing(next: NativeSet) -> NativeSet {
    Arc::new(move |key, value, meta| {
        if meta.options.get("unfreeze_support") == Some(&json!(false)) {
            return next(key, value, meta);
        }
        let now = Instant::now();
        let was_frozen_until = frozen_until(meta, |f| f.0);
        let frozen_now = was_frozen_until.is_some_and(|until| now <= until);
        let mut result = next(key, value, meta)?;
        if frozen_now && !will_unfreeze(key) {
            tracing::debug!(
                "{}: light frozen, unfreezing via \"genLevelCtrl\"",
                meta.device.ieee_addr
            );
            // `stop` with optionsMask / optionsOverride 0
            result
                .actions
                .insert(0, command("genLevelCtrl", 0x03, vec![0, 0]));
        }
        let (time, _) = transition(meta)?;
        if will_freeze(key, time, value) {
            let until = Instant::now() + Duration::from_millis(u64::from(time) * 100);
            frozen_until(meta, |f| f.0 = Some(until));
        } else if was_frozen_until.is_some() {
            frozen_until(meta, |f| f.0 = None);
        }
        Ok(result)
    })
}

fn frozen_until<T>(meta: &Meta, f: impl FnOnce(&mut FrozenUntil) -> T) -> T {
    meta.store
        .with(&meta.device.ieee_addr, "ikea_frozen_until", f)
}

/// `bulbOnEvent` on `deviceAnnounce`: IKEA bulbs lose their configured reporting (not their
/// binds) and some options on a power loss. Reporting is configured again, `execute_if_off` of
/// `color_options` / `level_config` written when the state has it `true`, and `on_level`.
fn bulb_on_announce() -> Action {
    Action::ForDevice(DeviceActions(Arc::new(|dev, _, state| {
        let mut actions = vec![Action::Restore(Restore::Reporting)];
        // `device.endpoints[0]`: the first endpoint of the interview, the lowest ID
        let Some(endpoint) = dev.endpoints.values().map(|e| e.ep_id).min() else {
            return actions;
        };
        let write = |cluster: &str, attribute: &str, value: Json| {
            Action::Zcl(
                ZclAction::write(cluster, vec![(attribute.into(), None, value)]).endpoint(endpoint),
            )
        };
        let execute_if_off =
            |p: &str| state.get(p).and_then(|o| o.get("execute_if_off")) == Some(&json!(true));
        if execute_if_off("color_options") {
            actions.push(write("lightingColorCtrl", "options", json!(1)));
        }
        if execute_if_off("level_config") {
            actions.push(write("genLevelCtrl", "options", json!(1)));
        }
        if let Some(on_level) = state.get("level_config").and_then(|o| o.get("on_level")) {
            actions.push(write(
                "genLevelCtrl",
                "onLevel",
                json!(on_level_raw(on_level)),
            ));
        }
        actions
    })))
}

/// `on_level` as written: `"previous"` is 255, otherwise `Number(..)` clamped to 1..254 (255
/// itself is kept); a NaN is written as 0 and a fraction truncated like a JavaScript buffer.
fn on_level_raw(on_level: &Json) -> u32 {
    let level = match on_level.as_str() {
        Some(s) if s.eq_ignore_ascii_case("previous") => 255.0,
        _ => js::number(on_level),
    };
    let level = if level > 255.0 {
        254.0
    } else if level < 1.0 {
        1.0
    } else {
        level
    };
    js::to_uint32(level) & 0xff
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn freezing_like_herdsman() {
        assert!(will_freeze("color_temp", 10, &json!(300)));
        assert!(will_freeze("color", 10, &json!({"x": 0.1, "y": 0.2})));
        assert!(will_freeze("hue_move", 10, &json!(10)));
        assert!(will_freeze("color_temp_move", 10, &json!(10)));
        assert!(!will_freeze("color_temp_move", 10, &json!("stop")));
        assert!(!will_freeze("color_temp_move", 10, &json!(0)));
        assert!(!will_freeze("color_temp", 0, &json!(300)));
        assert!(!will_freeze("brightness", 10, &json!(100)));
        assert!(!will_freeze("colorful", 10, &json!(1)));
        assert!(will_unfreeze("brightness_move"));
        assert!(will_unfreeze("brightness_step_onoff"));
        assert!(!will_unfreeze("color_temp_step"));
        assert!(!will_unfreeze("color_temp_move"));
        assert!(!will_unfreeze("brightness"));
    }

    #[test]
    fn on_level_like_herdsman() {
        assert_eq!(on_level_raw(&json!("Previous")), 255);
        assert_eq!(on_level_raw(&json!(300)), 254);
        assert_eq!(on_level_raw(&json!(0)), 1);
        assert_eq!(on_level_raw(&json!("120")), 120);
        assert_eq!(on_level_raw(&json!(100.7)), 100);
    }
}
