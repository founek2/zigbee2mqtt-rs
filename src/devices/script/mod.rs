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
//! * `ikea::battery()` / `configure_gen_poll_ctrl(..)`: IKEA extends.
//! * `develco::gen_basic_cluster()` / `read_gen_basic_primary_versions()` / `fault_status()` /
//!   `battery_low_aa()` Develco / frient extends.
//! * `legrand::*` Legrand / BTicino clusters (`devices_cluster()`, ..), converters
//!   (`fz_cluster_fc01()`, `tz_led_mode()`, ..) and `read_initial_battery_state()` (`onEvent`).
//! * `sunricher::external_switch_type()` / `minimum_pwm()` Sunricher genBasic settings.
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

mod call;
mod convert;
mod extend_fns;
mod load;
mod modules;

pub use call::{call_fz, call_get, call_respond, call_set};
pub use load::{load_file, load_source};

use parking_lot::Mutex;
use std::sync::Arc;

use crate::devices::DeviceStore;

use rhai::{Dynamic, Engine, EvalAltResult, FuncRegistration, Map, OptimizationLevel};

use crate::devices::exposes::Expose;
use crate::devices::extends::{self, BatteryArgs};
use crate::devices::{Action, Extend, FromZigbee, ToZigbee};
use convert::{flag, strings, to_json};
use extend_fns::{battery_args, register_extends};
use modules::{
    access_module, develco_module, expose_module, fz_module, ikea_module, legrand_module,
    lumi_module, register_expose_builders, shelly_module, sonoff_module, sunricher_module,
    tuya_module, tz_module, zcl_module,
};

pub(crate) type RhaiResult<T> = Result<T, Box<EvalAltResult>>;

/// `device(#{...})` calls collected while a file is evaluated.
pub type Collector = Arc<Mutex<Vec<Map>>>;

/// `extend(#{..})`: a local modern extend, parsed with the definition (its closures need the
/// script's functions).
#[derive(Clone)]
pub struct ScriptExtend(Map);

/// `e::if_endpoints(exposes, [ids])`: exposes of a device having all these endpoints (herdsman
/// `device.getEndpoint(id) !== undefined`); `dummy` decides for herdsman's dummy device.
#[derive(Clone, Default)]
pub struct DeviceExpose {
    exposes: Vec<Expose>,
    endpoints: Vec<u8>,
    /// Shown for devices whose manufacturer name is (`.1 == false`) / isn't (`true`) listed.
    manufacturers: Option<(Vec<String>, bool)>,
    dummy: bool,
}

impl DeviceExpose {
    fn applies(&self, device: Option<&crate::database::DeviceRecord>) -> bool {
        match device {
            None => self.dummy,
            Some(d) => {
                let listed = |(names, negate): &(Vec<String>, bool)| {
                    names
                        .iter()
                        .any(|n| d.manuf_name.as_deref() == Some(n.as_str()))
                        != *negate
                };
                self.endpoints.iter().all(|e| d.ep_list.contains(e))
                    && self.manufacturers.as_ref().is_none_or(listed)
            }
        }
    }
}

pub fn engine(store: Arc<DeviceStore>) -> (Engine, Collector) {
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
    engine.register_static_module("sunricher", sunricher_module().into());
    engine.register_static_module("develco", develco_module().into());
    engine.register_static_module("ikea", ikea_module().into());
    engine.register_static_module("legrand", legrand_module().into());
    register_extends(&mut engine);

    // impure: the optimizer must not evaluate (and drop) `device(...)` with constant arguments
    let c = collector.clone();
    FuncRegistration::new("device")
        .with_purity(false)
        .register_into_engine(&mut engine, move |def: Map| {
            c.lock().push(def);
        });
    engine.register_fn("battery", || extends::battery(BatteryArgs::default()));
    engine.register_fn("battery", |args: Map| -> RhaiResult<Extend> {
        Ok(extends::battery(battery_args(&args)?))
    });
    // utils.hasAlreadyProcessedMessage(msg, model)
    engine.register_fn("already_processed", move |msg: Map, meta: Map| -> bool {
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
        let publish_duplicates = flag(&meta, "publish_duplicate_transaction", false);
        tsn.is_some_and(|tsn| store.already_processed(publish_duplicates, &ieee, endpoint, tsn))
    });
    // utils.toNumber(value, property): parseFloat, herdsman's error when it isn't a number
    engine.register_fn(
        "to_number",
        |value: Dynamic, property: &str| -> RhaiResult<f64> {
            crate::devices::utils::to_number(&to_json(&value), Some(property))
                .map_err(|e| e.to_string().into())
        },
    );
    // utils.addActionGroup(payload, msg, model)
    engine.register_fn("add_action_group", |payload: &mut Map, msg: Map| {
        if let Some(g) = msg
            .get("group_id")
            .and_then(|g| g.as_int().ok())
            .filter(|g| *g != 0)
        {
            payload.insert("action_group".into(), Dynamic::from(g));
        }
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
        crate::devices::precision_round(v, n.clamp(0, 10) as u32)
    });
    engine.register_fn("precision_round", |v: i64, n: i64| {
        crate::devices::precision_round(v as f64, n.clamp(0, 10) as u32)
    });
    (engine, collector)
}
