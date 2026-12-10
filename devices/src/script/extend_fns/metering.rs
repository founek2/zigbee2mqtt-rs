//! `electricity_meter`, `gas_meter` and the `commands_*` extends of remotes.

use rhai::{Engine, Map};

use crate::Extend;
use crate::extends;
use crate::script::RhaiResult;
use crate::script::convert::{endpoint_names, flag, opt_f64, strings};

/// The properties `electricity_meter(#{..})` takes per-property settings for.
const METER_PROPERTIES: [&str; 8] = [
    "power",
    "voltage",
    "current",
    "energy",
    "ac_frequency",
    "produced_energy",
    "power_factor",
    "apparent_power",
];

/// `m.electricityMeter()`.
pub(super) fn register_metering(engine: &mut Engine) {
    engine.register_fn("electricity_meter", || {
        extends::electricity_meter(extends::MeterArgs {
            configure_reporting: true,
            ..Default::default()
        })
    });
    engine.register_fn("electricity_meter", |m: Map| -> RhaiResult<Extend> {
        Ok(extends::electricity_meter(meter_args(&m)?))
    });
    // m.gasMeter(): genericMeter with gasMeter's defaults, overridden by the arguments
    let gas = |m: Map| -> RhaiResult<Extend> {
        let mut defaults = Map::new();
        defaults.insert("cluster".into(), "metering".into());
        defaults.insert("status".into(), true.into());
        defaults.insert("extended_status".into(), true.into());
        defaults.extend(m);
        let mut args = meter_args(&defaults)?;
        args.kind = extends::MeterType::Gas;
        Ok(extends::electricity_meter(args))
    };
    engine.register_fn("gas_meter", move || gas(Map::new()));
    engine.register_fn("gas_meter", gas);
}

/// The settings of one meter property given as a map (`current: #{ divisor: 1000 }`).
fn forced(m: &Map, property: &str) -> Option<Map> {
    m.get(property)?.clone().try_cast::<Map>()
}

/// `electricity_meter(#{..})` arguments.
fn meter_args(m: &Map) -> RhaiResult<extends::MeterArgs> {
    // `ac_frequency: #{change: 125}` enables the property with forced reporting settings
    let enabled = |k: &str| {
        m.get(k)
            .is_some_and(|v| v.as_bool() == Ok(true) || v.is_map())
    };
    // `min` / `max`: seconds or herdsman's names (`"1_HOUR"`, `"MAX"`)
    let interval = |f: &Map, k: &str| -> RhaiResult<Option<u16>> {
        let Some(v) = f.get(k) else { return Ok(None) };
        let secs = match v.as_int() {
            Ok(i) => u16::try_from(i).ok(),
            Err(_) => extends::reporting_time(&v.to_string()),
        };
        secs.map(Some)
            .ok_or_else(|| format!("electricity_meter: bad {k} '{v}'").into())
    };
    let mut forced_reporting = vec![];
    for k in METER_PROPERTIES {
        if let Some(f) = forced(m, k) {
            let reporting = extends::ForcedReporting {
                min: interval(&f, "min")?,
                max: interval(&f, "max")?,
                change: opt_f64(&f, "change"),
            };
            forced_reporting.push((k.to_string(), reporting));
        }
    }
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
    let cluster = match m.get("cluster") {
        Some(c) => c.to_string().parse()?,
        None => extends::MeterCluster::Both,
    };
    let power_from_metering = forced(m, "power")
        .and_then(|p| p.get("cluster").map(ToString::to_string))
        .is_some_and(|c| c == "metering");
    let measurement_type = match m.get("electrical_measurement_type") {
        Some(t) => t.to_string().parse()?,
        None => extends::MeasurementType::Ac,
    };
    // `false`: no converter, the script has its own in `from_zigbee` (a local converter)
    let custom = |k: &str| match m.get(k) {
        Some(v) if v.as_bool() == Ok(false) => Some(Extend::default()),
        v => v.and_then(|e| e.clone().try_cast::<Extend>()),
    };
    Ok(extends::MeterArgs {
        cluster,
        measurement_type,
        produced_energy: enabled("produced_energy"),
        ac_frequency: enabled("ac_frequency"),
        power_factor: enabled("power_factor"),
        apparent_power: enabled("apparent_power"),
        three_phase: flag(m, "three_phase", false),
        configure_reporting: flag(m, "configure_reporting", true),
        endpoint_names: endpoint_names(m),
        forced: forced_reporting,
        scales,
        power_from_metering,
        electrical_measurement: custom("fz_electrical_measurement"),
        metering: custom("fz_metering"),
        disabled: METER_PROPERTIES[..4]
            .iter()
            .filter(|k| m.get(**k).is_some_and(|v| v.as_bool() == Ok(false)))
            .map(|k| (*k).to_string())
            .collect(),
        tariffs: flag(m, "tariffs", false),
        status: flag(m, "status", false),
        extended_status: flag(m, "extended_status", false),
        kind: extends::MeterType::Electricity,
    })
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
            "commands_scenes",
            extends::commands_scenes,
            &["recall", "store", "add", "remove", "remove_all"][..],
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
