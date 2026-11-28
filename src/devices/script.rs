//! Rhai integration: the script API exposed to device definition files and the glue that
//! calls script converters.
//!
//! Script API (see `devices/<brand>/<device>.rhai`):
//!
//! * `device(#{ ... })` registers a definition.
//! * `e::*` expose presets / constructors (`e::switch_()`, `e::numeric(name, access)`, ...)
//!   with builder methods (`.with_unit()`, `.with_description()`, ...). Rhai keywords get a
//!   trailing underscore (`switch` -> `switch_`, `enum` -> `enum_`).
//! * `access::STATE`, `access::SET`, `access::GET`, `access::STATE_SET`, `access::STATE_GET`, `access::ALL`
//! * `fz::*` / `tz::*` native converters, `battery(#{..})` / `ias_zone_alarm(#{..})` extends.
//! * `zcl::read / write / command / bind / report` build device actions.
//! * `lumi::parse_struct(bytes)` decodes Xiaomi/Lumi TLV structs, `precision_round(v, n)`.
//! * `tuya::base()` / `tuya::electricity_measurement_poll()` Tuya extends.
//! * `zcl::save_attributes(cluster, #{..})` caches attribute values (e.g. fixed divisors).
//! * Modern extends: `on_off`, `binary`, `numeric`, `enum_lookup`, `temperature`, `humidity`,
//!   `identify`, `light`, `bind_cluster`, `force_power_source`, `quirk_checkin_interval`,
//!   `custom_cluster`; `sonoff::*`, `tuya::light`, Tuya datapoints (`tuya::dp_value`, `tuya::send_dp`).
//! * Multi endpoint: `device_endpoints(#{ endpoints, multi_endpoint_skip })`, `endpoint_names` of
//!   extends, `endpoints` of script toZigbee converters, `postfix_with_endpoint_name(..)`,
//!   `zcl::for_endpoints(ids, actions)`.
//! * Device dependent exposes: `device_exposes: [..]` with `e::if_endpoints(exposes, ids)`;
//!   local extends `extend(#{ .. })`; `zcl::expect_read(..)` checks a read result.

use std::path::Path;
use std::sync::{Arc, Mutex};

use anyhow::{Context, Result, anyhow, bail};
use rhai::{
    Array, Dynamic, Engine, EvalAltResult, FnPtr, FuncRegistration, ImmutableString, Map, Module,
    OptimizationLevel,
};
use serde_json::Value as Json;

use super::exposes::{Expose, access, presets};
use super::light;
use super::native::{self, BatteryArgs, ReportingConfig};
use super::{
    Action, Definition, DefinitionBody, Extend, Fingerprint, FingerprintEndpoint, FromZigbee,
    FzImpl, GetImpl, Meta, Payload, Poll, ScriptFn, SetImpl, SetResult, ToZigbee, WhiteLabel,
    ZclAction, ZclMessage,
};
use crate::protocol::zcl;

type RhaiResult<T> = std::result::Result<T, Box<EvalAltResult>>;

/// `device(#{...})` calls collected while a file is evaluated.
pub type Collector = Arc<Mutex<Vec<Map>>>;

/// `extend(#{..})`: a local modern extend, parsed with the definition (its closures need the
/// script's functions).
#[derive(Clone)]
pub struct ScriptExtend(Map);

/// `e::if_endpoints(exposes, [ids])`: exposes of a device having all these endpoints (herdsman
/// `device.getEndpoint(id) !== undefined`); `dummy` decides for herdsman's dummy device.
#[derive(Clone)]
pub struct DeviceExpose {
    exposes: Vec<Expose>,
    endpoints: Vec<u8>,
    dummy: bool,
}

impl DeviceExpose {
    fn applies(&self, device: Option<&crate::database::DeviceRecord>) -> bool {
        match device {
            None => self.dummy,
            Some(d) => self.endpoints.iter().all(|e| d.ep_list.contains(e)),
        }
    }
}

/// `endpoint_names: [..]` of an extend.
fn endpoint_names(m: &Map) -> Option<Vec<String>> {
    m.get("endpoint_names").map(strings)
}

/// `#{ l1: 1, l2: 2 }` (sorted by name) or `[["l1", 1], ["l2", 2]]` (in order).
fn endpoint_map(d: Option<&Dynamic>) -> RhaiResult<Vec<(String, u8)>> {
    let id = |v: &Dynamic| -> RhaiResult<u8> {
        v.as_int()
            .ok()
            .and_then(|i| u8::try_from(i).ok())
            .ok_or_else(|| "endpoint IDs must be numbers 0..255".into())
    };
    let Some(d) = d else {
        return err("missing 'endpoints'");
    };
    if let Some(map) = d.clone().try_cast::<Map>() {
        return map
            .iter()
            .map(|(k, v)| Ok((k.to_string(), id(v)?)))
            .collect();
    }
    d.clone()
        .into_array()
        .map_err(|_| "'endpoints' must be a map or an array of [name, id]")?
        .into_iter()
        .map(|i| {
            let a = i
                .into_array()
                .ok()
                .filter(|a| a.len() == 2)
                .ok_or("'endpoints' entries must be [name, id]")?;
            Ok((a[0].to_string(), id(&a[1])?))
        })
        .collect()
}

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
        Json::Object(o) => Json::Object(
            o.into_iter()
                .map(|(k, v)| (k, normalize_numbers(v)))
                .collect(),
        ),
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
    d.clone()
        .into_array()
        .unwrap_or_default()
        .iter()
        .map(ToString::to_string)
        .collect()
}

fn opt_u16(opts: &Map, key: &str) -> Option<u16> {
    opts.get(key)
        .and_then(|v| v.as_int().ok())
        .and_then(|v| u16::try_from(v).ok())
}

