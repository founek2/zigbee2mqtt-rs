//! Rhai integration: the script API exposed to device definition files and the glue that
//! calls script converters.
//!
//! Script API (see `definitions/<brand>/<device>.rhai`):
//!
//! * `device(#{ ... })` registers a definition.
//! * `e::*` expose presets / constructors (`e::switch_()`, `e::numeric(name, access)`, ...)
//!   with builder methods (`.with_unit()`, `.with_description()`, ...). Rhai keywords get a
//!   trailing underscore (`switch` -> `switch_`, `enum` -> `enum_`).
//! * `access::STATE`, `access::SET`, `access::GET`, `access::STATE_SET`, `access::STATE_GET`, `access::ALL`
//! * `fz::*` / `tz::*` native converters, `battery(#{..})` / `ias_zone_alarm(#{..})` extends.
//! * `zcl::read / write / command / bind / report` build device actions.
//! * `lumi::parse_struct(bytes)` decodes Xiaomi/Lumi TLV structs.
//! * herdsman's `utils.*` as globals (`precision_round`, `to_number`, `get_from_lookup`,
//!   `on_off`, ..) and Node's `Buffer` as `buffer::*` / byte array methods (`read_uint16_be`).
//! * `bosch::ra_weekly_schedule()`, ..: Bosch extends scripts can't express.
//! * `philips::contact_reads()`: the `get` of the Hue contact sensor.
//! * `ikea::battery()` / `configure_gen_poll_ctrl(..)`: IKEA extends.
//! * `develco::gen_basic_cluster()` / `read_gen_basic_primary_versions()` / `fault_status()` /
//!   `battery_low_aa()` Develco / frient extends.
//! * `legrand::*` Legrand / BTicino clusters (`devices_cluster()`, ..), converters
//!   (`fz_cluster_fc01()`, `tz_led_mode()`, ..) and `read_initial_battery_state()` (`onEvent`).
//! * `namron::*` converters of Namron's thermostats (`fz_thermostat()`, ..) and the child lock
//!   other brands use too (`tz_thermostat_child_lock()`).
//! * `somfy::glydea_window_covering()` the Somfy Glydea curtain motor's cover.
//! * `sunricher::external_switch_type()` / `minimum_pwm()` Sunricher genBasic settings.
//! * `tuya::base()` / `tuya::electricity_measurement_poll()` Tuya extends.
//! * `zosung::*` the Zosung IR blasters' clusters and converters.
//! * `zcl::save_attributes(cluster, #{..})` caches attribute values (e.g. fixed divisors).
//! * Modern extends: `on_off`, `binary`, `numeric`, `enum_lookup`, `temperature`, `humidity`,
//!   `identify`, `light`, `bind_cluster`, `force_power_source`, `quirk_checkin_interval`,
//!   `custom_cluster`; `sonoff::*`, `tuya::light`, Tuya datapoints (`tuya::dp_value`, `tuya::send_dp`).
//! * Multi endpoint: `device_endpoints(#{ endpoints, multi_endpoint_skip })`, `endpoint_names` of
//!   extends, `endpoints` of script toZigbee converters, `postfix_with_endpoint_name(..)`,
//!   `zcl::for_endpoints(ids, actions)`.
//! * `import "name";` loads `definitions/<vendor>/base/<name>.rhai` of the script's vendor as
//!   module `name::` (see `imports.rs`).
//! * Device dependent exposes: `device_exposes: [..]` with `e::if_endpoints(exposes, ids)`;
//!   local extends `extend(#{ .. })`; `zcl::expect_read(..)` checks a read result.

mod call;
mod convert;
mod extend_fns;
mod fingerprint;
mod imports;
mod load;
mod modules;
mod native;
mod store_fns;

pub use call::{
    ScriptTo, WithState, call_fz, call_get, call_ha_discovery, call_on_event, call_respond,
    call_set,
};
pub use imports::{ImportCache, Imports};
pub use load::{Loaded, load_file, load_source};

use parking_lot::Mutex;
use std::sync::Arc;

use crate::{DeviceStore, TransactionKey};

use rhai::{Dynamic, Engine, EvalAltResult, FuncRegistration, Map, OptimizationLevel};

