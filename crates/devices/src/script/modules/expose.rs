//! `e::*` expose constructors with their builder methods, and `access::*`.

use rhai::{Array, Dynamic, Engine, FuncRegistration, Map, Module};

use crate::exposes::{Expose, access, presets};
use crate::script::convert::{flag, strings, to_json};
use crate::script::{DeviceExpose, DeviceField, Listed, RhaiResult};

pub(in crate::script) fn register_expose_builders(engine: &mut Engine) {
    register_climate_enums(engine);
    engine
        .register_fn("with_feature", |e: &mut Expose, f: Expose| {
            e.clone().with_feature(f)
        })
        .register_fn(
            "remove_feature",
            |e: &mut Expose, name: &str| -> RhaiResult<Expose> {
                e.clone().remove_feature(name).map_err(Into::into)
            },
        )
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
        // `.withHomeAssistant({icon, deviceClass, ..})`
        .register_fn("with_homeassistant", |e: &mut Expose, v: Map| {
            e.clone().with_homeassistant(to_json(&Dynamic::from_map(v)))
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
        .register_fn("with_length_min", |e: &mut Expose, n: i64| {
            e.clone().with_length_min(n)
        })
        .register_fn("with_length_max", |e: &mut Expose, n: i64| {
            e.clone().with_length_max(n)
        })
        .register_fn("with_value_step", |e: &mut Expose, v: i64| {
            e.clone().with_value_step(v.into())
        })
        .register_fn("with_value_step", |e: &mut Expose, v: f64| {
            e.clone().with_value_step(v.into())
        })
        .register_fn("set_access", |e: &mut Expose, feature: &str, a: i64| {
            e.clone().set_access(feature, a)
        })
        .register_fn(
            "set_description",
            |e: &mut Expose, feature: &str, text: &str| e.clone().set_description(feature, text),
        )
        .register_fn(
            "with_preset",
            |e: &mut Expose, name: &str, value: Dynamic, description: &str| {
                e.clone().with_preset(name, to_json(&value), description)
            },
        )
        // Climate (e::climate())
        .register_fn(
            "with_setpoint",
            |e: &mut Expose, p: &str, min: Dynamic, max: Dynamic, step: Dynamic| {
                e.clone()
                    .with_setpoint(p, num(&min), num(&max), num(&step), access::ALL)
            },
        )
        .register_fn(
            "with_setpoint",
            |e: &mut Expose, p: &str, min: Dynamic, max: Dynamic, step: Dynamic, a: i64| {
                e.clone()
                    .with_setpoint(p, num(&min), num(&max), num(&step), a)
            },
        )
        .register_fn("with_local_temperature", |e: &mut Expose| {
            e.clone()
                .with_local_temperature(access::STATE_GET, LOCAL_TEMPERATURE)
        })
        .register_fn("with_local_temperature", |e: &mut Expose, a: i64| {
            e.clone().with_local_temperature(a, LOCAL_TEMPERATURE)
        })
        .register_fn(
            "with_local_temperature",
            |e: &mut Expose, a: i64, d: &str| e.clone().with_local_temperature(a, d),
        )
        .register_fn("with_local_temperature_calibration", |e: &mut Expose| {
            e.clone()
                .with_local_temperature_calibration(-2.5, 2.5, 0.1, access::ALL)
        })
        .register_fn(
            "with_local_temperature_calibration",
            |e: &mut Expose, min: Dynamic, max: Dynamic, step: Dynamic| {
                e.clone().with_local_temperature_calibration(
                    num(&min),
                    num(&max),
                    num(&step),
                    access::ALL,
                )
            },
        )
        .register_fn(
            "with_local_temperature_calibration",
            |e: &mut Expose, min: Dynamic, max: Dynamic, step: Dynamic, a: i64| {
                e.clone()
                    .with_local_temperature_calibration(num(&min), num(&max), num(&step), a)
            },
        )
        .register_fn("with_pi_heating_demand", |e: &mut Expose| {
            e.clone().with_pi_demand("heating", access::STATE)
        })
        .register_fn("with_pi_heating_demand", |e: &mut Expose, a: i64| {
            e.clone().with_pi_demand("heating", a)
        })
        .register_fn("with_pi_cooling_demand", |e: &mut Expose| {
            e.clone().with_pi_demand("cooling", access::STATE)
        })
        .register_fn("with_pi_cooling_demand", |e: &mut Expose, a: i64| {
            e.clone().with_pi_demand("cooling", a)
        })
        .register_fn("with_setpoint_change_source", |e: &mut Expose| {
            e.clone().with_setpoint_change_source(access::STATE)
        })
        .register_fn("with_weekly_schedule", |e: &mut Expose, modes: Array| {
            e.clone()
                .with_weekly_schedule(&strings(&Dynamic::from_array(modes)), access::ALL)
        })
        // Cover (e::cover())
        .register_fn("with_position", |e: &mut Expose| {
            e.clone().with_cover_feature("position")
        })
        .register_fn("with_tilt", |e: &mut Expose| {
            e.clone().with_cover_feature("tilt")
        })
        // Fan (e::fan()): withState(name = "state", access = ALL), withModes(modes, access = ALL),
        // withSpeed(min = 1, max = 254, access = ALL)
        .register_fn("with_state", |e: &mut Expose| {
            e.clone().with_fan_state("state", access::ALL)
        })
        .register_fn("with_state", |e: &mut Expose, property: &str| {
            e.clone().with_fan_state(property, access::ALL)
        })
        .register_fn("with_state", |e: &mut Expose, property: &str, a: i64| {
            e.clone().with_fan_state(property, a)
        })
        .register_fn(
            "with_modes",
            |e: &mut Expose, modes: Array| -> RhaiResult<Expose> {
                let modes = modes.iter().map(to_json).collect();
                Ok(e.clone().with_fan_modes(modes, access::ALL)?)
            },
        )
        .register_fn(
            "with_modes",
            |e: &mut Expose, modes: Array, a: i64| -> RhaiResult<Expose> {
                let modes = modes.iter().map(to_json).collect();
                Ok(e.clone().with_fan_modes(modes, a)?)
            },
        )
        .register_fn("with_speed", |e: &mut Expose| -> RhaiResult<Expose> {
            Ok(e.clone()
                .with_fan_speed(1.into(), 254.into(), access::ALL)?)
        })
        .register_fn(
            "with_speed",
            |e: &mut Expose, min: Dynamic, max: Dynamic| -> RhaiResult<Expose> {
                Ok(e.clone()
                    .with_fan_speed(to_json(&min), to_json(&max), access::ALL)?)
            },
        )
        .register_fn(
            "with_speed",
            |e: &mut Expose, min: Dynamic, max: Dynamic, a: i64| -> RhaiResult<Expose> {
                Ok(e.clone().with_fan_speed(to_json(&min), to_json(&max), a)?)
            },
        )
        // Light (e::light())
        .register_fn("with_brightness", |e: &mut Expose| {
            e.clone().with_brightness()
        })
        .register_fn("with_min_brightness", |e: &mut Expose| {
            e.clone().with_brightness_limit("min")
        })
        .register_fn("with_max_brightness", |e: &mut Expose| {
            e.clone().with_brightness_limit("max")
        })
        .register_fn("with_color_temp", |e: &mut Expose, range: Array| {
            e.clone().with_color_temp(mireds(&range))
        })
        .register_fn("with_color_temp_startup", |e: &mut Expose, range: Array| {
            e.clone().with_color_temp_startup(mireds(&range))
        })
        // Light.withLevelConfig(features): all features without them
        .register_fn("with_level_config", |e: &mut Expose| {
            let all = crate::exposes::level_config::ALL_LEVEL_CONFIG.map(String::from);
            e.clone().with_level_config(&all)
        })
        .register_fn("with_level_config", |e: &mut Expose, features: Array| {
            let features: Vec<String> = features.iter().map(ToString::to_string).collect();
            e.clone().with_level_config(&features)
        })
        // Switch.withState(property, toggle, description, access = ALL)
        .register_fn(
            "with_state",
            |e: &mut Expose, property: &str, toggle: bool, description: &str| {
                e.clone()
                    .with_state(property, toggle, description, access::ALL)
            },
        )
        .register_fn(
            "with_state",
            |e: &mut Expose, property: &str, toggle: bool, description: &str, a: i64| {
                e.clone().with_state(property, toggle, description, a)
            },
        )
        .register_fn("with_color", |e: &mut Expose, modes: Array| {
            let modes: Vec<String> = modes.iter().map(ToString::to_string).collect();
            let modes: Vec<&str> = modes.iter().map(String::as_str).collect();
            e.clone().with_color(&modes)
        })
        .register_get("name", |e: &mut Expose| e.name.clone().unwrap_or_default());
}

use crate::exposes::climate::{CLIMATE_ENUMS, LOCAL_TEMPERATURE};

fn num(v: &Dynamic) -> f64 {
    to_json(v).as_f64().unwrap_or(f64::NAN)
}

/// `withSystemMode(modes, access, description)` and its siblings; `withPreset(modes,
/// description)` takes no access.
fn register_climate_enums(engine: &mut Engine) {
    for &(name, default_access, default_description) in CLIMATE_ENUMS {
        // `system_mode` -> `with_system_mode`
        let f = format!("with_{name}");
        let strs =
            |modes: &Array| -> Vec<String> { modes.iter().map(ToString::to_string).collect() };
        engine.register_fn(&f, move |e: &mut Expose, modes: Array| {
            e.clone()
                .with_climate_enum(name, &strs(&modes), default_access, default_description)
        });
        if name == "preset" {
            engine.register_fn(&f, move |e: &mut Expose, modes: Array, d: &str| {
                e.clone()
                    .with_climate_enum(name, &strs(&modes), default_access, d)
            });
            continue;
        }
        engine.register_fn(&f, move |e: &mut Expose, modes: Array, a: i64| {
            e.clone()
                .with_climate_enum(name, &strs(&modes), a, default_description)
        });
        engine.register_fn(&f, move |e: &mut Expose, modes: Array, a: i64, d: &str| {
            e.clone().with_climate_enum(name, &strs(&modes), a, d)
        });
    }
}

/// `[min, max]` of a color temperature range.
fn mireds(range: &Array) -> [i64; 2] {
    let n = |i: usize, def: i64| range.get(i).and_then(|v| v.as_int().ok()).unwrap_or(def);
    [n(0, 150), n(1, 500)]
}

pub(in crate::script) fn expose_module() -> Module {
    let mut m = Module::new();
    macro_rules! preset {
        ($($name:literal => $f:expr),* $(,)?) => {
            $( FuncRegistration::new($name).set_into_module(&mut m, $f); )*
        };
    }
    // exposes.switch()
    FuncRegistration::new("bare_switch").set_into_module(&mut m, Expose::bare_switch);
    // e.switch(description)
    FuncRegistration::new("switch_").set_into_module(&mut m, |d: &str| Expose::switch(d));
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
        "power_on_behavior" => || presets::power_on_behavior(&["off", "previous", "on"]),
        "battery" => presets::battery,
        "battery_low" => presets::battery_low,
        "battery_voltage" => presets::battery_voltage,
        "contact" => presets::contact,
        "tamper" => presets::tamper,
        "measurement_poll_interval" => presets::measurement_poll_interval,
        "simulated_brightness" => presets::simulated_brightness,
        "occupancy_timeout" => presets::occupancy_timeout,
        "illuminance_below_threshold_check" => presets::illuminance_below_threshold_check,
        "no_occupancy_since_false" => presets::no_occupancy_since_false,
        "transition" => presets::transition,
        "invert_cover" => presets::invert_cover,
        "cover_position_tilt_disable_report" => presets::cover_position_tilt_disable_report,
        "temperature" => presets::temperature,
        "humidity" => presets::humidity,
        "effect" => presets::effect,
        "ac_frequency" => presets::ac_frequency,
        "produced_energy" => presets::produced_energy,
        "energy_produced" => presets::energy_produced,
        "carbon_monoxide" => presets::carbon_monoxide,
        "water" => presets::water,
        "water_leak" => presets::water_leak,
        "gas" => presets::gas,
        "smoke" => presets::smoke,
        "child_lock" => presets::child_lock,
        "away_mode" => presets::away_mode,
        "window_detection" => presets::window_detection,
        "valve_detection" => presets::valve_detection,
        "auto_lock" => presets::auto_lock,
        "co2" => presets::co2,
        "aqi" => presets::aqi,
        "hcho" => presets::hcho,
        "pm10" => presets::pm10,
        "pm25" => presets::pm25,
        "voc" => presets::voc,
        "power_factor" => presets::power_factor,
        "power_apparent" => presets::power_apparent,
        "power_reactive" => presets::power_reactive,
        "occupancy" => presets::occupancy,
        "illuminance" => presets::illuminance,
        "pressure" => presets::pressure,
        "detection_interval" => presets::detection_interval,
        "trigger_indicator" => presets::trigger_indicator,
        "switch_type" => presets::switch_type,
        "light_color_options" => presets::light_color_options,
        "lock" => presets::lock,
        "pincode" => presets::pincode,
        "lock_action" => presets::lock_action,
        "lock_action_source_name" => presets::lock_action_source_name,
        "lock_action_user" => presets::lock_action_user,
        "auto_relock_time" => presets::auto_relock_time,
        "sound_volume" => presets::sound_volume,
        "door_state" => presets::door_state,
        "expose_pin" => presets::expose_pin,
    }
    FuncRegistration::new("angle").set_into_module(&mut m, |name: &str| presets::angle(name));
    FuncRegistration::new("cube_side")
        .set_into_module(&mut m, |name: &str| presets::cube_side(name));
    FuncRegistration::new("motion_sensitivity_select").set_into_module(&mut m, |values: Array| {
        presets::motion_sensitivity_select(values.iter().map(to_json).collect())
    });
    // utils.exposeEndpoints(expose, endpointNames): a clone per name, or the expose for `()`
    FuncRegistration::new("expose_endpoints").set_into_module(
        &mut m,
        |expose: Expose, names: Dynamic| {
            let names = (!names.is_unit()).then(|| strings(&names));
            crate::extends::expose_endpoints(expose, names.as_deref())
                .into_iter()
                .map(Dynamic::from)
                .collect::<Array>()
        },
    );
    // e.power_on_behavior(values)
    FuncRegistration::new("power_on_behavior").set_into_module(&mut m, |values: Array| {
        let values = strings(&Dynamic::from_array(values));
        presets::power_on_behavior(&values.iter().map(String::as_str).collect::<Vec<_>>())
    });
    FuncRegistration::new("power_outage_count")
        .set_into_module(&mut m, || presets::power_outage_count(true));
    FuncRegistration::new("power_outage_count")
        .set_into_module(&mut m, presets::power_outage_count);
    FuncRegistration::new("trigger_count").set_into_module(&mut m, || presets::trigger_count(true));
    FuncRegistration::new("trigger_count").set_into_module(&mut m, presets::trigger_count);
    FuncRegistration::new("overload_protection")
        .set_into_module(&mut m, presets::overload_protection);
    FuncRegistration::new("auto_off").set_into_module(&mut m, presets::auto_off);
    FuncRegistration::new("warning").set_into_module(&mut m, crate::extends::warning_expose);
    FuncRegistration::new("light").set_into_module(&mut m, Expose::light);
    FuncRegistration::new("cover").set_into_module(&mut m, Expose::cover);
    FuncRegistration::new("fan").set_into_module(&mut m, Expose::fan);
    FuncRegistration::new("climate").set_into_module(&mut m, Expose::climate);
    FuncRegistration::new("cover_position")
        .set_into_module(&mut m, || Expose::cover().with_cover_feature("position"));
    FuncRegistration::new("cover_position_tilt").set_into_module(&mut m, || {
        Expose::cover()
            .with_cover_feature("position")
            .with_cover_feature("tilt")
    });
    FuncRegistration::new("cover_tilt")
        .set_into_module(&mut m, || Expose::cover().with_cover_feature("tilt"));
    FuncRegistration::new("cover_mode").set_into_module(&mut m, presets::cover_mode);
    FuncRegistration::new("numeric")
        .set_into_module(&mut m, |name: &str, a: i64| Expose::numeric(name, a));
    FuncRegistration::new("list").set_into_module(&mut m, |name: &str, a: i64, item: Expose| {
        Expose::list(name, a, item)
    });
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
                .collect::<Result<_, _>>()?,
        };
        let endpoints = ids
            .iter()
            .map(|i| {
                i.as_int()
                    .ok()
                    .and_then(|i| u8::try_from(i).ok())
                    .ok_or("if_endpoints: endpoint IDs must be numbers")
            })
            .collect::<Result<_, _>>()?;
        Ok(DeviceExpose {
            exposes,
            endpoints,
            dummy,
            ..Default::default()
        })
    }
    fn exposes_of(x: &Dynamic) -> RhaiResult<Vec<Expose>> {
        match x.clone().try_cast::<Expose>() {
            Some(e) => Ok(vec![e]),
            None => x
                .clone()
                .into_array()
                .map_err(|_| "expected an expose or an array of exposes")?
                .into_iter()
                .map(|e| {
                    e.try_cast::<Expose>()
                        .ok_or_else(|| "expected exposes".into())
                })
                .collect(),
        }
    }
    // herdsman `exposes: (device) => ...includes(device.manufacturerName)` conditions, and the
    // same for `device.softwareBuildID`
    fn if_listed(
        field: DeviceField,
        x: &Dynamic,
        values: &Array,
        negate: bool,
        o: &Map,
    ) -> RhaiResult<DeviceExpose> {
        Ok(DeviceExpose {
            exposes: exposes_of(x)?,
            listed: Some(Listed {
                field,
                values: values.iter().map(ToString::to_string).collect(),
                negate,
            }),
            dummy: flag(o, "dummy", true),
            ..Default::default()
        })
    }
    for (name, field, negate) in [
        ("if_manufacturer", DeviceField::Manufacturer, false),
        ("unless_manufacturer", DeviceField::Manufacturer, true),
        ("if_sw_build", DeviceField::SwBuildId, false),
        ("unless_sw_build", DeviceField::SwBuildId, true),
    ] {
        FuncRegistration::new(name).set_into_module(&mut m, move |x: Dynamic, values: Array| {
            if_listed(field, &x, &values, negate, &Map::new())
        });
        FuncRegistration::new(name)
            .set_into_module(&mut m, move |x: Dynamic, values: Array, o: Map| {
                if_listed(field, &x, &values, negate, &o)
            });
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

pub(in crate::script) fn access_module() -> Module {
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
