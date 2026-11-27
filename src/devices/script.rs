//! Rhai integration: the script API exposed to device definition files and the glue that
//! calls script converters.
//!
//! Script API (see `devices/*.rhai`):
//!
//! * `device(#{ ... })` registers a definition.
//! * `e::*` expose presets / constructors (`e::switch_()`, `e::numeric(name, access)`, ...)
//!   with builder methods (`.with_unit()`, `.with_description()`, ...). Rhai keywords get a
//!   trailing underscore (`switch` -> `switch_`, `enum` -> `enum_`).
//! * `access::STATE`, `access::SET`, `access::GET`, `access::STATE_SET`, `access::STATE_GET`, `access::ALL`
//! * `fz::*` / `tz::*` native converters, `battery(#{..})` / `ias_zone_alarm(#{..})` extends.
//! * `zcl::read / write / command / bind / report` build device actions.
//! * `lumi::parse_struct(bytes)` decodes Xiaomi/Lumi TLV structs, `precision_round(v, n)`.

use std::path::Path;
use std::sync::{Arc, Mutex};

use anyhow::{Context, Result, anyhow, bail};
use rhai::{Array, Dynamic, Engine, EvalAltResult, FnPtr, FuncRegistration, ImmutableString, Map, Module, OptimizationLevel};
use serde_json::Value as Json;

use super::exposes::{Expose, access, presets};
use super::native::{self, BatteryArgs, ReportingConfig};
use super::{Action, Definition, Extend, Fingerprint, FromZigbee, FzImpl, GetImpl, Meta, Payload, Poll, ScriptFn, SetImpl, SetResult, ToZigbee, ZclMessage};
use crate::zcl;

type RhaiResult<T> = std::result::Result<T, Box<EvalAltResult>>;

/// `device(#{...})` calls collected while a file is evaluated.
pub type Collector = Arc<Mutex<Vec<Map>>>;

fn err<T>(msg: impl Into<String>) -> RhaiResult<T> {
    Err(msg.into().into())
}

fn to_json(d: &Dynamic) -> Json {
    normalize_numbers(rhai::serde::from_dynamic(d).unwrap_or(Json::Null))
}

/// JavaScript has a single number type: publish whole floats (`2300.0`) as integers.
fn normalize_numbers(j: Json) -> Json {
    match j {
        Json::Number(n) if n.is_f64() => super::number_json(n.as_f64().unwrap_or_default()),
        Json::Array(a) => Json::Array(a.into_iter().map(normalize_numbers).collect()),
        Json::Object(o) => Json::Object(o.into_iter().map(|(k, v)| (k, normalize_numbers(v))).collect()),
        other => other,
    }
}

fn to_dyn(j: &Json) -> Dynamic {
    rhai::serde::to_dynamic(j).unwrap_or(Dynamic::UNIT)
}

fn strings(d: &Dynamic) -> Vec<String> {
    if d.is_string() {
        return vec![d.to_string()];
    }
    d.clone().into_array().unwrap_or_default().iter().map(ToString::to_string).collect()
}

fn opt_u16(opts: &Map, key: &str) -> Option<u16> {
    opts.get(key).and_then(|v| v.as_int().ok()).and_then(|v| u16::try_from(v).ok())
}

fn opt_endpoint(opts: &Map) -> Option<u8> {
    opts.get("endpoint").and_then(|v| v.as_int().ok()).and_then(|v| u8::try_from(v).ok())
}

fn attr_name(d: &Dynamic) -> String {
    d.as_int().map_or_else(|_| d.to_string(), |i| i.to_string())
}

