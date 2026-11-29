//! `lumi::*` modern extends that are herdsman's `m.binary` / `m.enumLookup` / `m.numeric` with
//! preset arguments (`lumiModernExtend.lumiFlipIndicatorLight`, ...): the preset map, overridden
//! by the script's arguments, goes through the generic attribute extends.

use rhai::{FuncRegistration, Map, Module};
use serde_json::{Value as Json, json};

use crate::devices::exposes::presets;
use crate::devices::script::RhaiResult;
use crate::devices::script::convert::to_dyn;
use crate::devices::script::extend_fns::attribute_extend;
use crate::devices::{Extend, vendors::lumi::MANUFACTURER_CODE};

/// A manuSpecificLumi attribute setting with the Lumi manufacturer code.
fn setting(name: &str, id: u16, data_type: u8, description: &str) -> Json {
    json!({
        "name": name,
        "cluster": "manuSpecificLumi",
        "attribute": {"id": id, "type": data_type},
        "description": description,
        "access": 7,
        "entity_category": "config",
        "manufacturer_code": MANUFACTURER_CODE,
    })
}

fn with(mut base: Json, extra: Json) -> Json {
    if let (Some(b), Some(e)) = (base.as_object_mut(), extra.as_object()) {
        b.extend(e.clone());
    }
    base
}

/// `(script name, attribute extend kind, preset arguments)`; lookups are `[name, value]` pairs
/// because Rhai maps are sorted and the order makes the enum values.
fn presets() -> Vec<(&'static str, &'static str, Json)> {
    let on_off = |on: Json, off: Json| json!({"value_on": on, "value_off": off});
    vec![
        (
            "power_outage_memory",
            "binary",
            with(
                setting(
                    "power_outage_memory",
                    0x0201,
                    0x10,
                    "Controls the behavior when the device is powered on after power loss",
                ),
                on_off(json!([true, 1]), json!([false, 0])),
            ),
        ),
        (
            "power_on_behavior",
            "enum_lookup",
            with(
                setting(
                    "power_on_behavior",
                    0x0517,
                    0x20,
                    "Controls the behavior when the device is powered on after power loss",
                ),
                json!({"lookup": [["on", 0], ["previous", 1], ["off", 2], ["inverted", 3]]}),
            ),
        ),
        (
            "operation_mode",
            "enum_lookup",
            with(
                setting("operation_mode", 0x0200, 0x20, "Decoupled mode for relay"),
                json!({"lookup": [["decoupled", 0], ["control_relay", 1]]}),
            ),
        ),
        (
            "lock_relay",
            "binary",
            with(
                setting(
                    "lock_relay",
                    0x0285,
                    0x20,
                    "Locks relay and prevents it from operating",
                ),
                on_off(json!([true, 1]), json!([false, 0])),
            ),
        ),
        (
            "flip_indicator_light",
            "binary",
            with(
                setting(
                    "flip_indicator_light",
                    0x00f0,
                    0x20,
                    "After turn on, the indicator light turns on while switch is off, and vice versa",
                ),
                on_off(json!(["ON", 1]), json!(["OFF", 0])),
            ),
        ),
        (
            "led_disabled_night",
            "binary",
            with(
                setting(
                    "led_disabled_night",
                    0x0203,
                    0x10,
                    "Enables/disables LED indicator at night",
                ),
                on_off(json!([true, 1]), json!([false, 0])),
            ),
        ),
        (
            "switch_mode",
            "enum_lookup",
            with(
                setting(
                    "mode_switch",
                    0x0004,
                    0x21,
                    "Anti flicker mode can be used to solve blinking issues of some lights. Quick mode makes the device respond faster.",
                ),
                json!({"lookup": [["quick_mode", 1], ["anti_flicker_mode", 4]]}),
            ),
        ),
        (
            "led_indicator",
            "binary",
            with(
                setting("led_indicator", 0x0203, 0x10, "LED indicator"),
                on_off(json!(["ON", 1]), json!(["OFF", 0])),
            ),
        ),
        (
            "child_lock",
            "binary",
            with(
                setting("child_lock", 0x0285, 0x20, "Disables the physical button"),
                on_off(json!(["LOCK", 1]), json!(["UNLOCK", 0])),
            ),
        ),
        (
            "multi_click",
            "binary",
            with(
                setting(
                    "multi_click",
                    0x0286,
                    0x20,
                    "Enable multi-click mode for the switch, otherwise single click",
                ),
                on_off(json!([true, 2]), json!([false, 1])),
            ),
        ),
        (
            "button_lock",
            "binary",
            with(
                setting(
                    "button_lock",
                    0x0200,
                    0x20,
                    "Disables the physical switch button",
                ),
                on_off(json!(["ON", 0]), json!(["OFF", 1])),
            ),
        ),
        (
            "overload_protection",
            "numeric",
            with(
                setting(
                    "overload_protection",
                    0x020b,
                    0x39,
                    "Maximum allowed load, turns off if exceeded",
                ),
                json!({"value_min": 100, "value_max": 3840, "unit": "W"}),
            ),
        ),
        (
            "switch_type",
            "enum_lookup",
            with(
                setting("switch_type", 0x000a, 0x20, "External switch type"),
                json!({"lookup": [["toggle", 1], ["momentary", 2], ["none", 3]]}),
            ),
        ),
        (
            "click_mode",
            "enum_lookup",
            with(
                setting(
                    "click_mode",
                    0x0125,
                    0x20,
                    "Click mode for wireless button. fast: only supports single click but allows faster response time.multi: supports multiple types of clicks but is slower, because it awaits multiple clicks.",
                ),
                json!({"lookup": [["fast", 1], ["multi", 2]]}),
            ),
        ),
        (
            "power",
            "numeric",
            json!({
                "name": "power",
                "cluster": "genAnalogInput",
                "attribute": "presentValue",
                "reporting": {"min": "10_SECONDS", "max": "1_HOUR", "change": 5},
                "description": "Instantaneous measured power",
                "unit": "W",
                "access": 1,
                "entity_category": "diagnostic",
                "manufacturer_code": MANUFACTURER_CODE,
            }),
        ),
    ]
}

