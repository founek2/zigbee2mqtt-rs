//! `e::*` expose constructors with their builder methods, and `access::*`.

use rhai::{Array, Dynamic, Engine, FuncRegistration, Map, Module};

use crate::devices::exposes::{Expose, access, presets};
use crate::devices::script::convert::{flag, to_json};
use crate::devices::script::{DeviceExpose, RhaiResult};

pub(in crate::devices::script) fn register_expose_builders(engine: &mut Engine) {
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

pub(in crate::devices::script) fn expose_module() -> Module {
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

pub(in crate::devices::script) fn access_module() -> Module {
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