pub fn engine() -> (Engine, Collector) {
    let collector = Collector::default();
    let mut engine = Engine::new();
    engine.set_optimization_level(OptimizationLevel::Full);
    engine.set_max_operations(1_000_000);
    engine.set_max_expr_depths(128, 64);

    engine
        .register_type_with_name::<Expose>("Expose")
        .register_type_with_name::<FromZigbee>("FromZigbee")
        .register_type_with_name::<ToZigbee>("ToZigbee")
        .register_type_with_name::<Extend>("Extend")
        .register_type_with_name::<Action>("Action");

    register_expose_builders(&mut engine);
    engine.register_static_module("e", expose_module().into());
    engine.register_static_module("access", access_module().into());
    engine.register_static_module("fz", fz_module().into());
    engine.register_static_module("tz", tz_module().into());
    engine.register_static_module("zcl", zcl_module().into());
    engine.register_static_module("lumi", lumi_module().into());

    let c = collector.clone();
    engine.register_fn("device", move |def: Map| {
        c.lock().expect("poisoned").push(def);
    });
    engine.register_fn("battery", || native::battery(BatteryArgs::default()));
    engine.register_fn("battery", |args: Map| -> RhaiResult<Extend> { Ok(native::battery(battery_args(&args)?)) });
    engine.register_fn("ias_zone_alarm", |args: Map| -> RhaiResult<Extend> {
        let zone_type = args.get("zone_type").map(ToString::to_string).ok_or("ias_zone_alarm: missing zone_type")?;
        let attrs = args.get("zone_attributes").map(strings).unwrap_or_default();
        native::ias_zone_alarm(&zone_type, attrs).map_err(|e| e.to_string().into())
    });
    engine.register_fn("precision_round", |v: f64, n: i64| super::precision_round(v, n.clamp(0, 10) as u32));
    engine.register_fn("precision_round", |v: i64, n: i64| super::precision_round(v as f64, n.clamp(0, 10) as u32));
    (engine, collector)
}

fn register_expose_builders(engine: &mut Engine) {
    engine
        .register_fn("with_unit", |e: &mut Expose, v: &str| e.clone().with_unit(v))
        .register_fn("with_description", |e: &mut Expose, v: &str| e.clone().with_description(v))
        .register_fn("with_label", |e: &mut Expose, v: &str| e.clone().with_label(v))
        .register_fn("with_category", |e: &mut Expose, v: &str| e.clone().with_category(v))
        .register_fn("with_access", |e: &mut Expose, v: i64| e.clone().with_access(v))
        .register_fn("with_property", |e: &mut Expose, v: &str| e.clone().with_property(v))
        .register_fn("with_endpoint", |e: &mut Expose, v: &str| e.clone().with_endpoint(v))
        .register_fn("with_value_min", |e: &mut Expose, v: i64| e.clone().with_value_min(v.into()))
        .register_fn("with_value_min", |e: &mut Expose, v: f64| e.clone().with_value_min(v.into()))
        .register_fn("with_value_max", |e: &mut Expose, v: i64| e.clone().with_value_max(v.into()))
        .register_fn("with_value_max", |e: &mut Expose, v: f64| e.clone().with_value_max(v.into()))
        .register_fn("with_value_step", |e: &mut Expose, v: i64| e.clone().with_value_step(v.into()))
        .register_fn("with_value_step", |e: &mut Expose, v: f64| e.clone().with_value_step(v.into()))
        .register_get("name", |e: &mut Expose| e.name.clone().unwrap_or_default());
}

