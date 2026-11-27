//! Device definitions.
//!
//! Building blocks (exposes, converters, extends, ZCL actions) are native Rust. Device
//! definitions are Rhai scripts in the `devices/` directory which compose those blocks and
//! can add their own converters as Rhai closures. A script is evaluated once at load time
//! into a native [`Definition`]; only script converters are interpreted afterwards.

pub mod exposes;
mod native;
mod script;

use std::path::Path;
use std::sync::Arc;

use anyhow::Result;
use serde_json::{Map, Value as Json, json};

use crate::database::DeviceRecord;
pub use exposes::Expose;

pub type Payload = Map<String, Json>;

/// A decoded ZCL message, shaped like zigbee-herdsman's message passed to `fromZigbee`.
#[derive(Debug, Clone)]
pub struct ZclMessage {
    /// Cluster name, e.g. `genOnOff`.
    pub cluster: String,
    /// `attributeReport`, `readResponse`, `command<Name>`, ...
    pub msg_type: String,
    pub endpoint: u8,
    pub data: Payload,
    pub linkquality: u8,
}

/// Context given to converters.
pub struct Meta<'a> {
    pub model: &'a str,
    pub device: &'a DeviceRecord,
    /// Device options from `configuration.yaml` (calibration, precision, ...).
    pub options: &'a Payload,
    /// Current (cached) state of the device.
    pub state: &'a Payload,
}

/// A request to the device, produced by `toZigbee` converters, configure steps and polls.
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Command {
        endpoint: Option<u8>,
        cluster: String,
        command: u8,
        cluster_specific: bool,
        payload: Vec<u8>,
        manufacturer_code: Option<u16>,
    },
    Read {
        endpoint: Option<u8>,
        cluster: String,
        attributes: Vec<String>,
        manufacturer_code: Option<u16>,
    },
    Write {
        endpoint: Option<u8>,
        cluster: String,
        /// `(attribute name or id, explicit data type, value)`
        attributes: Vec<(String, Option<u8>, Json)>,
        manufacturer_code: Option<u16>,
        disable_response: bool,
    },
    Bind {
        endpoint: Option<u8>,
        cluster: String,
    },
    ConfigureReporting {
        endpoint: Option<u8>,
        cluster: String,
        attribute: String,
        min: u16,
        max: u16,
        change: Json,
    },
}

/// Result of a `convertSet`.
#[derive(Debug, Default)]
pub struct SetResult {
    pub actions: Vec<Action>,
    /// Optimistic state update published after the actions succeeded.
    pub state: Payload,
}

pub type NativeFz = Arc<dyn Fn(&ZclMessage, &Meta) -> Option<Payload> + Send + Sync>;
pub type NativeSet = Arc<dyn Fn(&str, &Json, &Meta) -> Result<SetResult> + Send + Sync>;
pub type NativeGet = Arc<dyn Fn(&str, &Meta) -> Result<Vec<Action>> + Send + Sync>;

#[derive(Clone)]
pub struct ScriptFn {
    pub ptr: rhai::FnPtr,
    pub ast: Arc<rhai::AST>,
}

#[derive(Clone)]
pub enum FzImpl {
    Native(NativeFz),
    Script(ScriptFn),
}

#[derive(Clone)]
pub struct FromZigbee {
    pub cluster: String,
    pub types: Vec<String>,
    pub options: Vec<Expose>,
    pub convert: FzImpl,
}

#[derive(Clone)]
pub enum SetImpl {
    Native(NativeSet),
    Script(ScriptFn),
}

#[derive(Clone)]
pub enum GetImpl {
    Native(NativeGet),
    Script(ScriptFn),
}

#[derive(Clone)]
pub struct ToZigbee {
    pub keys: Vec<String>,
    pub options: Vec<Expose>,
    pub set: Option<SetImpl>,
    pub get: Option<GetImpl>,
}

