//! `light(#{..})`, its vendor variants, window covering, lock and time response.

use rhai::{Engine, Map};

use super::args::reporting_config;
use crate::extends::{self, ReportingConfig};
use crate::script::RhaiResult;
use crate::script::convert::{err, flag, strings, to_json};
use crate::{Extend, light};

/// `m.light()` / `tuyaLight()` arguments.
pub(crate) fn light_args(
    m: &Map,
    startup_default: bool,
    red_fix_default: bool,
) -> RhaiResult<light::LightArgs> {
    let d = light::LightArgs::default();
    let color_temp = match m.get("color_temp") {
        Some(ct) if ct.is_map() => {
            let ct = ct.clone().cast::<Map>();
            let range = ct
                .get("range")
                .and_then(|r| r.clone().into_array().ok())
                .unwrap_or_default();
            let n = |i: usize, def: i64| range.get(i).and_then(|v| v.as_int().ok()).unwrap_or(def);
            Some((
                [n(0, 150), n(1, 500)],
                flag(&ct, "startup", startup_default),
            ))
        }
        Some(b) if b.as_bool() == Ok(true) => Some(([150, 500], startup_default)),
        _ => None,
    };
    let color = match m.get("color") {
        Some(c) if c.is_map() => {
            let c = c.clone().cast::<Map>();
            let modes = c
                .get("modes")
                .map(strings)
                .unwrap_or_else(|| vec!["xy".into()]);
            Some(light::ColorArgs {
                modes,
                apply_red_fix: flag(&c, "apply_red_fix", red_fix_default),
                enhanced_hue: flag(&c, "enhanced_hue", false),
            })
        }
        Some(b) if b.as_bool() == Ok(true) => Some(light::ColorArgs {
            modes: vec!["xy".into()],
            apply_red_fix: red_fix_default,
            enhanced_hue: false,
        }),
        _ => None,
    };
    Ok(light::LightArgs {
        effect: flag(m, "effect", d.effect),
        power_on_behavior: flag(m, "power_on_behavior", d.power_on_behavior),
        configure_reporting: flag(m, "configure_reporting", d.configure_reporting),
        brightness: flag(m, "brightness", d.brightness),
        color_temp,
        color,
        turns_off_at_brightness1: flag(m, "turns_off_at_brightness1", false),
        move_to_level_with_on_off_disable: flag(m, "move_to_level_with_on_off_disable", false),
        // a device condition map instead of a bool: decided per device
        move_disable_when: match m.get("move_to_level_with_on_off_disable") {
            Some(c) if c.is_map() => Some(crate::script::modules::device_condition(
                &c.clone().cast::<Map>(),
            )?),
            _ => None,
        },
        no_off_transition_when_off: flag(m, "no_off_transition_when_off", false).into(),
        endpoint_names: m.get("endpoint_names").map(strings),
        homeassistant: m.get("homeassistant").map(to_json),
        // `levelConfig: {features}` (all features without the list)
        level_config: match m.get("level_config") {
            Some(c) if c.is_map() => Some(
                c.clone()
                    .cast::<Map>()
                    .get("features")
                    .map(strings)
                    .unwrap_or_else(|| crate::exposes::ALL_LEVEL_CONFIG.map(String::from).to_vec()),
            ),
            _ => None,
        },
        level_reporting: match m.get("level_reporting_config") {
            Some(r) => Some(reporting_config(
                Some(r),
                ReportingConfig {
                    min: 5,
                    max: 65000,
                    change: Some(1.0),
                },
            )?),
            None => None,
        },
    })
}