fn expose_module() -> Module {
    let mut m = Module::new();
    macro_rules! preset {
        ($($name:literal => $f:expr),* $(,)?) => {
            $( FuncRegistration::new($name).set_into_module(&mut m, $f); )*
        };
    }
    preset! {
        "switch_" => presets::switch,
        "power" => presets::power,
        "energy" => presets::energy,
        "voltage" => presets::voltage,
        "current" => presets::current,
        "device_temperature" => presets::device_temperature,
        "power_outage_memory" => presets::power_outage_memory,
        "consumer_connected" => presets::consumer_connected,
        "led_disabled_night" => presets::led_disabled_night,
        "button_lock" => presets::button_lock,
        "battery" => presets::battery,
        "battery_low" => presets::battery_low,
        "battery_voltage" => presets::battery_voltage,
        "contact" => presets::contact,
        "tamper" => presets::tamper,
    }
    FuncRegistration::new("overload_protection").set_into_module(&mut m, presets::overload_protection);
    FuncRegistration::new("auto_off").set_into_module(&mut m, presets::auto_off);
    FuncRegistration::new("numeric").set_into_module(&mut m, |name: &str, a: i64| Expose::numeric(name, a));
    FuncRegistration::new("text").set_into_module(&mut m, |name: &str, a: i64| Expose::text(name, a));
    FuncRegistration::new("binary")
        .set_into_module(&mut m, |name: &str, a: i64, on: Dynamic, off: Dynamic| Expose::binary(name, a, to_json(&on), to_json(&off)));
    FuncRegistration::new("enum_").set_into_module(&mut m, |name: &str, a: i64, values: Array| {
        Expose::enumeration(name, a, values.iter().map(to_json).collect())
    });
    m
}

fn access_module() -> Module {
    let mut m = Module::new();
    for (name, v) in [
        ("STATE", access::STATE),
        ("SET", access::SET),
        ("GET", access::GET),
        ("STATE_SET", access::STATE_SET),
        ("STATE_GET", access::STATE_GET),
        ("ALL", access::ALL),
    ] {
        m.set_var(name, v);
    }
    m
}

fn fz_module() -> Module {
    let mut m = Module::new();
    FuncRegistration::new("on_off").set_into_module(&mut m, native::fz_on_off);
    FuncRegistration::new("electrical_measurement").set_into_module(&mut m, native::fz_electrical_measurement);
    FuncRegistration::new("metering").set_into_module(&mut m, native::fz_metering);
    FuncRegistration::new("device_temperature").set_into_module(&mut m, native::fz_device_temperature);
    m
}

fn tz_module() -> Module {
    let mut m = Module::new();
    FuncRegistration::new("on_off").set_into_module(&mut m, native::tz_on_off);
    m
}

fn command_id(cluster: &str, command: &Dynamic) -> RhaiResult<(u8, bool)> {
    if let Ok(id) = command.as_int() {
        return Ok((u8::try_from(id).map_err(|_| "command id out of range")?, true));
    }
    let name = command.to_string();
    Ok(match (cluster, name.as_str()) {
        ("genOnOff", "off") => (0, true),
        ("genOnOff", "on") => (1, true),
        ("genOnOff", "toggle") => (2, true),
        ("genIdentify", "identify") => (0, true),
        ("ssIasZone", "enrollRsp") => (0, true),
        _ => return err(format!("unknown command '{name}' of cluster '{cluster}', use the numeric id")),
    })
}