fn opt_endpoint(opts: &Map) -> Option<u8> {
    opts.get("endpoint")
        .and_then(|v| v.as_int().ok())
        .and_then(|v| u8::try_from(v).ok())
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
        .register_type_with_name::<Action>("Action")
        .register_type_with_name::<ScriptExtend>("ScriptExtend")
        .register_type_with_name::<DeviceExpose>("DeviceExpose");

    register_expose_builders(&mut engine);
    engine.register_static_module("e", expose_module().into());
    engine.register_static_module("access", access_module().into());
    engine.register_static_module("fz", fz_module().into());
    engine.register_static_module("tz", tz_module().into());
    engine.register_static_module("zcl", zcl_module().into());
    engine.register_static_module("lumi", lumi_module().into());
    engine.register_static_module("tuya", tuya_module().into());
    engine.register_static_module("sonoff", sonoff_module().into());
    engine.register_static_module("shelly", shelly_module().into());
    register_extends(&mut engine);

    // impure: the optimizer must not evaluate (and drop) `device(...)` with constant arguments
    let c = collector.clone();
    FuncRegistration::new("device")
        .with_purity(false)
        .register_into_engine(&mut engine, move |def: Map| {
            c.lock().expect("poisoned").push(def);
        });
    engine.register_fn("battery", || native::battery(BatteryArgs::default()));
    engine.register_fn("battery", |args: Map| -> RhaiResult<Extend> {
        Ok(native::battery(battery_args(&args)?))
    });
    engine.register_fn("ias_zone_alarm", |args: Map| -> RhaiResult<Extend> {
        let zone_type = args
            .get("zone_type")
            .map(ToString::to_string)
            .ok_or("ias_zone_alarm: missing zone_type")?;
        let attrs = args.get("zone_attributes").map(strings).unwrap_or_default();
        native::ias_zone_alarm(&zone_type, attrs).map_err(|e| e.to_string().into())
    });
    // utils.hasAlreadyProcessedMessage(msg, model)
    engine.register_fn("already_processed", |msg: Map, meta: Map| -> bool {
        let tsn = msg.get("tsn").and_then(|v| v.as_int().ok());
        let ieee = meta
            .get("device")
            .and_then(|d| d.clone().try_cast::<Map>())
            .and_then(|d| d.get("ieee_address").map(ToString::to_string))
            .unwrap_or_default();
        let endpoint = msg
            .get("endpoint")
            .and_then(|v| v.as_int().ok())
            .unwrap_or(0);
        tsn.is_some_and(|tsn| native::already_processed(&format!("{ieee}-{endpoint}"), tsn))
    });
    // utils.postfixWithEndpointName(value, msg, model, meta)
    engine.register_fn(
        "postfix_with_endpoint_name",
        |value: &str, msg: Map, meta: Map| -> String {
            let get = |k: &str| meta.get(k).cloned().unwrap_or(Dynamic::UNIT);
            let skip = strings(&get("multi_endpoint_skip"));
            if get("multi_endpoint").as_bool() != Ok(true) || skip.iter().any(|s| s == value) {
                return value.to_string();
            }
            let name = if get("endpoints_defined").as_bool() == Ok(true) {
                msg.get("endpoint_name")
                    .filter(|n| !n.is_unit())
                    .map(ToString::to_string)
            } else {
                msg.get("endpoint").map(ToString::to_string)
            };
            match name {
                Some(n) => format!("{value}_{n}"),
                None => value.to_string(),
            }
        },
    );
    engine.register_fn("precision_round", |v: f64, n: i64| {
        super::precision_round(v, n.clamp(0, 10) as u32)
    });
    engine.register_fn("precision_round", |v: i64, n: i64| {
        super::precision_round(v as f64, n.clamp(0, 10) as u32)
    });
    (engine, collector)
}

fn register_expose_builders(engine: &mut Engine) {
    engine
        .register_fn("with_feature", |e: &mut Expose, f: Expose| {
            e.clone().with_feature(f)
        })
        .register_fn("with_unit", |e: &mut Expose, v: &str| {
            e.clone().with_unit(v)
        })
        .register_fn("with_description", |e: &mut Expose, v: &str| {
            e.clone().with_description(v)
        })
        .register_fn("with_label", |e: &mut Expose, v: &str| {
            e.clone().with_label(v)
        })
        .register_fn("with_category", |e: &mut Expose, v: &str| {
            e.clone().with_category(v)
        })
        .register_fn("with_access", |e: &mut Expose, v: i64| {
            e.clone().with_access(v)
        })
        .register_fn("with_property", |e: &mut Expose, v: &str| {
            e.clone().with_property(v)
        })
        .register_fn("with_endpoint", |e: &mut Expose, v: &str| {
            e.clone().with_endpoint(v)
        })
        .register_fn("with_value_min", |e: &mut Expose, v: i64| {
            e.clone().with_value_min(v.into())
        })
        .register_fn("with_value_min", |e: &mut Expose, v: f64| {
            e.clone().with_value_min(v.into())
        })
        .register_fn("with_value_max", |e: &mut Expose, v: i64| {
            e.clone().with_value_max(v.into())
        })
        .register_fn("with_value_max", |e: &mut Expose, v: f64| {
            e.clone().with_value_max(v.into())
        })
        .register_fn("with_value_step", |e: &mut Expose, v: i64| {
            e.clone().with_value_step(v.into())
        })
        .register_fn("with_value_step", |e: &mut Expose, v: f64| {
            e.clone().with_value_step(v.into())
        })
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
        "measurement_poll_interval" => presets::measurement_poll_interval,
        "temperature" => presets::temperature,
        "humidity" => presets::humidity,
        "effect" => presets::effect,
    }
    FuncRegistration::new("power_outage_count")
        .set_into_module(&mut m, || presets::power_outage_count(true));
    FuncRegistration::new("power_outage_count")
        .set_into_module(&mut m, presets::power_outage_count);
    FuncRegistration::new("trigger_count").set_into_module(&mut m, || presets::trigger_count(true));
    FuncRegistration::new("trigger_count").set_into_module(&mut m, presets::trigger_count);
    FuncRegistration::new("overload_protection")
        .set_into_module(&mut m, presets::overload_protection);
    FuncRegistration::new("auto_off").set_into_module(&mut m, presets::auto_off);
    FuncRegistration::new("numeric")
        .set_into_module(&mut m, |name: &str, a: i64| Expose::numeric(name, a));
    FuncRegistration::new("text")
        .set_into_module(&mut m, |name: &str, a: i64| Expose::text(name, a));
    FuncRegistration::new("binary").set_into_module(
        &mut m,
        |name: &str, a: i64, on: Dynamic, off: Dynamic| {
            Expose::binary(name, a, to_json(&on), to_json(&off))
        },
    );
    FuncRegistration::new("composite")
        .set_into_module(&mut m, |name: &str, property: &str, a: i64| {
            Expose::composite(name, property, a)
        });
    fn if_endpoints(exposes: Dynamic, ids: Array, dummy: bool) -> RhaiResult<DeviceExpose> {
        let exposes = match exposes.clone().try_cast::<Expose>() {
            Some(e) => vec![e],
            None => exposes
                .into_array()
                .map_err(|_| "if_endpoints: expected an expose or an array of exposes")?
                .into_iter()
                .map(|e| {
                    e.try_cast::<Expose>()
                        .ok_or("if_endpoints: expected exposes")
                })
                .collect::<std::result::Result<_, _>>()?,
        };
        let endpoints = ids
            .iter()
            .map(|i| {
                i.as_int()
                    .ok()
                    .and_then(|i| u8::try_from(i).ok())
                    .ok_or("if_endpoints: endpoint IDs must be numbers")
            })
            .collect::<std::result::Result<_, _>>()?;
        Ok(DeviceExpose {
            exposes,
            endpoints,
            dummy,
        })
    }
    FuncRegistration::new("if_endpoints")
        .set_into_module(&mut m, |x: Dynamic, ids: Array| if_endpoints(x, ids, true));
    FuncRegistration::new("if_endpoints")
        .set_into_module(&mut m, |x: Dynamic, ids: Array, o: Map| {
            if_endpoints(x, ids, flag(&o, "dummy", true))
        });
    FuncRegistration::new("action").set_into_module(&mut m, |values: Array| {
        presets::action(values.iter().map(to_json).collect())
    });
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
    FuncRegistration::new("electrical_measurement")
        .set_into_module(&mut m, native::fz_electrical_measurement);
    FuncRegistration::new("metering").set_into_module(&mut m, native::fz_metering);
    FuncRegistration::new("device_temperature")
        .set_into_module(&mut m, native::fz_device_temperature);
    FuncRegistration::new("temperature").set_into_module(&mut m, native::fz_temperature);
    FuncRegistration::new("humidity").set_into_module(&mut m, native::fz_humidity);
    FuncRegistration::new("command_toggle").set_into_module(&mut m, native::fz_command_toggle);
    FuncRegistration::new("power_on_behavior")
        .set_into_module(&mut m, native::fz_power_on_behavior);
    FuncRegistration::new("battery").set_into_module(&mut m, || native::fz_battery(None, false));
    FuncRegistration::new("battery").set_into_module(
        &mut m,
        |args: Map| -> RhaiResult<FromZigbee> {
            let vtp = match args
                .get("voltage_to_percentage")
                .and_then(|v| v.clone().try_cast::<Map>())
            {
                Some(r) => Some((
                    opt_f64(&r, "min").ok_or("voltage_to_percentage.min missing")?,
                    opt_f64(&r, "max").ok_or("voltage_to_percentage.max missing")?,
                )),
                None => None,
            };
            Ok(native::fz_battery(
                vtp,
                flag(&args, "dont_divide_percentage", false),
            ))
        },
    );
    m
}

