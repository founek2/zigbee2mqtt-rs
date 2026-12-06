//! `ikeaLight()` (lib/ikea.ts): `m.light` with IKEA's defaults, the restore of reporting and
//! light options when a bulb announces itself after a power loss, the unfreezing of lights frozen
//! by a color transition, and no OFF transition for a light already OFF on newer firmware.

use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{Value as Json, json};

use crate::devices::action::DeviceActions;
use crate::devices::converters::{cluster_command, fz, read};
use crate::devices::exposes::{Expose, access, presets};
use crate::devices::extends::set_power_source_when_unknown;
use crate::devices::light::{
    LightArgs, NoOffTransition, light, on_level, transition, tz_via_color,
};
use crate::devices::{
    Action, EventHook, Extend, Meta, NativeSet, Restore, SetImpl, ToZigbee, ZclAction,
};
use crate::devices::{Fields, Payload, PayloadExt, REPORT, number_json, precision_round, semver};
use crate::js;
use crate::protocol::zcl::specific::{WithOptions, gen_level_ctrl};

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
        ext.exposes.push(presets::light_color_options());
        // all IKEA white spectrum / color lights are affected by the freezing bug (2025-04)
        for tz in &mut ext.to_zigbee {
            unfreeze_support(tz);
        }
    }
    ext.on_event
        .push(EventHook::on_announce(vec![bulb_on_announce()]));
    ext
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
    Arc::new(move |key, value, set| {
        if set.meta.options.get("unfreeze_support") == Some(&json!(false)) {
            return next(key, value, set);
        }
        let now = Instant::now();
        let was_frozen_until = frozen_until(&set.meta, |f| f.0);
        let frozen_now = was_frozen_until.is_some_and(|until| now <= until);
        let mut result = next(key, value, set)?;
        if frozen_now && !will_unfreeze(key) {
            tracing::debug!(
                "{}: light frozen, unfreezing via \"genLevelCtrl\"",
                set.meta.device.ieee_addr
            );
            let stop = cluster_command(gen_level_ctrl::Stop::default().with_options());
            result.actions.insert(0, stop);
        }
        let (time, _) = transition(set)?;
        if will_freeze(key, time, value) {
            let until = Instant::now() + Duration::from_millis(u64::from(time) * 100);
            frozen_until(&set.meta, |f| f.0 = Some(until));
        } else if was_frozen_until.is_some() {
            frozen_until(&set.meta, |f| f.0 = None);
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

/// `on_level` as written: [`on_level`]'s clamping, a NaN written as 0 and a fraction truncated
/// like a JavaScript buffer.
fn on_level_raw(level: &Json) -> u32 {
    js::to_uint32(on_level(level)) & 0xff
}

/// `ikeaBattery()`: `batteryPercentageRemaining`, not divided by 2 on firmware that reports 100
/// for full (remotes below 2.4.0, E2103 below 24.4.13; loose semver).
pub fn ikea_battery() -> Extend {
    let mut ext = crate::devices::extends::battery(crate::devices::extends::BatteryArgs::default());
    ext.from_zigbee = vec![fz(
        "genPowerCfg",
        REPORT,
        vec![],
        Arc::new(|msg, meta| {
            let mut p = Payload::new();
            if let Some(v) = msg
                .data
                .get_f64("batteryPercentageRemaining")
                .filter(|v| *v < 255.0)
            {
                let divide = !reports_full_as_100(meta.model, meta.device.sw_build_id.as_deref());
                let percentage = if divide { v / 2.0 } else { v };
                p.set("battery", number_json(precision_round(percentage, 2)));
            }
            Some(p)
        }),
    )];
    ext.to_zigbee = vec![
        ToZigbee::new(["battery"])
            .get_actions(vec![read("genPowerCfg", &["batteryPercentageRemaining"])]),
    ];
    ext.configure.push(set_power_source_when_unknown("Battery"));
    ext
}

/// Firmware reporting a full battery as 100 instead of 200 (herdsman's `dividePercentage =
/// false`): only decided for a valid loose semver `softwareBuildID`.
fn reports_full_as_100(model: &str, sw_build_id: Option<&str>) -> bool {
    let Some(sw) = sw_build_id.filter(|sw| semver::valid_loose(sw)) else {
        return false;
    };
    let fixed_in = if model == "E2103" { "24.4.13" } else { "2.4.0" };
    semver::lt_loose(sw, fixed_in)
}

/// `ikeaConfigureGenPollCtrl({endpointId})`: firmware 24 and above checks in every 48 hours.
pub fn ikea_configure_gen_poll_ctrl(endpoint: u8) -> Extend {
    let configure = Action::ForDevice(DeviceActions(Arc::new(move |dev, _, _| {
        // `Number(device.softwareBuildID.split(".")[0]) >= 24`
        let major = dev
            .sw_build_id
            .as_deref()
            .and_then(|sw| sw.split('.').next())
            .map_or(f64::NAN, |major| js::number(&json!(major)));
        if major >= 24.0 {
            let write = ZclAction::write(
                "genPollCtrl",
                vec![("checkinInterval".into(), None, json!(172_800))],
            );
            vec![Action::Zcl(write.endpoint(endpoint))]
        } else {
            vec![]
        }
    })));
    Extend {
        configure: vec![configure],
        ..Default::default()
    }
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