fn zcl_module() -> Module {
    let mut m = Module::new();
    fn read(cluster: &str, attrs: Array, opts: &Map) -> Action {
        Action::Read {
            endpoint: opt_endpoint(opts),
            cluster: cluster.into(),
            attributes: attrs.iter().map(attr_name).collect(),
            manufacturer_code: opt_u16(opts, "manufacturer_code"),
        }
    }
    fn write(cluster: &str, attr: Dynamic, data_type: &str, value: Dynamic, opts: &Map) -> RhaiResult<Action> {
        let dt = zcl::data_type_from_name(data_type).ok_or_else(|| format!("unknown data type '{data_type}'"))?;
        Ok(Action::Write {
            endpoint: opt_endpoint(opts),
            cluster: cluster.into(),
            attributes: vec![(attr_name(&attr), Some(dt), to_json(&value))],
            manufacturer_code: opt_u16(opts, "manufacturer_code"),
            disable_response: opts.get("disable_response").and_then(|v| v.as_bool().ok()).unwrap_or(false),
        })
    }
    fn command(cluster: &str, cmd: Dynamic, payload: Array, opts: &Map) -> RhaiResult<Action> {
        let (command, cluster_specific) = command_id(cluster, &cmd)?;
        let payload = payload
            .iter()
            .map(|b| b.as_int().ok().and_then(|b| u8::try_from(b).ok()).ok_or("payload must be an array of bytes"))
            .collect::<std::result::Result<Vec<u8>, _>>()?;
        Ok(Action::Command {
            endpoint: opt_endpoint(opts),
            cluster: cluster.into(),
            command,
            cluster_specific,
            payload,
            manufacturer_code: opt_u16(opts, "manufacturer_code"),
        })
    }
    FuncRegistration::new("read").set_into_module(&mut m, |c: &str, a: Array| read(c, a, &Map::new()));
    FuncRegistration::new("read").set_into_module(&mut m, |c: &str, a: Array, o: Map| read(c, a, &o));
    FuncRegistration::new("write")
        .set_into_module(&mut m, |c: &str, a: Dynamic, t: &str, v: Dynamic| write(c, a, t, v, &Map::new()));
    FuncRegistration::new("write").set_into_module(&mut m, |c: &str, a: Dynamic, t: &str, v: Dynamic, o: Map| write(c, a, t, v, &o));
    FuncRegistration::new("command").set_into_module(&mut m, |c: &str, cmd: Dynamic| command(c, cmd, Array::new(), &Map::new()));
    FuncRegistration::new("command").set_into_module(&mut m, |c: &str, cmd: Dynamic, p: Array| command(c, cmd, p, &Map::new()));
    FuncRegistration::new("command").set_into_module(&mut m, |c: &str, cmd: Dynamic, p: Array, o: Map| command(c, cmd, p, &o));
    FuncRegistration::new("bind").set_into_module(&mut m, |c: &str| Action::Bind { endpoint: None, cluster: c.into() });
    FuncRegistration::new("report").set_into_module(&mut m, |c: &str, a: &str, min: i64, max: i64, change: Dynamic| -> RhaiResult<Action> {
        Ok(Action::ConfigureReporting {
            endpoint: None,
            cluster: c.into(),
            attribute: a.into(),
            min: u16::try_from(min).map_err(|_| "min out of range")?,
            max: u16::try_from(max).map_err(|_| "max out of range")?,
            change: to_json(&change),
        })
    });
    m
}

fn lumi_module() -> Module {
    let mut m = Module::new();
    m.set_var("MANUFACTURER_CODE", 0x115f_i64);
    FuncRegistration::new("parse_struct").set_into_module(&mut m, |data: Array| -> Dynamic {
        let bytes: Vec<u8> = data.iter().filter_map(|b| b.as_int().ok()).map(|b| b as u8).collect();
        to_dyn(&Json::Object(zcl::parse_lumi_struct(&bytes)))
    });
    m
}

fn reporting_config(d: Option<&Dynamic>, default: ReportingConfig) -> RhaiResult<ReportingConfig> {
    let Some(map) = d.and_then(|d| d.clone().try_cast::<Map>()) else { return Ok(default) };
    let get = |k: &str, def: i64| map.get(k).and_then(|v| v.as_int().ok()).unwrap_or(def);
    Ok(ReportingConfig {
        min: u16::try_from(get("min", default.min.into())).map_err(|_| "min out of range")?,
        max: u16::try_from(get("max", default.max.into())).map_err(|_| "max out of range")?,
        change: get("change", default.change),
    })
}

fn battery_args(m: &Map) -> RhaiResult<BatteryArgs> {
    let d = BatteryArgs::default();
    let flag = |k: &str, def: bool| m.get(k).and_then(|v| v.as_bool().ok()).unwrap_or(def);
    Ok(BatteryArgs {
        percentage: flag("percentage", d.percentage),
        voltage: flag("voltage", d.voltage),
        low_status: flag("low_status", d.low_status),
        percentage_reporting: flag("percentage_reporting", d.percentage_reporting),
        voltage_reporting: flag("voltage_reporting", d.voltage_reporting),
        dont_divide_percentage: flag("dont_divide_percentage", d.dont_divide_percentage),
        percentage_reporting_config: reporting_config(m.get("percentage_reporting_config"), d.percentage_reporting_config)?,
        voltage_reporting_config: reporting_config(m.get("voltage_reporting_config"), d.voltage_reporting_config)?,
    })
}