fn tz_module() -> Module {
    let mut m = Module::new();
    FuncRegistration::new("on_off").set_into_module(&mut m, native::tz_on_off);
    FuncRegistration::new("power_on_behavior")
        .set_into_module(&mut m, native::tz_power_on_behavior);
    FuncRegistration::new("light_onoff_brightness").set_into_module(&mut m, || {
        light::tz_light_onoff_brightness(light::LightMeta::default(), false)
    });
    FuncRegistration::new("light_onoff_brightness").set_into_module(&mut m, |args: Map| {
        let lm = light::LightMeta {
            turns_off_at_brightness1: flag(&args, "turns_off_at_brightness1", false),
            move_to_level_with_on_off_disable: flag(
                &args,
                "move_to_level_with_on_off_disable",
                false,
            ),
            ..Default::default()
        };
        light::tz_light_onoff_brightness(lm, flag(&args, "transition_fix", false))
    });
    m
}

fn command_id(cluster: &str, command: &Dynamic) -> RhaiResult<(u8, bool)> {
    if let Ok(id) = command.as_int() {
        return Ok((
            u8::try_from(id).map_err(|_| "command id out of range")?,
            true,
        ));
    }
    let name = command.to_string();
    Ok(match (cluster, name.as_str()) {
        ("genOnOff", "off") => (0, true),
        ("genOnOff", "on") => (1, true),
        ("genOnOff", "toggle") => (2, true),
        ("genIdentify", "identify") => (0, true),
        ("ssIasZone", "enrollRsp") => (0, true),
        _ => {
            return err(format!(
                "unknown command '{name}' of cluster '{cluster}', use the numeric id"
            ));
        }
    })
}

/// `#{ profile: 0xc001 }` (herdsman `{profileId}`) sends the action with that profile.
fn with_profile(action: ZclAction, opts: &Map) -> Action {
    match opt_u16(opts, "profile") {
        Some(profile) => Action::WithProfile {
            profile,
            action: Box::new(action),
        },
        None => Action::Zcl(action),
    }
}

fn zcl_module() -> Module {
    let mut m = Module::new();
    fn read(cluster: &str, attrs: Array, opts: &Map) -> Action {
        with_profile(
            ZclAction::Read {
                endpoint: opt_endpoint(opts),
                cluster: cluster.into(),
                attributes: attrs.iter().map(attr_name).collect(),
                manufacturer_code: opt_u16(opts, "manufacturer_code"),
            },
            opts,
        )
    }
    fn write(
        cluster: &str,
        attr: Dynamic,
        data_type: &str,
        value: Dynamic,
        opts: &Map,
    ) -> RhaiResult<Action> {
        let dt = zcl::data_type_from_name(data_type)
            .ok_or_else(|| format!("unknown data type '{data_type}'"))?;
        Ok(with_profile(
            ZclAction::Write {
                endpoint: opt_endpoint(opts),
                cluster: cluster.into(),
                attributes: vec![(attr_name(&attr), Some(dt), to_json(&value))],
                manufacturer_code: opt_u16(opts, "manufacturer_code"),
                disable_response: opts
                    .get("disable_response")
                    .and_then(|v| v.as_bool().ok())
                    .unwrap_or(false),
            },
            opts,
        ))
    }
    fn command(cluster: &str, cmd: Dynamic, payload: Array, opts: &Map) -> RhaiResult<Action> {
        let (command, cluster_specific) = command_id(cluster, &cmd)?;
        let payload = payload
            .iter()
            .map(|b| {
                b.as_int()
                    .ok()
                    .and_then(|b| u8::try_from(b).ok())
                    .ok_or("payload must be an array of bytes")
            })
            .collect::<std::result::Result<Vec<u8>, _>>()?;
        Ok(with_profile(
            ZclAction::Command {
                endpoint: opt_endpoint(opts),
                cluster: cluster.into(),
                command,
                cluster_specific,
                payload,
                manufacturer_code: opt_u16(opts, "manufacturer_code"),
                disable_response: opts
                    .get("disable_response")
                    .and_then(|v| v.as_bool().ok())
                    .unwrap_or(false),
            },
            opts,
        ))
    }
    fn save_attributes(cluster: &str, data: &Dynamic, opts: &Map) -> RhaiResult<Action> {
        let Json::Object(data) = to_json(data) else {
            return err("save_attributes: data must be a map");
        };
        Ok(Action::Zcl(ZclAction::SaveAttributes {
            endpoint: opt_endpoint(opts),
            cluster: cluster.into(),
            data,
        }))
    }
    FuncRegistration::new("read")
        .set_into_module(&mut m, |c: &str, a: Array| read(c, a, &Map::new()));
    FuncRegistration::new("read")
        .set_into_module(&mut m, |c: &str, a: Array, o: Map| read(c, a, &o));
    FuncRegistration::new("write")
        .set_into_module(&mut m, |c: &str, a: Dynamic, t: &str, v: Dynamic| {
            write(c, a, t, v, &Map::new())
        });
    FuncRegistration::new("write").set_into_module(
        &mut m,
        |c: &str, a: Dynamic, t: &str, v: Dynamic, o: Map| write(c, a, t, v, &o),
    );
    FuncRegistration::new("command").set_into_module(&mut m, |c: &str, cmd: Dynamic| {
        command(c, cmd, Array::new(), &Map::new())
    });
    FuncRegistration::new("command").set_into_module(&mut m, |c: &str, cmd: Dynamic, p: Array| {
        command(c, cmd, p, &Map::new())
    });
    FuncRegistration::new("command")
        .set_into_module(&mut m, |c: &str, cmd: Dynamic, p: Array, o: Map| {
            command(c, cmd, p, &o)
        });
    // `for (const id of ids) { const ep = device.getEndpoint(id); if (ep) { ...actions } }`
    FuncRegistration::new("for_endpoints").set_into_module(
        &mut m,
        |ids: Array, actions: Array| -> RhaiResult<Action> {
            let ids = ids
                .iter()
                .map(|i| {
                    i.as_int()
                        .ok()
                        .and_then(|i| u8::try_from(i).ok())
                        .ok_or("for_endpoints: endpoint IDs must be numbers")
                })
                .collect::<std::result::Result<_, _>>()?;
            let actions = cast_all(actions, "Action").map_err(|e| e.to_string())?;
            Ok(Action::ForEachEndpoint {
                endpoints: super::EndpointSelector::Ids(ids),
                actions,
            })
        },
    );
    // a read that fails with `error` unless the device answers `attribute` = `value`
    FuncRegistration::new("expect_read").set_into_module(
        &mut m,
        |read: Action, attribute: &str, value: Dynamic, error: &str| -> RhaiResult<Action> {
            let Action::Zcl(action @ ZclAction::Read { .. }) = read else {
                return err("expect_read: the first argument must be zcl::read(..)");
            };
            Ok(Action::ExpectRead {
                action: Box::new(action),
                attribute: attribute.into(),
                value: to_json(&value),
                error: error.into(),
            })
        },
    );
    FuncRegistration::new("set_power_source").set_into_module(&mut m, |p: &str| {
        Action::SetDeviceField {
            field: "powerSource".into(),
            value: Json::String(p.into()),
            only_if: None,
        }
    });
    FuncRegistration::new("save_attributes").set_into_module(&mut m, |c: &str, d: Dynamic| {
        save_attributes(c, &d, &Map::new())
    });
    FuncRegistration::new("save_attributes")
        .set_into_module(&mut m, |c: &str, d: Dynamic, o: Map| {
            save_attributes(c, &d, &o)
        });
    FuncRegistration::new("bind").set_into_module(&mut m, |c: &str| {
        Action::Zcl(ZclAction::Bind {
            endpoint: None,
            cluster: c.into(),
        })
    });
    FuncRegistration::new("bind").set_into_module(&mut m, |c: &str, o: Map| {
        Action::Zcl(ZclAction::Bind {
            endpoint: opt_endpoint(&o),
            cluster: c.into(),
        })
    });
    FuncRegistration::new("report").set_into_module(
        &mut m,
        |c: &str, a: &str, min: i64, max: i64, change: Dynamic| -> RhaiResult<Action> {
            Ok(Action::Zcl(ZclAction::ConfigureReporting {
                endpoint: None,
                cluster: c.into(),
                attribute: a.into(),
                min: u16::try_from(min).map_err(|_| "min out of range")?,
                max: u16::try_from(max).map_err(|_| "max out of range")?,
                change: to_json(&change),
            }))
        },
    );
    m
}