use crate::exposes::Expose;
use crate::extends::{self, BatteryArgs};
use crate::{Action, Extend, FromZigbee, ToZigbee};
use convert::{flag, strings};
use extend_fns::{battery_args, register_extends};
use modules::{
    access_module, bosch_module, buffer_module, control4_module, crypto_module, develco_module,
    expose_module, fz_module, ikea_module, legrand_module, lumi_module, namron_module,
    nodon_module, philips_module, register_expose_builders, register_utils, reporting_module,
    schneider_electric_module, shelly_module, somfy_module, sonoff_module, sunricher_module,
    tuya_module, tz_module, zcl_module, zosung_module,
};
use protocol::types::Ieee;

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
    /// Shown for devices whose field is (`negate == false`) / isn't (`true`) one of the values.
    listed: Option<Listed>,
    dummy: bool,
}

/// The device field an [`DeviceExpose`] condition compares.
#[derive(Clone, Copy)]
enum DeviceField {
    /// herdsman `device.manufacturerName`
    Manufacturer,
    /// herdsman `device.softwareBuildID`
    SwBuildId,
}

/// `e::if_manufacturer` / `e::if_sw_build` (and their `unless_*`): the device's `field` is
/// (`negate == false`) / isn't one of `values`.
#[derive(Clone)]
struct Listed {
    field: DeviceField,
    values: Vec<String>,
    negate: bool,
}

impl Listed {
    fn matches(&self, d: &model::database::DeviceRecord) -> bool {
        let value = match self.field {
            DeviceField::Manufacturer => d.manuf_name.as_deref(),
            DeviceField::SwBuildId => d.sw_build_id.as_deref(),
        };
        self.values.iter().any(|v| value == Some(v.as_str())) != self.negate
    }
}

impl DeviceExpose {
    fn applies(&self, device: Option<&model::database::DeviceRecord>) -> bool {
        match device {
            None => self.dummy,
            Some(d) => {
                self.endpoints.iter().all(|e| d.ep_list.contains(e))
                    && self.listed.as_ref().is_none_or(|l| l.matches(d))
            }
        }
    }
}

pub fn engine(store: Arc<DeviceStore>) -> (Engine, Collector) {
    let (engine, collector, _) = engine_with_imports(store);
    (engine, collector)
}

/// [`engine`], and the cache of the base modules its scripts imported.
pub fn engine_with_imports(store: Arc<DeviceStore>) -> (Engine, Collector, ImportCache) {
    let collector = Collector::default();
    let import_cache = ImportCache::default();
    let mut engine = Engine::new();
    engine.set_optimization_level(OptimizationLevel::Full);
    engine.set_max_operations(1_000_000);
    engine.set_max_expr_depths(128, 64);
    engine.set_module_resolver(imports::BaseResolver::new(
        collector.clone(),
        import_cache.clone(),
    ));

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
    engine.register_static_module("reporting", reporting_module().into());
    engine.register_static_module("lumi", lumi_module().into());
    engine.register_static_module("tuya", tuya_module().into());
    engine.register_static_module("buffer", buffer_module().into());
    engine.register_static_module("crypto", crypto_module().into());
    engine.register_static_module("sonoff", sonoff_module().into());
    engine.register_static_module("shelly", shelly_module().into());
    engine.register_static_module("sunricher", sunricher_module().into());
    engine.register_static_module("somfy", somfy_module().into());
    engine.register_static_module("schneider_electric", schneider_electric_module().into());
    engine.register_static_module("develco", develco_module().into());
    engine.register_static_module("control4", control4_module().into());
    engine.register_static_module("bosch", bosch_module().into());
    engine.register_static_module("philips", philips_module().into());
    engine.register_static_module("ikea", ikea_module().into());
    engine.register_static_module("namron", namron_module().into());
    engine.register_static_module("nodon", nodon_module().into());
    engine.register_static_module("legrand", legrand_module().into());
    engine.register_static_module("zosung", zosung_module().into());
    register_extends(&mut engine);

    // `OptimizationLevel::Full` runs a global native function with constant arguments at compile
    // time and keeps only its result. Functions with side effects, or whose result depends on
    // more than their arguments (state, time, counters), are registered volatile so they run
    // when the script does.
    let c = collector.clone();
    FuncRegistration::new("device")
        .with_purity(false)
        .with_volatility(true)
        .register_into_engine(&mut engine, move |def: Map| {
            c.lock().push(def);
        });
    engine.register_fn("battery", || extends::battery(BatteryArgs::default()));
    engine.register_fn("battery", |args: Map| -> RhaiResult<Extend> {
        Ok(extends::battery(battery_args(&args)?))
    });
    // utils.hasAlreadyProcessedMessage(msg, model) / (msg, model, id) / (msg, model, id, key)
    native::register(&mut engine, &store);
    store_fns::register(&mut engine, &store);
    let processed = store.clone();
    FuncRegistration::new("already_processed")
        .with_volatility(true)
        .register_into_engine(&mut engine, move |msg: Map, meta: Map| -> bool {
            let tsn = msg.get("tsn").and_then(|v| v.as_int().ok());
            already_processed(&processed, &meta, endpoint_key(&msg), tsn)
        });
    // (msg, model, id): the id instead of the transaction sequence number
    let processed = store.clone();
    FuncRegistration::new("already_processed")
        .with_volatility(true)
        .register_into_engine(
            &mut engine,
            move |msg: Map, meta: Map, id: Dynamic| -> bool {
                let id = id
                    .as_int()
                    .ok()
                    .or_else(|| msg.get("tsn").and_then(|v| v.as_int().ok()));
                already_processed(&processed, &meta, endpoint_key(&msg), id)
            },
        );
    FuncRegistration::new("already_processed")
        .with_volatility(true)
        .register_into_engine(
            &mut engine,
            move |msg: Map, meta: Map, id: Dynamic, key: &str| -> bool {
                // herdsman `id ?? msg.meta.zclTransactionSequenceNumber`
                let id = id
                    .as_int()
                    .ok()
                    .or_else(|| msg.get("tsn").and_then(|v| v.as_int().ok()));
                already_processed(&store, &meta, TransactionKey::Named(key.into()), id)
            },
        );
    register_utils(&mut engine);
    (engine, collector, import_cache)
}