/// A reusable bundle of exposes, converters and configure steps (herdsman `modernExtend`).
#[derive(Clone, Default)]
pub struct Extend {
    pub exposes: Vec<Expose>,
    pub options: Vec<Expose>,
    pub from_zigbee: Vec<FromZigbee>,
    pub to_zigbee: Vec<ToZigbee>,
    pub configure: Vec<Action>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Fingerprint {
    pub model_id: Option<String>,
    pub manufacturer_name: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Poll {
    pub interval_secs: u64,
    pub actions: Vec<Action>,
}

#[derive(Clone)]
pub struct Definition {
    pub zigbee_model: Vec<String>,
    pub fingerprint: Vec<Fingerprint>,
    pub model: String,
    pub vendor: String,
    pub description: String,
    pub exposes: Vec<Expose>,
    pub options: Vec<Expose>,
    pub from_zigbee: Vec<FromZigbee>,
    pub to_zigbee: Vec<ToZigbee>,
    pub configure: Vec<Action>,
    pub poll: Vec<Poll>,
    /// `forceDeviceType`
    pub device_type: Option<String>,
}

impl Definition {
    /// Port of herdsman-converters' `processExtensions` + `prepareDefinition`.
    fn finalize(mut self, extends: Vec<Extend>) -> Self {
        for ext in extends {
            self.exposes.extend(ext.exposes);
            self.options.extend(ext.options);
            self.from_zigbee.extend(ext.from_zigbee);
            self.to_zigbee.extend(ext.to_zigbee);
            self.configure.extend(ext.configure);
        }
        let mut keys: Vec<String> = self.options.iter().filter_map(|o| o.name.clone()).collect();
        // calibration / precision options derived from the exposes
        let mut extra = vec![];
        for e in &self.exposes {
            let Some(name) = e.name.as_deref() else { continue };
            if e.kind != "numeric" || keys.iter().any(|k| k == name) {
                continue;
            }
            let Some(precision) = exposes::default_precision(name) else { continue };
            if name == "voltage" && e.unit.as_deref() == Some("mV") {
                continue;
            }
            let kind = if exposes::is_percentual(name) { "percentual" } else { "absolute" };
            extra.push(exposes::presets::calibration(name, kind).with_value_step(json!(0.1)));
            if precision != 0 {
                extra.push(exposes::presets::precision(name));
            }
            keys.push(name.to_string());
        }
        self.options.extend(extra);
        // options contributed by converters (toZigbee first, like herdsman)
        let converter_options: Vec<Expose> = self
            .to_zigbee
            .iter()
            .flat_map(|t| t.options.clone())
            .chain(self.from_zigbee.iter().flat_map(|f| f.options.clone()))
            .collect();
        for o in converter_options {
            let name = o.name.clone().unwrap_or_default();
            if !keys.contains(&name) {
                keys.push(name);
                self.options.push(o);
            }
        }
        self
    }

    pub fn matches(&self, model_id: Option<&str>, manufacturer: Option<&str>) -> bool {
        let fingerprint = self.fingerprint.iter().any(|f| {
            f.model_id.as_deref().is_none_or(|m| Some(m) == model_id)
                && f.manufacturer_name.as_deref().is_none_or(|m| Some(m) == manufacturer)
                && (f.model_id.is_some() || f.manufacturer_name.is_some())
        });
        fingerprint || model_id.is_some_and(|m| self.zigbee_model.iter().any(|z| z == m))
    }

    /// Exposes as published in `bridge/devices` (zigbee2mqtt appends `linkquality`).
    pub fn exposes_with_linkquality(&self) -> Vec<Expose> {
        let mut e = self.exposes.clone();
        e.push(exposes::presets::linkquality());
        e
    }

    /// The `definition` object of `bridge/devices`.
    pub fn payload(&self) -> Json {
        json!({
            "source": "native",
            "model": self.model,
            "vendor": self.vendor,
            "description": self.description,
            "exposes": self.exposes_with_linkquality(),
            "supports_ota": false,
            "options": self.options,
        })
    }
}

pub struct Registry {
    engine: Arc<rhai::Engine>,
    pub definitions: Vec<Arc<Definition>>,
}

impl Registry {
    /// Loads every `*.rhai` file in `dir`.
    pub fn load_dir(dir: &Path) -> Result<Self> {
        let (engine, collector) = script::engine();
        let engine = Arc::new(engine);
        let mut definitions = vec![];
        let mut files: Vec<_> = std::fs::read_dir(dir)?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|e| e == "rhai"))
            .collect();
        files.sort();
        for file in files {
            let defs = script::load_file(&engine, &collector, &file)?;
            tracing::info!("Loaded {} device definition(s) from {}", defs.len(), file.display());
            definitions.extend(defs.into_iter().map(Arc::new));
        }
        Ok(Self { engine, definitions })
    }