fn lumi_module() -> Module {
    let mut m = Module::new();
    m.set_var("MANUFACTURER_CODE", 0x115f_i64);
    FuncRegistration::new("parse_struct").set_into_module(&mut m, |data: Array| -> Dynamic {
        let bytes: Vec<u8> = data
            .iter()
            .filter_map(|b| b.as_int().ok())
            .map(|b| b as u8)
            .collect();
        to_dyn(&Json::Object(zcl::parse_lumi_struct(&bytes)))
    });
    m
}

fn tuya_module() -> Module {
    let mut m = Module::new();
    FuncRegistration::new("base").set_into_module(&mut m, || native::tuya::base("off", false));
    FuncRegistration::new("base").set_into_module(&mut m, |args: Map| -> RhaiResult<Extend> {
        let time_start = args
            .get("time_start")
            .map_or_else(|| "off".to_string(), ToString::to_string);
        if !["1970", "2000", "off"].contains(&time_start.as_str()) {
            return err(format!("tuya::base: invalid time_start '{time_start}'"));
        }
        Ok(native::tuya::base(
            &time_start,
            flag(&args, "force_time_updates", false),
        ))
    });
    FuncRegistration::new("electricity_measurement_poll").set_into_module(&mut m, || {
        native::tuya::electricity_measurement_poll(true, false)
    });
    FuncRegistration::new("electricity_measurement_poll").set_into_module(&mut m, |args: Map| {
        native::tuya::electricity_measurement_poll(
            flag(&args, "electrical_measurement", true),
            flag(&args, "metering", false),
        )
    });
    FuncRegistration::new("light").set_into_module(&mut m, |args: Map| -> RhaiResult<Extend> {
        // tuyaLight defaults: no power on behavior, color temperature without startup, red fix
        let mut a = light_args(&args, false, true)?;
        a.power_on_behavior = false;
        Ok(light::tuya_light(
            &a,
            flag(&args, "do_not_disturb", true),
            flag(&args, "color_power_on_behavior", true),
        ))
    });
    // datapoints
    for (name, v) in [
        ("DP_RAW", native::tuya::dp_type::RAW),
        ("DP_BOOL", native::tuya::dp_type::BOOL),
        ("DP_VALUE", native::tuya::dp_type::VALUE),
        ("DP_STRING", native::tuya::dp_type::STRING),
        ("DP_ENUM", native::tuya::dp_type::ENUM),
        ("DP_BITMAP", native::tuya::dp_type::BITMAP),
    ] {
        m.set_var(name, i64::from(v));
    }
    FuncRegistration::new("dp_value").set_into_module(&mut m, |dp: Dynamic| {
        to_dyn(&native::tuya::data_value(&to_json(&dp)))
    });
    FuncRegistration::new("send_dp").set_into_module(
        &mut m,
        |dp: i64, datatype: i64, value: Dynamic| -> RhaiResult<Action> {
            let (dp, datatype) = (
                u8::try_from(dp).map_err(|_| "dp out of range")?,
                u8::try_from(datatype).map_err(|_| "datatype out of range")?,
            );
            native::tuya::send_datapoint(dp, datatype, &to_json(&value))
                .map_err(|e| e.to_string().into())
        },
    );
    m
}

fn shelly_module() -> Module {
    let mut m = Module::new();
    m.set_var("PROFILE", i64::from(native::shelly::PROFILE));
    m.set_var("ENDPOINT", i64::from(native::shelly::ENDPOINT));
    m.set_var(
        "MANUFACTURER_CODE",
        i64::from(native::shelly::MANUFACTURER_CODE),
    );
    FuncRegistration::new("custom_clusters")
        .set_into_module(&mut m, native::shelly::custom_clusters);
    FuncRegistration::new("wifi_setup").set_into_module(&mut m, native::shelly::wifi_setup);
    FuncRegistration::new("fz_switch_inputs_events")
        .set_into_module(&mut m, || native::shelly::fz_switch_inputs_events(false));
    FuncRegistration::new("fz_switch_inputs_scene_events").set_into_module(&mut m, || {
        native::shelly::fz_switch_inputs_scene_events(false)
    });
    FuncRegistration::new("fz_one_switch_input_events")
        .set_into_module(&mut m, || native::shelly::fz_switch_inputs_events(true));
    FuncRegistration::new("fz_one_switch_input_scene_events").set_into_module(&mut m, || {
        native::shelly::fz_switch_inputs_scene_events(true)
    });
    FuncRegistration::new("fz_switch_input_type")
        .set_into_module(&mut m, native::shelly::fz_switch_input_type);
    FuncRegistration::new("fz_momentary_toggle_binding")
        .set_into_module(&mut m, native::shelly::fz_momentary_toggle_binding);
    FuncRegistration::new("tz_switch_input_type")
        .set_into_module(&mut m, native::shelly::tz_switch_input_type);
    FuncRegistration::new("tz_momentary_toggle_binding")
        .set_into_module(&mut m, native::shelly::tz_momentary_toggle_binding);
    FuncRegistration::new("rpc_setup").set_into_module(
        &mut m,
        |features: Array| -> RhaiResult<Extend> {
            native::shelly::rpc_setup(&strings(&Dynamic::from(features)))
                .map_err(|e| e.to_string().into())
        },
    );
    // shellySwitchInputExposes(device, endpoints): `switch_type` of each input endpoint present
    FuncRegistration::new("switch_input_exposes").set_into_module(
        &mut m,
        |e: Dynamic| -> RhaiResult<Array> {
            Ok(endpoint_map(Some(&e))?
                .into_iter()
                .map(|(name, id)| {
                    Dynamic::from(DeviceExpose {
                        exposes: vec![
                            Expose::enumeration(
                                "switch_type",
                                access::ALL,
                                vec!["toggle".into(), "momentary".into()],
                            )
                            .with_description("Switch input type")
                            .with_category("config")
                            .with_endpoint(&name),
                        ],
                        endpoints: vec![id],
                        dummy: true,
                    })
                })
                .collect())
        },
    );
    // shellyDeviceEndpoints: names only the endpoints the device has
    FuncRegistration::new("device_endpoints").set_into_module(
        &mut m,
        |e: Dynamic| -> RhaiResult<Extend> {
            Ok(Extend {
                endpoints: Some(super::EndpointNames {
                    map: endpoint_map(Some(&e))?,
                    existing_only: true,
                    multi_endpoint: true,
                    skip: vec![],
                }),
                ..Default::default()
            })
        },
    );
    fn rpc(method: &str, params: &Json) -> Array {
        native::shelly::rpc_send(method, params)
            .into_iter()
            .map(Dynamic::from)
            .collect()
    }
    FuncRegistration::new("rpc").set_into_module(&mut m, |method: &str| rpc(method, &Json::Null));
    FuncRegistration::new("rpc").set_into_module(&mut m, |method: &str, params: Dynamic| {
        rpc(method, &to_json(&params))
    });
    m
}