/// herdsman's default key of `hasAlreadyProcessedMessage`: the message's endpoint.
fn endpoint_key(msg: &Map) -> TransactionKey {
    let endpoint = msg
        .get("endpoint")
        .and_then(|v| v.as_int().ok())
        .unwrap_or(0);
    TransactionKey::Endpoint(endpoint)
}

/// [`DeviceStore::already_processed`] for a script: the device of `meta`, nothing without one
/// or without a transaction id.
fn already_processed(
    store: &DeviceStore,
    meta: &Map,
    key: TransactionKey,
    id: Option<i64>,
) -> bool {
    let ieee = meta
        .get("device")
        .and_then(|d| d.clone().try_cast::<Map>())
        .and_then(|d| d.get("ieee_address")?.to_string().parse::<Ieee>().ok());
    let publish_duplicates = flag(meta, "publish_duplicate_transaction", false);
    match (ieee, id) {
        (Some(ieee), Some(id)) => store.already_processed(publish_duplicates, ieee, key, id),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `device` and `already_processed` run when the script does, never at compile time
    /// (`OptimizationLevel::Full` would evaluate them once, with constant arguments).
    #[test]
    fn volatile_functions_are_not_evaluated_by_the_optimizer() {
        let (engine, collector) = engine(Arc::new(DeviceStore::default()));
        let ast = engine.compile(r#"device(#{ model: "M" })"#).unwrap();
        assert!(collector.lock().is_empty(), "device() ran while compiling");
        engine.run_ast(&ast).unwrap();
        assert_eq!(collector.lock().len(), 1);

        let script = r#"already_processed(#{ tsn: 7, endpoint: 1 }, #{ device: #{ ieee_address: "0x01" } })"#;
        let ast = engine.compile(script).unwrap();
        let seen = || engine.eval_ast::<bool>(&ast).unwrap();
        // the second message with the same transaction number is a duplicate
        assert_eq!((seen(), seen()), (false, true));

        // a key of its own (genericGreenPower's), the frame counter as id
        let script = r#"already_processed(#{ tsn: 7, endpoint: 1 }, #{ device: #{ ieee_address: "0x01" } }, 10, "0x01_34")"#;
        let ast = engine.compile(script).unwrap();
        let seen = || engine.eval_ast::<bool>(&ast).unwrap();
        assert_eq!((seen(), seen()), (false, true));
    }

    /// A script calls native converters only from inside a converter (they need its message
    /// and context), and only native ones.
    #[test]
    fn native_converter_calls_need_a_converter() {
        let (engine, _) = engine(Arc::new(DeviceStore::default()));
        let err = |script: &str| engine.eval::<Dynamic>(script).unwrap_err().to_string();
        let e = err("fz::humidity().convert(#{ data: #{} }, #{})");
        assert!(e.contains("convert: only inside a converter"), "{e}");
        let e = err(r#"tz::on_off().convert_set("state", "ON", #{})"#);
        assert!(e.contains("convert_set: only inside a converter"), "{e}");
        let e = err(r#"tz::on_off().convert_get("state", #{})"#);
        assert!(e.contains("convert_get: only inside a converter"), "{e}");
    }
}
