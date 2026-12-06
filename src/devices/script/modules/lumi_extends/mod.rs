//! `lumi::*` modern extends that are herdsman's `m.binary` / `m.enumLookup` / `m.numeric` with
//! preset arguments (`lumiModernExtend.lumiFlipIndicatorLight`, ...): the preset map, overridden
//! by the script's arguments, goes through the generic attribute extends.

use rhai::{FuncRegistration, Map, Module};
use serde_json::{Value as Json, json};

use crate::devices::exposes::presets;
use crate::devices::script::RhaiResult;
use crate::devices::script::convert::{flag, to_dyn};
use crate::devices::script::extend_fns::attribute_extend;
use crate::devices::vendors::lumi;
use crate::devices::{Extend, vendors::lumi::MANUFACTURER_CODE};

mod attributes;
mod light;

fn build(kind: &str, preset: &Json, args: &Map) -> RhaiResult<Extend> {
    let mut m = to_dyn(preset)
        .try_cast::<Map>()
        .ok_or("lumi extend: preset is not a map")?;
    for (k, v) in args {
        m.insert(k.clone(), v.clone());
    }
    attribute_extend(kind, &m)
}

fn preset(name: &str) -> RhaiResult<(&'static str, Json)> {
    attributes::presets()
        .into_iter()
        .find(|(n, ..)| *n == name)
        .map(|(_, kind, p)| (kind, p))
        .ok_or_else(|| format!("unknown Lumi preset '{name}'").into())
}

/// A preset extend with some overrides (only its exposes and toZigbee are used by `on_off`).
fn sub_extend(name: &str, overrides: Json) -> RhaiResult<Extend> {
    let (kind, p) = preset(name)?;
    let args = to_dyn(&overrides).try_cast::<Map>().unwrap_or_default();
    build(kind, &p, &args)
}

/// `lumiOnOff(args)`: `m.onOff({powerOnBehavior: false})` plus `lumi_specific`, device temperature,
/// power outage count, and optionally power outage memory (`"binary"` / `"enum"`), operation mode
/// and relay lock per endpoint.
fn on_off(args: &Map) -> RhaiResult<Extend> {
    let endpoints = args
        .get("endpoint_names")
        .map(crate::devices::script::strings);
    let mut ext = crate::devices::extends::on_off(
        flag(args, "power_on_behavior", false),
        flag(args, "configure_reporting", true),
        args.get("description").map(ToString::to_string).as_deref(),
        endpoints.clone(),
    );
    ext.from_zigbee.push(lumi::fz_specific(Default::default()));
    if flag(args, "device_temperature", true) {
        ext.exposes.push(presets::device_temperature());
    }
    if flag(args, "power_outage_count", true) {
        ext.exposes.push(presets::power_outage_count(true));
    }
    let mut add = |sub: Extend| {
        ext.to_zigbee.extend(sub.to_zigbee);
        ext.exposes.extend(sub.exposes);
    };
    match args
        .get("power_outage_memory")
        .map(ToString::to_string)
        .as_deref()
    {
        Some("binary") => add(sub_extend("power_outage_memory", json!({}))?),
        Some("enum") => add(sub_extend("power_on_behavior", json!({}))?),
        _ => {}
    }
    for (key, name, all, per) in [
        (
            "operation_mode",
            "operation_mode",
            "Decoupled mode for a button",
            "Decoupled mode for {} button",
        ),
        (
            "lock_relay",
            "lock_relay",
            "",
            "Locks {} relay and prevents it from operating",
        ),
    ] {
        if !flag(args, key, false) {
            continue;
        }
        match &endpoints {
            Some(eps) => {
                for ep in eps {
                    let description = per.replace("{}", ep);
                    add(sub_extend(
                        name,
                        json!({"description": description, "endpoint_name": ep}),
                    )?);
                }
            }
            None if all.is_empty() => add(sub_extend(name, json!({}))?),
            None => add(sub_extend(name, json!({"description": all}))?),
        }
    }
    Ok(ext)
}

/// `lumiAction(args)`: `m.actionEnumLookup` on genMultistateInput `presentValue`, `{single: 1}`.
fn action(args: &Map) -> RhaiResult<Extend> {
    let defaults = json!({
        "action_lookup": [["single", 1]],
        "cluster": "genMultistateInput",
        "attribute": "presentValue",
    });
    let mut m = to_dyn(&defaults).try_cast::<Map>().unwrap_or_default();
    for (k, v) in args {
        m.insert(k.clone(), v.clone());
    }
    crate::devices::script::extend_fns::action_enum_lookup(&m)
}

/// `lumiElectricityMeter({energy, voltage, current})`: the exposes, and the Lumi attributes of
/// manuSpecificLumi.
fn electricity_meter(args: &Map) -> Extend {
    let mut exposes = vec![];
    if flag(args, "energy", true) {
        exposes.push(presets::energy());
    }
    if flag(args, "voltage", true) {
        exposes.push(presets::voltage());
    }
    if flag(args, "current", true) {
        exposes.push(presets::current());
    }
    Extend {
        exposes,
        from_zigbee: vec![lumi::fz_specific(Default::default())],
        ..Default::default()
    }
}

/// Registers `lumi::<name>()` and `lumi::<name>(#{ overrides })` for every preset.
pub(super) fn register(m: &mut Module) {
    for (name, kind, preset) in attributes::presets() {
        let p = preset.clone();
        FuncRegistration::new(name).set_into_module(m, move || build(kind, &p, &Map::new()));
        FuncRegistration::new(name)
            .set_into_module(m, move |args: Map| build(kind, &preset, &args));
    }
    FuncRegistration::new("electricity_meter")
        .set_into_module(m, || electricity_meter(&Map::new()));
    FuncRegistration::new("electricity_meter")
        .set_into_module(m, |args: Map| electricity_meter(&args));
    FuncRegistration::new("on_off").set_into_module(m, || on_off(&Map::new()));
    FuncRegistration::new("on_off").set_into_module(m, |args: Map| on_off(&args));
    FuncRegistration::new("light").set_into_module(m, |args: Map| light::light(&args));
    FuncRegistration::new("action").set_into_module(m, || action(&Map::new()));
    FuncRegistration::new("action").set_into_module(m, |args: Map| action(&args));
    // `lumiSetEventMode()`: "event" mode on endpoint 1, also where it is not supported
    FuncRegistration::new("set_event_mode").set_into_module(m, || -> Extend {
        Extend {
            configure: vec![crate::devices::Action::Zcl(
                crate::devices::ZclAction::write(
                    "manuSpecificLumi",
                    vec![("mode".into(), None, json!(1))],
                )
                .endpoint(1)
                .manufacturer(MANUFACTURER_CODE)
                .disable_response(true),
            )],
            ..Default::default()
        }
    });
}