fn sonoff_module() -> Module {
    let mut m = Module::new();
    m.set_var(
        "MANUFACTURER_CODE",
        i64::from(native::sonoff::MANUFACTURER_CODE),
    );
    m.set_var("CLUSTER", native::sonoff::CLUSTER);
    FuncRegistration::new("ewelink_cluster")
        .set_into_module(&mut m, native::sonoff::ewelink_cluster);
    FuncRegistration::new("external_switch_trigger_mode")
        .set_into_module(&mut m, native::sonoff::external_switch_trigger_mode);
    FuncRegistration::new("inching_control_set")
        .set_into_module(&mut m, || native::sonoff::inching_control_set(3599.5));
    FuncRegistration::new("inching_control_set")
        .set_into_module(&mut m, native::sonoff::inching_control_set);
    FuncRegistration::new("external_switch_actions").set_into_module(
        &mut m,
        |args: Map| -> RhaiResult<Extend> {
            let version = args
                .get("min_version")
                .map(ToString::to_string)
                .ok_or("external_switch_actions: missing min_version")?;
            let model = args.get("model_id").map(ToString::to_string);
            Ok(native::sonoff::external_switch_actions(
                &version,
                model.as_deref(),
            ))
        },
    );
    m
}

fn flag(m: &Map, k: &str, default: bool) -> bool {
    m.get(k).and_then(|v| v.as_bool().ok()).unwrap_or(default)
}

fn opt_f64(m: &Map, k: &str) -> Option<f64> {
    m.get(k).and_then(|v| {
        v.as_float()
            .ok()
            .or_else(|| v.as_int().ok().map(|i| i as f64))
    })
}

fn access_value(d: Option<&Dynamic>, default: i64) -> RhaiResult<i64> {
    let Some(d) = d else { return Ok(default) };
    if let Ok(i) = d.as_int() {
        return Ok(i);
    }
    Ok(match d.to_string().as_str() {
        "STATE" => access::STATE,
        "SET" => access::SET,
        "GET" => access::GET,
        "STATE_SET" => access::STATE_SET,
        "STATE_GET" => access::STATE_GET,
        "ALL" => access::ALL,
        other => return err(format!("unknown access '{other}'")),
    })
}

fn attribute_args(m: &Map, default_access: i64) -> RhaiResult<native::AttributeArgs> {
    let s = |k: &str| {
        m.get(k)
            .map(ToString::to_string)
            .ok_or_else(|| format!("missing '{k}'"))
    };
    let reporting = match m.get("reporting") {
        Some(r) if r.is_map() => Some(reporting_config(
            Some(r),
            ReportingConfig {
                min: 0,
                max: 65000,
                change: 0,
            },
        )?),
        _ => None,
    };
    Ok(native::AttributeArgs {
        name: s("name")?,
        cluster: s("cluster")?,
        attribute: m
            .get("attribute")
            .map(attr_name)
            .ok_or("missing 'attribute'")?,
        description: s("description")?,
        access: access_value(m.get("access"), default_access)?,
        reporting,
        entity_category: m.get("entity_category").map(ToString::to_string),
        label: m.get("label").map(ToString::to_string),
        manufacturer_code: opt_u16(m, "manufacturer_code"),
    })
}

fn pair(m: &Map, k: &str) -> RhaiResult<(Json, Json)> {
    let a = m
        .get(k)
        .and_then(|v| v.clone().into_array().ok())
        .filter(|a| a.len() == 2)
        .ok_or_else(|| format!("'{k}' must be [state value, attribute value]"))?;
    Ok((to_json(&a[0]), to_json(&a[1])))
}

/// `lookup: #{ name: value }` (sorted by name) or `[[name, value], ...]` (in order).
fn lookup_table(d: Option<&Dynamic>) -> RhaiResult<Vec<(String, Json)>> {
    let Some(d) = d else {
        return err("missing 'lookup'");
    };
    if let Some(map) = d.clone().try_cast::<Map>() {
        return Ok(map
            .iter()
            .map(|(k, v)| (k.to_string(), to_json(v)))
            .collect());
    }
    let items = d
        .clone()
        .into_array()
        .map_err(|_| "'lookup' must be a map or an array of [name, value]")?;
    items
        .into_iter()
        .map(|i| {
            let a = i
                .into_array()
                .ok()
                .filter(|a| a.len() == 2)
                .ok_or("'lookup' entries must be [name, value]")?;
            Ok((a[0].to_string(), to_json(&a[1])))
        })
        .collect()
}

/// `m.light()` / `tuyaLight()` arguments.
fn light_args(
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
    })
}