fn build(kind: &str, preset: &Json, args: &Map) -> RhaiResult<Extend> {
    let mut m = to_dyn(preset)
        .try_cast::<Map>()
        .ok_or("lumi extend: preset is not a map")?;
    for (k, v) in args {
        m.insert(k.clone(), v.clone());
    }
    attribute_extend(kind, &m)
}

fn preset(name: &str) -> (&'static str, Json) {
    presets()
        .into_iter()
        .find(|(n, ..)| *n == name)
        .map(|(_, kind, p)| (kind, p))
        .expect("known preset")
}

/// A preset extend with some overrides (only its exposes and toZigbee are used by `on_off`).
fn sub_extend(name: &str, overrides: Json) -> RhaiResult<Extend> {
    let (kind, p) = preset(name);
    let args = to_dyn(&overrides).try_cast::<Map>().unwrap_or_default();
    build(kind, &p, &args)
}

fn flag(args: &Map, key: &str, default: bool) -> bool {
    args.get(key)
        .and_then(|v| v.as_bool().ok())
        .unwrap_or(default)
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
    ext.from_zigbee
        .push(crate::devices::vendors::lumi::fz_specific(
            Default::default(),
        ));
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
        from_zigbee: vec![crate::devices::vendors::lumi::fz_specific(
            Default::default(),
        )],
        ..Default::default()
    }
}

/// Registers `lumi::<name>()` and `lumi::<name>(#{ overrides })` for every preset.
pub(super) fn register(m: &mut Module) {
    for (name, kind, preset) in presets() {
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
    FuncRegistration::new("action").set_into_module(m, || action(&Map::new()));
    FuncRegistration::new("action").set_into_module(m, |args: Map| action(&args));
    // `lumiSetEventMode()`: "event" mode on endpoint 1, also where it is not supported
    FuncRegistration::new("set_event_mode").set_into_module(m, || -> Extend {
        Extend {
            configure: vec![crate::devices::Action::Zcl(
                crate::devices::ZclAction::Write {
                    endpoint: Some(1),
                    cluster: "manuSpecificLumi".into(),
                    attributes: vec![("mode".into(), None, json!(1))],
                    manufacturer_code: Some(MANUFACTURER_CODE),
                    disable_response: true,
                },
            )],
            ..Default::default()
        }
    });
}
