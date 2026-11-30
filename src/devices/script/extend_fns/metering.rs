//! `electricity_meter` and the `commands_*` extends of remotes.

use rhai::{Engine, Map};

use crate::devices::Extend;
use crate::devices::extends;
use crate::devices::script::convert::{endpoint_names, flag, opt_f64, strings};

/// The properties `electricity_meter(#{..})` takes per-property settings for.
const METER_PROPERTIES: [&str; 6] = [
    "power",
    "voltage",
    "current",
    "energy",
    "ac_frequency",
    "produced_energy",
];

/// `m.electricityMeter()`.
pub(super) fn register_metering(engine: &mut Engine) {
    engine.register_fn("electricity_meter", || {
        extends::electricity_meter(extends::MeterArgs {
            configure_reporting: true,
            ..Default::default()
        })
    });
    engine.register_fn("electricity_meter", |m: Map| {
        extends::electricity_meter(meter_args(&m))
    });
}

/// The settings of one meter property given as a map (`current: #{ divisor: 1000 }`).
fn forced(m: &Map, property: &str) -> Option<Map> {
    m.get(property)?.clone().try_cast::<Map>()
}

/// `electricity_meter(#{..})` arguments.
fn meter_args(m: &Map) -> extends::MeterArgs {
    // `ac_frequency: #{change: 125}` enables the property with a forced reportable change
    let enabled = |k: &str| {
        m.get(k)
            .is_some_and(|v| v.as_bool() == Ok(true) || v.is_map())
    };
    let changes = METER_PROPERTIES
        .iter()
        .filter_map(|k| Some(((*k).to_string(), opt_f64(&forced(m, k)?, "change")?)))
        .collect();
    // `current: #{ divisor: 1000, multiplier: 1 }`: a fixed scale (either defaults to 1)
    let scales = METER_PROPERTIES
        .iter()
        .filter_map(|k| {
            let forced = forced(m, k)?;
            let (d, mul) = (opt_f64(&forced, "divisor"), opt_f64(&forced, "multiplier"));
            // `forced.divisor || forced.multiplier`
            (d.is_some_and(|v| v != 0.0) || mul.is_some_and(|v| v != 0.0))
                .then(|| ((*k).to_string(), d.unwrap_or(1.0), mul.unwrap_or(1.0)))
        })
        .collect();
    extends::MeterArgs {
        produced_energy: enabled("produced_energy"),
        ac_frequency: enabled("ac_frequency"),
        configure_reporting: flag(m, "configure_reporting", true),
        endpoint_names: endpoint_names(m),
        changes,
        scales,
        electrical_measurement: m
            .get("fz_electrical_measurement")
            .and_then(|e| e.clone().try_cast::<Extend>()),
        electrical_only: m.get("cluster").map(ToString::to_string).as_deref() == Some("electrical"),
        disabled: METER_PROPERTIES[..4]
            .iter()
            .filter(|k| m.get(**k).is_some_and(|v| v.as_bool() == Ok(false)))
            .map(|k| (*k).to_string())
            .collect(),
    }
}

/// `m.commandsOnOff()` / `commandsWindowCovering` / `commandsColorCtrl` / `commandsLevelCtrl`.
pub(super) fn register_commands(engine: &mut Engine) {
    for (name, f, defaults) in [
        (
            "commands_on_off",
            extends::commands_on_off as fn(Vec<String>, bool, Option<Vec<String>>) -> Extend,
            &["on", "off", "toggle"][..],
        ),
        (
            "commands_window_covering",
            extends::commands_window_covering,
            &["open", "close", "stop"][..],
        ),
        (
            "commands_color_ctrl",
            extends::commands_color_ctrl,
            &[
                "color_temperature_move_stop",
                "color_temperature_move_up",
                "color_temperature_move_down",
                "color_temperature_step_up",
                "color_temperature_step_down",
                "enhanced_move_to_hue_and_saturation",
                "move_to_hue_and_saturation",
                "color_hue_step_up",
                "color_hue_step_down",
                "color_saturation_step_up",
                "color_saturation_step_down",
                "color_loop_set",
                "color_temperature_move",
                "color_move",
                "hue_move",
                "hue_stop",
                "move_to_saturation",
                "move_to_hue",
                "stop_move_step",
            ][..],
        ),
        (
            "commands_level_ctrl",
            extends::commands_level_ctrl,
            &[
                "brightness_move_to_level",
                "brightness_move_up",
                "brightness_move_down",
                "brightness_step_up",
                "brightness_step_down",
                "brightness_stop",
            ][..],
        ),
    ] {
        let defaults: Vec<String> = defaults.iter().map(|s| (*s).to_string()).collect();
        let d = defaults.clone();
        engine.register_fn(name, move || f(d.clone(), true, None));
        engine.register_fn(name, move |m: Map| {
            let commands = m
                .get("commands")
                .map(strings)
                .unwrap_or_else(|| defaults.clone());
            f(commands, flag(&m, "bind", true), endpoint_names(&m))
        });
    }
}