    pub fn find(&self, model_id: Option<&str>, manufacturer: Option<&str>) -> Option<Arc<Definition>> {
        self.definitions.iter().find(|d| d.matches(model_id, manufacturer)).cloned()
    }

    /// Runs all matching `fromZigbee` converters and applies calibration / precision.
    pub fn convert_from_zigbee(&self, def: &Definition, msg: &ZclMessage, meta: &Meta) -> Payload {
        let mut payload = Payload::new();
        for fz in def.from_zigbee.iter().filter(|f| f.cluster == msg.cluster && f.types.contains(&msg.msg_type)) {
            let result = match &fz.convert {
                FzImpl::Native(f) => f(msg, meta),
                FzImpl::Script(s) => match script::call_fz(&self.engine, s, msg, meta) {
                    Ok(p) => p,
                    Err(e) => {
                        tracing::error!("{}: fromZigbee script for {} failed: {e}", def.model, msg.cluster);
                        None
                    }
                },
            };
            if let Some(p) = result {
                payload.extend(p);
            }
        }
        post_process(def, &mut payload, meta.options);
        payload
    }

    /// Finds the `toZigbee` converter handling `key` and runs its `convertSet`.
    pub fn convert_set(&self, def: &Definition, key: &str, value: &Json, meta: &Meta) -> Result<SetResult> {
        let tz = def
            .to_zigbee
            .iter()
            .find(|t| t.set.is_some() && t.keys.iter().any(|k| k == key))
            .ok_or_else(|| anyhow::anyhow!("No converter available for '{key}' ({value})"))?;
        match tz.set.as_ref().expect("checked above") {
            SetImpl::Native(f) => f(key, value, meta),
            SetImpl::Script(s) => script::call_set(&self.engine, s, key, value, meta),
        }
    }

    pub fn convert_get(&self, def: &Definition, key: &str, meta: &Meta) -> Result<Vec<Action>> {
        let tz = def
            .to_zigbee
            .iter()
            .find(|t| t.get.is_some() && t.keys.iter().any(|k| k == key))
            .ok_or_else(|| anyhow::anyhow!("No converter available for get '{key}'"))?;
        match tz.get.as_ref().expect("checked above") {
            GetImpl::Native(f) => f(key, meta),
            GetImpl::Script(s) => script::call_get(&self.engine, s, key, meta),
        }
    }
}

/// Port of `postProcessConvertedFromZigbeeMessage` (calibration and precision rounding).
fn post_process(def: &Definition, payload: &mut Payload, options: &Payload) {
    for (key, value) in payload.iter_mut() {
        let Some(number) = value.as_f64() else { continue };
        let Some(expose) = def.exposes.iter().find(|e| e.property.as_deref() == Some(key)) else { continue };
        let Some(name) = expose.name.as_deref() else { continue };
        let Some(default_precision) = exposes::default_precision(name) else { continue };
        let calibration = options.get(&format!("{name}_calibration")).and_then(Json::as_f64).unwrap_or(0.0);
        let mut v = number;
        if exposes::is_percentual(name) {
            v += v * calibration / 100.0;
        } else {
            v += calibration;
        }
        let precision = options
            .get(&format!("{name}_precision"))
            .and_then(Json::as_u64)
            .map_or(default_precision, |p| p as u32);
        *value = number_json(precision_round(v, precision));
    }
}

pub fn precision_round(v: f64, precision: u32) -> f64 {
    let f = 10f64.powi(precision as i32);
    (v * f).round() / f
}

/// Integers are published without a fractional part (like JavaScript numbers).
pub fn number_json(v: f64) -> Json {
    if v.fract() == 0.0 && v.abs() < 9.0e15 { json!(v as i64) } else { json!(v) }
}

#[cfg(test)]
mod tests;