// --- loading ------------------------------------------------------------------------------

pub fn load_file(engine: &Engine, collector: &Collector, path: &Path) -> Result<Vec<Definition>> {
    let ast = engine.compile_file(path.to_path_buf()).map_err(|e| anyhow!("{}: {e}", path.display()))?;
    collector.lock().expect("poisoned").clear();
    engine.run_ast(&ast).map_err(|e| anyhow!("{}: {e}", path.display()))?;
    let raw = std::mem::take(&mut *collector.lock().expect("poisoned"));
    let ast = Arc::new(ast);
    raw.into_iter()
        .map(|m| parse_definition(m, &ast).with_context(|| path.display().to_string()))
        .collect()
}

fn get_str(m: &Map, key: &str) -> Result<String> {
    m.get(key).map(ToString::to_string).ok_or_else(|| anyhow!("missing '{key}'"))
}

fn get_array(m: &Map, key: &str) -> Array {
    m.get(key).and_then(|v| v.clone().into_array().ok()).unwrap_or_default()
}

fn cast_all<T: Clone + 'static>(items: Array, what: &str) -> Result<Vec<T>> {
    items
        .into_iter()
        .map(|d| {
            let t = d.type_name();
            d.try_cast::<T>().ok_or_else(|| anyhow!("expected {what}, got {t}"))
        })
        .collect()
}

fn script_fn(d: Option<&Dynamic>, ast: &Arc<rhai::AST>) -> Option<ScriptFn> {
    d.and_then(|d| d.clone().try_cast::<FnPtr>()).map(|ptr| ScriptFn { ptr, ast: ast.clone() })
}

fn parse_definition(m: Map, ast: &Arc<rhai::AST>) -> Result<Definition> {
    let fingerprint = get_array(&m, "fingerprint")
        .into_iter()
        .filter_map(|f| f.try_cast::<Map>())
        .map(|f| Fingerprint {
            model_id: f.get("model_id").map(ToString::to_string),
            manufacturer_name: f.get("manufacturer_name").map(ToString::to_string),
        })
        .collect();

    let mut from_zigbee = vec![];
    for item in get_array(&m, "from_zigbee") {
        if let Some(native) = item.clone().try_cast::<FromZigbee>() {
            from_zigbee.push(native);
            continue;
        }
        let Some(map) = item.try_cast::<Map>() else { bail!("from_zigbee entries must be fz::* or maps") };
        from_zigbee.push(FromZigbee {
            cluster: get_str(&map, "cluster")?,
            types: map.get("types").or_else(|| map.get("type")).map(strings).unwrap_or_default(),
            options: cast_all(get_array(&map, "options"), "Expose")?,
            convert: FzImpl::Script(script_fn(map.get("convert"), ast).ok_or_else(|| anyhow!("from_zigbee: 'convert' must be a function"))?),
        });
    }

    let mut to_zigbee = vec![];
    for item in get_array(&m, "to_zigbee") {
        if let Some(native) = item.clone().try_cast::<ToZigbee>() {
            to_zigbee.push(native);
            continue;
        }
        let Some(map) = item.try_cast::<Map>() else { bail!("to_zigbee entries must be tz::* or maps") };
        to_zigbee.push(ToZigbee {
            keys: map.get("key").or_else(|| map.get("keys")).map(strings).unwrap_or_default(),
            options: cast_all(get_array(&map, "options"), "Expose")?,
            set: script_fn(map.get("convert_set"), ast).map(SetImpl::Script),
            get: script_fn(map.get("convert_get"), ast).map(GetImpl::Script),
        });
    }

    let poll = match m.get("poll") {
        None => vec![],
        Some(p) => {
            let items = if p.is_array() { p.clone().into_array().unwrap_or_default() } else { vec![p.clone()] };
            items
                .into_iter()
                .filter_map(|i| i.try_cast::<Map>())
                .map(|p| -> Result<Poll> {
                    Ok(Poll {
                        interval_secs: p.get("interval").and_then(|v| v.as_int().ok()).unwrap_or(0).max(0) as u64,
                        actions: cast_all(get_array(&p, "actions"), "Action")?,
                    })
                })
                .collect::<Result<_>>()?
        }
    };

    let def = Definition {
        zigbee_model: m.get("zigbee_model").map(strings).unwrap_or_default(),
        fingerprint,
        model: get_str(&m, "model")?,
        vendor: get_str(&m, "vendor")?,
        description: get_str(&m, "description")?,
        exposes: cast_all(get_array(&m, "exposes"), "Expose")?,
        options: cast_all(get_array(&m, "options"), "Expose")?,
        from_zigbee,
        to_zigbee,
        configure: cast_all(get_array(&m, "configure"), "Action")?,
        poll,
        device_type: m.get("device_type").map(ToString::to_string),
    };
    let extends = cast_all(get_array(&m, "extend"), "Extend")?;
    Ok(def.finalize(extends))
}