fn register_extends(engine: &mut Engine) {
    engine.register_fn("on_off", || native::on_off(true, true, None, None));
    engine.register_fn("on_off", |m: Map| {
        let description = m.get("description").map(ToString::to_string);
        native::on_off(
            flag(&m, "power_on_behavior", true),
            flag(&m, "configure_reporting", true),
            description.as_deref(),
            endpoint_names(&m),
        )
    });
    // m.deviceEndpoints({endpoints, multiEndpointSkip})
    engine.register_fn("device_endpoints", |m: Map| -> RhaiResult<Extend> {
        Ok(Extend {
            endpoints: Some(super::EndpointNames {
                map: endpoint_map(m.get("endpoints"))?,
                existing_only: false,
                multi_endpoint: true,
                skip: m
                    .get("multi_endpoint_skip")
                    .map(strings)
                    .unwrap_or_default(),
            }),
            ..Default::default()
        })
    });
    // a local modern extend: #{ exposes, device_exposes, options, from_zigbee, to_zigbee, configure }
    engine.register_fn("extend", |m: Map| ScriptExtend(m));
    engine.register_fn("binary", |m: Map| -> RhaiResult<Extend> {
        Ok(native::binary(
            attribute_args(&m, access::ALL)?,
            pair(&m, "value_on")?,
            pair(&m, "value_off")?,
        ))
    });
    engine.register_fn("numeric", |m: Map| -> RhaiResult<Extend> {
        let num = |k: &str| m.get(k).map(to_json);
        let n = native::NumericArgs {
            unit: m.get("unit").map(ToString::to_string),
            value_min: num("value_min"),
            value_max: num("value_max"),
            value_step: num("value_step"),
            scale: opt_f64(&m, "scale"),
            precision: m
                .get("precision")
                .and_then(|v| v.as_int().ok())
                .map(|p| p.clamp(0, 10) as u32),
        };
        Ok(native::numeric(attribute_args(&m, access::ALL)?, n))
    });
    engine.register_fn("enum_lookup", |m: Map| -> RhaiResult<Extend> {
        Ok(native::enum_lookup(
            attribute_args(&m, access::ALL)?,
            lookup_table(m.get("lookup"))?,
        ))
    });
    for (name, f) in [
        (
            "temperature",
            native::temperature as fn(Option<ReportingConfig>) -> Extend,
        ),
        ("humidity", native::humidity),
    ] {
        engine.register_fn(name, move || f(Some(native::MEASUREMENT_REPORTING)));
        engine.register_fn(name, move |m: Map| -> RhaiResult<Extend> {
            let reporting = match m.get("reporting") {
                Some(r) if r.is_map() => {
                    Some(reporting_config(Some(r), native::MEASUREMENT_REPORTING)?)
                }
                Some(r) if r.as_bool() == Ok(false) => None,
                _ => Some(native::MEASUREMENT_REPORTING),
            };
            Ok(f(reporting))
        });
    }
    engine.register_fn("identify", || native::identify(false));
    engine.register_fn("identify", |m: Map| {
        native::identify(flag(&m, "is_sleepy", false))
    });
    engine.register_fn("bind_cluster", |c: &str| native::bind_cluster(c));
    engine.register_fn("electricity_meter", || {
        native::electricity_meter(native::MeterArgs {
            configure_reporting: true,
            ..Default::default()
        })
    });
    engine.register_fn("electricity_meter", |m: Map| {
        // `ac_frequency: #{change: 125}` enables the property with a forced reportable change
        let enabled = |k: &str| {
            m.get(k)
                .is_some_and(|v| v.as_bool() == Ok(true) || v.is_map())
        };
        let changes = [
            "power",
            "voltage",
            "current",
            "energy",
            "ac_frequency",
            "produced_energy",
        ]
        .iter()
        .filter_map(|k| {
            let forced = m.get(*k)?.clone().try_cast::<Map>()?;
            Some(((*k).to_string(), opt_f64(&forced, "change")?))
        })
        .collect();
        native::electricity_meter(native::MeterArgs {
            produced_energy: enabled("produced_energy"),
            ac_frequency: enabled("ac_frequency"),
            configure_reporting: flag(&m, "configure_reporting", true),
            endpoint_names: endpoint_names(&m),
            changes,
        })
    });
    for (name, f, defaults) in [
        (
            "commands_on_off",
            native::commands_on_off as fn(Vec<String>, bool, Option<Vec<String>>) -> Extend,
            &["on", "off", "toggle"][..],
        ),
        (
            "commands_window_covering",
            native::commands_window_covering,
            &["open", "close", "stop"][..],
        ),
        (
            "commands_level_ctrl",
            native::commands_level_ctrl,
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
    engine.register_fn("force_power_source", |p: &str| {
        native::force_power_source(p)
    });
    engine.register_fn("quirk_checkin_interval", |t: i64| {
        native::quirk_checkin_interval(t.max(0) as u64)
    });
    engine.register_fn("quirk_checkin_interval", |t: &str| -> RhaiResult<Extend> {
        let secs = native::reporting_time(t).ok_or_else(|| format!("unknown interval '{t}'"))?;
        Ok(native::quirk_checkin_interval(secs.into()))
    });
    engine.register_fn("light", || light::light(&light::LightArgs::default()));
    engine.register_fn("light", |m: Map| -> RhaiResult<Extend> {
        Ok(light::light(&light_args(&m, true, false)?))
    });
    // deviceAddCustomCluster(name, id, #{ attr: #{ id, type, manufacturer_code } })
    engine.register_fn(
        "custom_cluster",
        |name: &str, id: i64, attrs: Map| -> RhaiResult<Extend> {
            let mut attributes = vec![];
            for (attr, def) in attrs {
                let def = def
                    .try_cast::<Map>()
                    .ok_or("custom_cluster: attributes must be #{ id, type }")?;
                let data_type = def.get("type").map(ToString::to_string).unwrap_or_default();
                attributes.push(super::CustomAttribute {
                    id: opt_u16(&def, "id").ok_or("custom_cluster: attribute id missing")?,
                    name: attr.to_string(),
                    data_type: zcl::data_type_from_name(&data_type)
                        .ok_or_else(|| format!("unknown data type '{data_type}'"))?,
                    manufacturer_code: opt_u16(&def, "manufacturer_code"),
                });
            }
            let id = u16::try_from(id).map_err(|_| "cluster id out of range")?;
            Ok(Extend {
                custom_clusters: vec![super::CustomCluster {
                    id,
                    name: name.into(),
                    attributes,
                }],
                ..Default::default()
            })
        },
    );
    engine.register_fn(
        "battery_voltage_to_percentage",
        |v: i64, min: i64, max: i64| {
            native::battery_voltage_to_percentage(v as f64, min as f64, max as f64)
        },
    );
    engine.register_fn(
        "battery_voltage_to_percentage",
        |v: f64, min: i64, max: i64| {
            native::battery_voltage_to_percentage(v, min as f64, max as f64)
        },
    );
}

fn reporting_config(d: Option<&Dynamic>, default: ReportingConfig) -> RhaiResult<ReportingConfig> {
    let Some(map) = d.and_then(|d| d.clone().try_cast::<Map>()) else {
        return Ok(default);
    };
    let get = |k: &str, def: i64| {
        map.get(k)
            .and_then(|v| {
                v.as_int()
                    .ok()
                    .or_else(|| native::reporting_time(&v.to_string()).map(i64::from))
            })
            .unwrap_or(def)
    };
    Ok(ReportingConfig {
        min: u16::try_from(get("min", default.min.into())).map_err(|_| "min out of range")?,
        max: u16::try_from(get("max", default.max.into())).map_err(|_| "max out of range")?,
        change: get("change", default.change),
    })
}

/// A reporting config that may be `false` (no reporting).
fn optional_reporting(
    d: Option<&Dynamic>,
    default: Option<ReportingConfig>,
) -> RhaiResult<Option<ReportingConfig>> {
    match d {
        Some(v) if v.as_bool() == Ok(false) => Ok(None),
        Some(v) if v.is_map() => Ok(Some(reporting_config(
            Some(v),
            default.unwrap_or(native::MEASUREMENT_REPORTING),
        )?)),
        _ => Ok(default),
    }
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
        percentage_reporting_config: optional_reporting(
            m.get("percentage_reporting_config"),
            d.percentage_reporting_config,
        )?,
        voltage_reporting_config: optional_reporting(
            m.get("voltage_reporting_config"),
            d.voltage_reporting_config,
        )?,
    })
}