/// Lights.
pub(super) fn register_light(engine: &mut Engine) {
    engine.register_fn("light", || light::light(&light::LightArgs::default()));
    engine.register_fn("light", |m: Map| -> RhaiResult<Extend> {
        Ok(light::light(&light_args(&m, true, false)?))
    });
    // vendor variants of m.light (arguments as passed to m.light, vendor defaults applied)
    // philips.m.light: `hue_effect` / `gradient` besides the m.light arguments
    engine.register_fn("philips_light", |m: Map| -> RhaiResult<Extend> {
        Ok(crate::vendors::philips::philips_light(
            &light_args(&m, true, false)?,
            flag(&m, "hue_effect", true),
            flag(&m, "gradient", false),
        ))
    });
    engine.register_fn("gledopto_light", |m: Map| -> RhaiResult<Extend> {
        Ok(crate::vendors::gledopto::gledopto_light(&light_args(
            &m, true, false,
        )?))
    });
    engine.register_fn("ledvance_light", |m: Map| -> RhaiResult<Extend> {
        Ok(crate::vendors::ledvance::ledvance_light(&light_args(
            &m, true, false,
        )?))
    });
    engine.register_fn("muller_licht_light", |m: Map| -> RhaiResult<Extend> {
        Ok(crate::vendors::muller_licht::muller_licht_light(
            &light_args(&m, true, false)?,
        ))
    });
    // ikea.ikeaLight: `color_temp: #{via_color: true}` besides the m.light arguments
    engine.register_fn("ikea_light", |m: Map| -> RhaiResult<Extend> {
        ikea_light(m)
    });
    engine.register_fn("ikea_light", || -> RhaiResult<Extend> {
        ikea_light(Map::new())
    });
    // `m.light()` without arguments, like `light()`
    type VendorLight = fn(&light::LightArgs) -> Extend;
    let vendor_lights: [(&str, VendorLight); 2] = [
        ("ledvance_light", crate::vendors::ledvance::ledvance_light),
        (
            "muller_licht_light",
            crate::vendors::muller_licht::muller_licht_light,
        ),
    ];
    for (name, vendor_light) in vendor_lights {
        engine.register_fn(name, move || -> RhaiResult<Extend> {
            Ok(vendor_light(&light_args(&Map::new(), true, false)?))
        });
    }
    // m.customTimeResponse("1970_UTC" | "2000_LOCAL")
    engine.register_fn(
        "custom_time_response",
        |start: &str| -> RhaiResult<Extend> {
            let time_response = match start {
                "1970_UTC" => crate::TimeResponse::Unix,
                "2000_LOCAL" => crate::TimeResponse::Local2000,
                other => return err(format!("custom_time_response: unknown start '{other}'")),
            };
            Ok(Extend {
                time_response: Some(time_response),
                ..Default::default()
            })
        },
    );
    engine.register_fn("custom_local_temperature_calibration_range", |_: Map| {
        extends::custom_local_temperature_calibration_range()
    });
    // m.windowCovering({controls, stateSource, configureReporting, coverInverted, coverMode,
    // endpointNames}); `disable_report`: the definition's `meta.coverPositionTiltDisableReport`
    engine.register_fn("window_covering", |m: Map| -> RhaiResult<Extend> {
        let state_source = m.get("state_source").map(ToString::to_string);
        Ok(extends::window_covering(&extends::WindowCoveringArgs {
            controls: m.get("controls").map(strings).unwrap_or_default(),
            state_from_tilt: state_source.as_deref() == Some("tilt"),
            configure_reporting: flag(&m, "configure_reporting", true),
            cover_inverted: flag(&m, "cover_inverted", false),
            cover_mode: flag(&m, "cover_mode", false),
            endpoint_names: m.get("endpoint_names").map(strings),
            disable_report: flag(&m, "disable_report", false),
        }))
    });
    // m.lock({endpointNames, pinCodeCount, readPinCodeOnProgrammingEvent})
    engine.register_fn("lock", |m: Map| {
        extends::lock(&extends::LockArgs {
            endpoint_names: m.get("endpoint_names").map(strings),
            pin_code_count: crate::script::convert::opt_u16(&m, "pin_code_count"),
            read_pin_code_on_programming_event: flag(
                &m,
                "read_pin_code_on_programming_event",
                false,
            ),
        })
    });
}

/// `ikeaLight(args)`: `colorTemp: true` is IKEA's range, no `levelConfig` IKEA's features.
fn ikea_light(mut m: Map) -> RhaiResult<Extend> {
    use crate::vendors::ikea;
    let via_color = match m.get("color_temp") {
        Some(ct) if ct.is_map() => flag(&ct.clone().cast::<Map>(), "via_color", false),
        _ => false,
    };
    if m.get("color_temp").and_then(|c| c.as_bool().ok()) == Some(true) {
        let range: rhai::Array = ikea::DEFAULT_COLOR_TEMP_RANGE
            .map(rhai::Dynamic::from)
            .into();
        let mut ct = Map::new();
        ct.insert("range".into(), range.into());
        m.insert("color_temp".into(), ct.into());
    }
    if !m.contains_key("level_config") {
        let features: rhai::Array = ikea::DEFAULT_LEVEL_CONFIG
            .map(|f| rhai::Dynamic::from(f.to_string()))
            .into();
        let mut level_config = Map::new();
        level_config.insert("features".into(), features.into());
        m.insert("level_config".into(), level_config.into());
    }
    Ok(ikea::ikea_light(&light_args(&m, true, false)?, via_color))
}

/// Definition meta of the cover converters (`cover_inverted`, `state_from_tilt`,
/// `disable_report`).
pub(crate) fn cover_meta(m: &Map) -> extends::CoverMeta {
    extends::CoverMeta {
        inverted: flag(m, "cover_inverted", false),
        state_from_tilt: flag(m, "state_from_tilt", false),
        disable_report: flag(m, "disable_report", false),
    }
}