// --- calling script converters -------------------------------------------------------------

fn meta_dyn(meta: &Meta) -> Dynamic {
    to_dyn(&serde_json::json!({
        "model": meta.model,
        "options": meta.options,
        "state": meta.state,
        "device": {
            "ieee_address": meta.device.ieee_addr,
            "model_id": meta.device.model_id,
            "manufacturer_name": meta.device.manuf_name,
        },
    }))
}

fn call(engine: &Engine, f: &ScriptFn, args: Vec<Dynamic>) -> Result<Dynamic> {
    f.ptr.call::<Dynamic>(engine, &f.ast, args).map_err(|e| anyhow!("{e}"))
}

pub fn call_fz(engine: &Engine, f: &ScriptFn, msg: &ZclMessage, meta: &Meta) -> Result<Option<Payload>> {
    let msg_dyn = to_dyn(&serde_json::json!({
        "cluster": msg.cluster,
        "type": msg.msg_type,
        "endpoint": msg.endpoint,
        "data": msg.data,
        "linkquality": msg.linkquality,
    }));
    let out = call(engine, f, vec![msg_dyn, meta_dyn(meta)])?;
    if out.is_unit() {
        return Ok(None);
    }
    match to_json(&out) {
        Json::Object(map) => Ok(Some(map)),
        other => bail!("fromZigbee converter must return a map or (), got {other}"),
    }
}

fn actions(d: Dynamic) -> Result<Vec<Action>> {
    if d.is_unit() {
        return Ok(vec![]);
    }
    if let Some(a) = d.clone().try_cast::<Action>() {
        return Ok(vec![a]);
    }
    cast_all(d.into_array().map_err(|t| anyhow!("expected array of actions, got {t}"))?, "Action")
}

pub fn call_set(engine: &Engine, f: &ScriptFn, key: &str, value: &Json, meta: &Meta) -> Result<SetResult> {
    let out = call(engine, f, vec![ImmutableString::from(key).into(), to_dyn(value), meta_dyn(meta)])?;
    if let Some(map) = out.clone().try_cast::<Map>() {
        let state = match map.get("state").map(to_json) {
            Some(Json::Object(s)) => s,
            _ => Payload::new(),
        };
        return Ok(SetResult { actions: actions(map.get("actions").cloned().unwrap_or(Dynamic::UNIT))?, state });
    }
    Ok(SetResult { actions: actions(out)?, state: Payload::new() })
}

pub fn call_get(engine: &Engine, f: &ScriptFn, key: &str, meta: &Meta) -> Result<Vec<Action>> {
    actions(call(engine, f, vec![ImmutableString::from(key).into(), meta_dyn(meta)])?)
}