// --- loading ------------------------------------------------------------------------------

pub fn load_file(engine: &Engine, collector: &Collector, path: &Path) -> Result<Vec<Definition>> {
    let text =
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    load_source(engine, collector, &path.display().to_string(), &text)
}

/// Evaluates a definition script given as text; `label` names it in errors.
pub fn load_source(
    engine: &Engine,
    collector: &Collector,
    label: &str,
    text: &str,
) -> Result<Vec<Definition>> {
    collector.lock().expect("poisoned").clear();
    let ast = engine.compile(text).map_err(|e| anyhow!("{label}: {e}"))?;
    engine.run_ast(&ast).map_err(|e| anyhow!("{label}: {e}"))?;
    let raw = std::mem::take(&mut *collector.lock().expect("poisoned"));
    // script converters only need the functions (closures are anonymous functions); the top
    // level code, e.g. the large `device(#{..})` literal, is not kept
    let ast = Arc::new(ast.clone_functions_only());
    raw.into_iter()
        .map(|m| parse_definition(m, &ast).with_context(|| label.to_string()))
        .collect()
}

fn get_str(m: &Map, key: &str) -> Result<String> {
    m.get(key)
        .map(ToString::to_string)
        .ok_or_else(|| anyhow!("missing '{key}'"))
}

fn get_array(m: &Map, key: &str) -> Array {
    m.get(key)
        .and_then(|v| v.clone().into_array().ok())
        .unwrap_or_default()
}

fn cast_all<T: Clone + 'static>(items: Array, what: &str) -> Result<Vec<T>> {
    items
        .into_iter()
        .map(|d| {
            let t = d.type_name();
            d.try_cast::<T>()
                .ok_or_else(|| anyhow!("expected {what}, got {t}"))
        })
        .collect()
}

fn script_fn(d: Option<&Dynamic>, ast: &Arc<rhai::AST>) -> Option<ScriptFn> {
    d.and_then(|d| d.clone().try_cast::<FnPtr>())
        .map(|ptr| ScriptFn {
            ptr,
            ast: ast.clone(),
        })
}

fn u16_list(d: Option<&Dynamic>) -> Option<Vec<u16>> {
    d.and_then(|d| d.clone().into_array().ok()).map(|a| {
        a.iter()
            .filter_map(|v| v.as_int().ok())
            .filter_map(|v| u16::try_from(v).ok())
            .collect()
    })
}

/// `[#{ model_id, manufacturer_name, type, endpoints: [#{ id, profile_id, device_id, input_clusters, output_clusters }], priority }]`
fn fingerprints(items: Array) -> Result<Vec<Fingerprint>> {
    items
        .into_iter()
        .map(|f| {
            let f = f
                .try_cast::<Map>()
                .ok_or_else(|| anyhow!("fingerprint entries must be maps"))?;
            let endpoints = f
                .get("endpoints")
                .and_then(|e| e.clone().into_array().ok())
                .map(|eps| {
                    eps.into_iter()
                        .filter_map(|e| e.try_cast::<Map>())
                        .map(|e| FingerprintEndpoint {
                            id: opt_u16(&e, "id").and_then(|v| u8::try_from(v).ok()),
                            profile_id: opt_u16(&e, "profile_id"),
                            device_id: opt_u16(&e, "device_id"),
                            input_clusters: u16_list(e.get("input_clusters")),
                            output_clusters: u16_list(e.get("output_clusters")),
                        })
                        .collect()
                });
            Ok(Fingerprint {
                model_id: f.get("model_id").map(ToString::to_string),
                manufacturer_name: f.get("manufacturer_name").map(ToString::to_string),
                device_type: f.get("type").map(ToString::to_string),
                endpoints,
                priority: f.get("priority").and_then(|p| p.as_int().ok()).unwrap_or(0),
            })
        })
        .collect()
}

/// The parts of a definition or local extend (`extend(#{..})`): exposes, device dependent
/// exposes, options, converters, configure steps and endpoint names.
fn parse_extend(m: &Map, ast: &Arc<rhai::AST>) -> Result<Extend> {
    let mut from_zigbee = vec![];
    for item in get_array(m, "from_zigbee") {
        if let Some(native) = item.clone().try_cast::<FromZigbee>() {
            from_zigbee.push(native);
            continue;
        }
        let Some(map) = item.try_cast::<Map>() else {
            bail!("from_zigbee entries must be fz::* or maps")
        };
        from_zigbee.push(FromZigbee {
            cluster: get_str(&map, "cluster")?,
            types: map
                .get("types")
                .or_else(|| map.get("type"))
                .map(strings)
                .unwrap_or_default(),
            options: cast_all(get_array(&map, "options"), "Expose")?,
            convert: FzImpl::Script(
                script_fn(map.get("convert"), ast)
                    .ok_or_else(|| anyhow!("from_zigbee: 'convert' must be a function"))?,
            ),
        });
    }

    let mut to_zigbee = vec![];
    for item in get_array(m, "to_zigbee") {
        if let Some(native) = item.clone().try_cast::<ToZigbee>() {
            to_zigbee.push(native);
            continue;
        }
        let Some(map) = item.try_cast::<Map>() else {
            bail!("to_zigbee entries must be tz::* or maps")
        };
        to_zigbee.push(ToZigbee {
            keys: map
                .get("key")
                .or_else(|| map.get("keys"))
                .map(strings)
                .unwrap_or_default(),
            options: cast_all(get_array(&map, "options"), "Expose")?,
            set: script_fn(map.get("convert_set"), ast).map(SetImpl::Script),
            get: script_fn(map.get("convert_get"), ast).map(GetImpl::Script),
            endpoints: map.get("endpoints").map(strings),
        });
    }

    let dynamic_exposes = match m.get("device_exposes") {
        Some(d) => {
            vec![device_exposes(d.clone().into_array().map_err(|t| {
                anyhow!("device_exposes must be an array, got {t}")
            })?)?]
        }
        None => vec![],
    };
    // `endpoint: (device) => ({..})` + `meta: {multiEndpoint, multiEndpointSkip}`
    let endpoints = match m.get("endpoints") {
        Some(e) => Some(super::EndpointNames {
            map: endpoint_map(Some(e)).map_err(|e| anyhow!("{e}"))?,
            existing_only: false,
            multi_endpoint: flag(m, "multi_endpoint", false),
            skip: m
                .get("multi_endpoint_skip")
                .map(strings)
                .unwrap_or_default(),
        }),
        None if flag(m, "multi_endpoint", false) => Some(super::EndpointNames {
            multi_endpoint: true,
            skip: m
                .get("multi_endpoint_skip")
                .map(strings)
                .unwrap_or_default(),
            ..Default::default()
        }),
        None => None,
    };
    Ok(Extend {
        exposes: cast_all(get_array(m, "exposes"), "Expose")?,
        options: cast_all(get_array(m, "options"), "Expose")?,
        from_zigbee,
        to_zigbee,
        configure: cast_all(get_array(m, "configure"), "Action")?,
        dynamic_exposes,
        endpoints,
        ..Default::default()
    })
}

/// `device_exposes: [..]` (herdsman `exposes: (device, options) => [..]`): exposes and
/// `e::if_endpoints(..)` entries, evaluated per device.
fn device_exposes(items: Array) -> Result<super::NativeExposes> {
    let items: Vec<DeviceExpose> = items
        .into_iter()
        .map(|i| {
            if let Some(e) = i.clone().try_cast::<Expose>() {
                return Ok(DeviceExpose {
                    exposes: vec![e],
                    endpoints: vec![],
                    dummy: true,
                });
            }
            let t = i.type_name();
            i.try_cast::<DeviceExpose>()
                .ok_or_else(|| anyhow!("device_exposes entries must be exposes, got {t}"))
        })
        .collect::<Result<_>>()?;
    Ok(Arc::new(move |device| {
        items
            .iter()
            .filter(|i| i.applies(device))
            .flat_map(|i| i.exposes.clone())
            .collect()
    }))
}

fn parse_definition(m: Map, ast: &Arc<rhai::AST>) -> Result<Definition> {
    let fingerprint = fingerprints(get_array(&m, "fingerprint"))?;
    let white_label = get_array(&m, "white_label")
        .into_iter()
        .filter_map(|w| w.try_cast::<Map>())
        .map(|w| -> Result<WhiteLabel> {
            Ok(WhiteLabel {
                vendor: w.get("vendor").map(ToString::to_string),
                model: get_str(&w, "model")?,
                description: w.get("description").map(ToString::to_string),
                fingerprint: fingerprints(get_array(&w, "fingerprint"))?,
            })
        })
        .collect::<Result<Vec<_>>>()?;

    let parts = parse_extend(&m, ast)?;

    let poll = match m.get("poll") {
        None => vec![],
        Some(p) => {
            let items = if p.is_array() {
                p.clone().into_array().unwrap_or_default()
            } else {
                vec![p.clone()]
            };
            items
                .into_iter()
                .filter_map(|i| i.try_cast::<Map>())
                .map(|p| -> Result<Poll> {
                    Ok(Poll {
                        interval_secs: p.get("interval").and_then(|v| v.as_int().ok()).unwrap_or(0),
                        option: p.get("option").map(ToString::to_string),
                        actions: cast_all(get_array(&p, "actions"), "Action")?,
                    })
                })
                .collect::<Result<_>>()?
        }
    };

    let index = parts.exposes.len();
    let body = DefinitionBody {
        exposes: parts.exposes,
        options: parts.options,
        from_zigbee: parts.from_zigbee,
        to_zigbee: parts.to_zigbee,
        configure: parts.configure,
        responders: vec![],
        poll,
        custom_clusters: vec![],
        dynamic_exposes: parts
            .dynamic_exposes
            .into_iter()
            .map(|exposes| super::DynamicExposes { index, exposes })
            .collect(),
        endpoints: parts.endpoints.unwrap_or_default(),
        device_type: m.get("device_type").map(ToString::to_string),
        ota: match m.get("ota") {
            Some(o) if o.as_bool() == Ok(true) => Some(super::OtaExtraMetas::default()),
            Some(o) if o.is_map() => {
                let o = o.clone().cast::<Map>();
                let s = |k: &str| o.get(k).map(ToString::to_string);
                Some(super::OtaExtraMetas {
                    manufacturer_name: s("manufacturer_name"),
                    model_id: s("model_id"),
                    ota_header_string: s("ota_header_string"),
                    hardware_version_min: opt_u16(&o, "hardware_version_min"),
                    hardware_version_max: opt_u16(&o, "hardware_version_max"),
                })
            }
            _ => None,
        },
    };
    let extends = get_array(&m, "extend")
        .into_iter()
        .map(|item| {
            if let Some(e) = item.clone().try_cast::<Extend>() {
                return Ok(e);
            }
            match item.try_cast::<ScriptExtend>() {
                Some(ScriptExtend(map)) => parse_extend(&map, ast),
                None => bail!("extend entries must be extends (on_off(), extend(#{{..}}), ...)"),
            }
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(Definition {
        zigbee_model: m.get("zigbee_model").map(strings).unwrap_or_default(),
        fingerprint,
        model: get_str(&m, "model")?,
        vendor: get_str(&m, "vendor")?,
        description: get_str(&m, "description")?,
        white_label,
        source: super::Source::Native,
        body: Arc::new(body.finalize(extends)),
    })
}

// --- calling script converters -------------------------------------------------------------

fn meta_dyn(meta: &Meta) -> Dynamic {
    let endpoints: serde_json::Map<String, Json> = meta
        .endpoints
        .resolve(Some(meta.device))
        .into_iter()
        .map(|(n, id)| (n, Json::from(id)))
        .collect();
    to_dyn(&serde_json::json!({
        "model": meta.model,
        "options": meta.options,
        "state": meta.state,
        "message": meta.message,
        "endpoint_name": meta.endpoint_name,
        "endpoints": endpoints,
        "endpoints_defined": meta.endpoints.is_defined(),
        "multi_endpoint": meta.endpoints.multi_endpoint,
        "multi_endpoint_skip": meta.endpoints.skip,
        "device": {
            "ieee_address": meta.device.ieee_addr,
            "model_id": meta.device.model_id,
            "manufacturer_name": meta.device.manuf_name,
        },
    }))
}

fn call(engine: &Engine, f: &ScriptFn, args: Vec<Dynamic>) -> Result<Dynamic> {
    f.ptr
        .call::<Dynamic>(engine, &f.ast, args)
        .map_err(|e| anyhow!("{e}"))
}

pub fn call_fz(
    engine: &Engine,
    f: &ScriptFn,
    msg: &ZclMessage,
    meta: &Meta,
) -> Result<Option<Payload>> {
    let msg_dyn = to_dyn(&serde_json::json!({
        "cluster": msg.cluster,
        "type": msg.msg_type,
        "endpoint": msg.endpoint,
        "endpoint_name": meta.endpoint_name_of(msg),
        "data": msg.data,
        "linkquality": msg.linkquality,
        "tsn": msg.tsn,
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
    cast_all(
        d.into_array()
            .map_err(|t| anyhow!("expected array of actions, got {t}"))?,
        "Action",
    )
}

pub fn call_set(
    engine: &Engine,
    f: &ScriptFn,
    key: &str,
    value: &Json,
    meta: &Meta,
) -> Result<SetResult> {
    let out = call(
        engine,
        f,
        vec![
            ImmutableString::from(key).into(),
            to_dyn(value),
            meta_dyn(meta),
        ],
    )?;
    if let Some(map) = out.clone().try_cast::<Map>() {
        let state = match map.get("state").map(to_json) {
            Some(Json::Object(s)) => s,
            _ => Payload::new(),
        };
        return Ok(SetResult {
            actions: actions(map.get("actions").cloned().unwrap_or(Dynamic::UNIT))?,
            state,
        });
    }
    Ok(SetResult {
        actions: actions(out)?,
        state: Payload::new(),
    })
}

pub fn call_get(engine: &Engine, f: &ScriptFn, key: &str, meta: &Meta) -> Result<Vec<Action>> {
    actions(call(
        engine,
        f,
        vec![ImmutableString::from(key).into(), meta_dyn(meta)],
    )?)
}
