//! Device definitions.
//!
//! Building blocks (exposes, converters, extends, ZCL actions) are native Rust. Device
//! definitions are Rhai scripts in the `devices/` directory which compose those blocks and
//! can add their own converters as Rhai closures. A script is evaluated once at load time
//! into a native [`Definition`]; only script converters are interpreted afterwards.

pub mod exposes;
mod kelvin_xy;
mod light;
mod native;
mod script;

use std::path::Path;
use std::sync::Arc;

use anyhow::Result;
use serde_json::{Map, Value as Json, json};

use crate::database::DeviceRecord;
pub use crate::zcl::{CustomAttribute, CustomCluster};
pub use exposes::Expose;
pub use native::tuya;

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
    /// The whole `/set` message (herdsman `meta.message`); empty outside of `convertSet`.
    pub message: &'a Payload,
}

impl Meta<'_> {
    /// Cached attribute of the device (first endpoint having it), e.g. `colorTempPhysicalMin`.
    pub fn cached(&self, cluster: &str, attribute: &str) -> Option<&Json> {
        self.device.endpoints.values().find_map(|e| e.cached_attribute(cluster, attribute))
    }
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
        /// Do not wait for (and ask the device not to send) a default response.
        disable_response: bool,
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
    /// herdsman `endpoint.saveClusterAttributeKeyValue`: stores attribute values in the
    /// database cache without talking to the device (e.g. fixed divisors).
    SaveAttributes {
        endpoint: Option<u8>,
        cluster: String,
        data: Payload,
    },
    /// Sets a field of the device in `database.db` (`powerSource`, `checkinInterval`, ...), like
    /// herdsman-converters' `device.powerSource = ...; device.save()`. With `only_if` the field
    /// is changed only when its current value equals it (e.g. `"Unknown"`).
    SetDeviceField {
        field: String,
        value: Json,
        only_if: Option<Json>,
    },
    /// Executes `action` after `ms` milliseconds without waiting for it (herdsman `setTimeout`).
    Delayed {
        ms: u64,
        action: Box<Action>,
    },
    /// Executes `action`, a failure is only logged (herdsman `try { .. } catch { }`).
    Optional(Box<Action>),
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
pub type NativeRespond = Arc<dyn Fn(&ZclMessage, &Meta) -> Vec<Action> + Send + Sync>;
pub type NativeExposes = Arc<dyn Fn(&DeviceRecord) -> Vec<Expose> + Send + Sync>;

/// Exposes depending on the device (herdsman `exposes: [(device, options) => [...]]`), inserted
/// at `index` of the static exposes.
#[derive(Clone)]
pub struct DynamicExposes {
    pub index: usize,
    pub exposes: NativeExposes,
}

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

/// A `fromZigbee` converter that answers the device instead of producing state
/// (herdsman converters calling `msg.endpoint.command(...)`, e.g. Tuya time sync).
#[derive(Clone)]
pub struct Responder {
    pub cluster: String,
    pub types: Vec<String>,
    pub respond: NativeRespond,
}

/// A reusable bundle of exposes, converters and configure steps (herdsman `modernExtend`).
#[derive(Clone, Default)]
pub struct Extend {
    pub exposes: Vec<Expose>,
    pub options: Vec<Expose>,
    pub from_zigbee: Vec<FromZigbee>,
    pub to_zigbee: Vec<ToZigbee>,
    pub configure: Vec<Action>,
    pub responders: Vec<Responder>,
    pub poll: Vec<Poll>,
    pub custom_clusters: Vec<CustomCluster>,
    /// Exposes computed per device, appended after this extend's static exposes.
    pub dynamic_exposes: Vec<NativeExposes>,
}

/// herdsman-converters `Fingerprint` (the fields used by the supported devices).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Fingerprint {
    pub model_id: Option<String>,
    pub manufacturer_name: Option<String>,
    /// `type`: `EndDevice`, `Router`
    pub device_type: Option<String>,
    pub endpoints: Option<Vec<FingerprintEndpoint>>,
    pub priority: i64,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct FingerprintEndpoint {
    pub id: Option<u8>,
    pub profile_id: Option<u16>,
    pub device_id: Option<u16>,
    pub input_clusters: Option<Vec<u16>>,
    pub output_clusters: Option<Vec<u16>>,
}

impl Fingerprint {
    /// `isFingerprintMatch`
    pub fn matches(&self, dev: &DeviceRecord) -> bool {
        let eq = |f: &Option<String>, d: &Option<String>| f.as_deref().is_none_or(|f| d.as_deref() == Some(f));
        let basic = eq(&self.model_id, &dev.model_id)
            && eq(&self.manufacturer_name, &dev.manuf_name)
            && self.device_type.as_deref().is_none_or(|t| dev.device_type == t);
        let Some(endpoints) = &self.endpoints else { return basic };
        if !basic || endpoints.iter().map(|e| e.id).collect::<Vec<_>>() != dev.ep_list.iter().map(|e| Some(*e)).collect::<Vec<_>>() {
            return false;
        }
        endpoints.iter().all(|f| {
            let d = f.id.and_then(|id| dev.endpoint(id));
            f.device_id.is_none_or(|v| d.is_some_and(|d| d.dev_id == Some(v)))
                && f.profile_id.is_none_or(|v| d.is_some_and(|d| d.prof_id == Some(v)))
                && f.input_clusters.as_ref().is_none_or(|v| d.is_some_and(|d| &d.in_cluster_list == v))
                && f.output_clusters.as_ref().is_none_or(|v| d.is_some_and(|d| &d.out_cluster_list == v))
        })
    }
}

/// `whiteLabel` entry with a fingerprint: devices matching it are published with this model,
/// vendor and description.
#[derive(Clone, Debug, PartialEq)]
pub struct WhiteLabel {
    pub vendor: Option<String>,
    pub model: String,
    pub description: Option<String>,
    pub fingerprint: Vec<Fingerprint>,
}

/// herdsman `m.poll()`: actions executed periodically.
#[derive(Clone, Debug)]
pub struct Poll {
    /// Default interval; `<= 0` disables the poll.
    pub interval_secs: i64,
    /// Device option overriding the interval (e.g. `measurement_poll_interval`).
    pub option: Option<String>,
    pub actions: Vec<Action>,
}

impl Poll {
    /// Interval in seconds for a device with `options`, `None` when polling is disabled.
    pub fn interval(&self, options: &Payload) -> Option<u64> {
        let secs = self
            .option
            .as_deref()
            .and_then(|o| options.get(o))
            .and_then(|v| v.as_f64().or_else(|| v.as_str().and_then(|s| s.parse().ok())))
            .map_or(self.interval_secs, |v| v as i64);
        u64::try_from(secs).ok().filter(|s| *s > 0)
    }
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
    pub responders: Vec<Responder>,
    pub poll: Vec<Poll>,
    pub custom_clusters: Vec<CustomCluster>,
    pub dynamic_exposes: Vec<DynamicExposes>,
    /// `forceDeviceType`
    pub device_type: Option<String>,
    pub white_label: Vec<WhiteLabel>,
}

impl Definition {
    /// Port of herdsman-converters' `processExtensions` + `prepareDefinition`.
    fn finalize(mut self, extends: Vec<Extend>) -> Self {
        for ext in extends {
            self.exposes.extend(ext.exposes);
            let index = self.exposes.len();
            self.dynamic_exposes.extend(ext.dynamic_exposes.into_iter().map(|exposes| DynamicExposes { index, exposes }));
            for c in ext.custom_clusters {
                // deviceAddCustomCluster: a cluster with the same name gets the attributes added
                match self.custom_clusters.iter_mut().find(|e| e.name == c.name) {
                    Some(e) => e.attributes.extend(c.attributes),
                    None => self.custom_clusters.push(c),
                }
            }
            self.options.extend(ext.options);
            self.from_zigbee.extend(ext.from_zigbee);
            self.to_zigbee.extend(ext.to_zigbee);
            self.configure.extend(ext.configure);
            self.responders.extend(ext.responders);
            self.poll.extend(ext.poll);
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

    /// zigbee_model match (case insensitive, like herdsman's index lookup).
    fn matches_zigbee_model(&self, model_id: &str) -> bool {
        let m = model_id.to_lowercase();
        self.zigbee_model.iter().any(|z| z.to_lowercase() == m)
    }

    /// Highest priority of a matching fingerprint.
    fn fingerprint_priority(&self, dev: &DeviceRecord) -> Option<i64> {
        self.fingerprint.iter().filter(|f| f.matches(dev)).map(|f| f.priority).max()
    }

    /// Cluster / attribute names for devices of this definition.
    pub fn clusters(&self) -> crate::zcl::Clusters<'_> {
        crate::zcl::Clusters::new(&self.custom_clusters)
    }

    /// Exposes of a device; device dependent exposes are evaluated for `device` (or, like
    /// herdsman's dummy device, contribute nothing without one).
    pub fn exposes_for(&self, device: Option<&DeviceRecord>) -> Vec<Expose> {
        let mut out = self.exposes.clone();
        if let Some(device) = device {
            for d in self.dynamic_exposes.iter().rev() {
                let items = (d.exposes)(device);
                let at = d.index.min(out.len());
                out.splice(at..at, items);
            }
        }
        out
    }

    /// Exposes as published in `bridge/devices` (zigbee2mqtt appends `linkquality`).
    pub fn exposes_with_linkquality(&self, device: Option<&DeviceRecord>) -> Vec<Expose> {
        let mut e = self.exposes_for(device);
        e.push(exposes::presets::linkquality());
        e
    }

    /// The `definition` object of `bridge/devices`.
    pub fn payload(&self, device: Option<&DeviceRecord>) -> Json {
        json!({
            "source": "native",
            "model": self.model,
            "vendor": self.vendor,
            "description": self.description,
            "exposes": self.exposes_with_linkquality(device),
            "supports_ota": false,
            "options": self.options,
        })
    }
}

pub struct Registry {
    engine: Arc<rhai::Engine>,
    pub definitions: Vec<Arc<Definition>>,
    /// Per definition: its white labels with fingerprints as ready definitions.
    white_labels: Vec<Vec<(Vec<Fingerprint>, Arc<Definition>)>>,
}

fn white_label_definitions(def: &Definition) -> Vec<(Vec<Fingerprint>, Arc<Definition>)> {
    def.white_label
        .iter()
        .filter(|w| !w.fingerprint.is_empty())
        .map(|w| {
            let mut d = def.clone();
            d.model = w.model.clone();
            d.vendor = w.vendor.clone().unwrap_or(d.vendor);
            d.description = w.description.clone().unwrap_or(d.description);
            (w.fingerprint.clone(), Arc::new(d))
        })
        .collect()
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
        let white_labels = definitions.iter().map(|d| white_label_definitions(d)).collect();
        Ok(Self { engine, definitions, white_labels })
    }

    #[cfg(test)]
    fn with_definitions(&self, definitions: Vec<Arc<Definition>>) -> Self {
        let white_labels = definitions.iter().map(|d| white_label_definitions(d)).collect();
        Self { engine: self.engine.clone(), definitions, white_labels }
    }

    /// herdsman `findByDevice`: candidates are the definitions listing the modelID (as zigbee
    /// model or in a fingerprint); a matching fingerprint (highest priority) wins over a zigbee
    /// model match; then a white label with a matching fingerprint replaces model / vendor /
    /// description.
    pub fn find_device(&self, dev: &DeviceRecord) -> Option<Arc<Definition>> {
        let model_id = dev.model_id.as_deref()?;
        let candidates: Vec<usize> = (0..self.definitions.len())
            .filter(|i| {
                let d = &self.definitions[*i];
                d.matches_zigbee_model(model_id) || d.fingerprint.iter().any(|f| f.model_id.as_deref() == Some(model_id))
            })
            .collect();
        let index = if candidates.len() == 1 && !self.definitions[candidates[0]].zigbee_model.is_empty() {
            Some(candidates[0])
        } else {
            let mut best: Option<(i64, usize)> = None;
            for &i in &candidates {
                if let Some(p) = self.definitions[i].fingerprint_priority(dev)
                    && best.is_none_or(|(bp, _)| p > bp)
                {
                    best = Some((p, i));
                }
            }
            best.map(|(_, i)| i).or_else(|| candidates.iter().copied().find(|i| self.definitions[*i].matches_zigbee_model(model_id)))
        }?;
        let white_label = self.white_labels[index].iter().find(|(fps, _)| fps.iter().any(|f| f.matches(dev)));
        Some(white_label.map_or_else(|| self.definitions[index].clone(), |(_, d)| d.clone()))
    }

    /// [`Self::find_device`] for a device known only by modelID and manufacturer name.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn find(&self, model_id: Option<&str>, manufacturer: Option<&str>) -> Option<Arc<Definition>> {
        let dev = DeviceRecord {
            model_id: model_id.map(String::from),
            manuf_name: manufacturer.map(String::from),
            device_type: "Unknown".into(),
            ..Default::default()
        };
        self.find_device(&dev)
    }

    /// Actions with which the matching responders answer `msg`.
    pub fn respond(&self, def: &Definition, msg: &ZclMessage, meta: &Meta) -> Vec<Action> {
        def.responders
            .iter()
            .filter(|r| r.cluster == msg.cluster && r.types.contains(&msg.msg_type))
            .flat_map(|r| (r.respond)(msg, meta))
            .collect()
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

    /// Index of the `toZigbee` converter for `key` (zigbee2mqtt: the first one listing it).
    pub fn find_converter(&self, def: &Definition, key: &str) -> Option<usize> {
        def.to_zigbee.iter().position(|t| t.keys.iter().any(|k| k == key))
    }

    /// Runs `convertSet` of converter `index`.
    pub fn run_set(&self, def: &Definition, index: usize, key: &str, value: &Json, meta: &Meta) -> Result<SetResult> {
        match def.to_zigbee.get(index).and_then(|t| t.set.as_ref()) {
            Some(SetImpl::Native(f)) => f(key, value, meta),
            Some(SetImpl::Script(s)) => script::call_set(&self.engine, s, key, value, meta),
            None => anyhow::bail!("No converter available for 'set' '{key}' ({value})"),
        }
    }

    /// Finds the `toZigbee` converter handling `key` and runs its `convertSet`.
    #[cfg_attr(not(test), allow(dead_code))]
    /// A single key `/set` (the message is `{key: value}` unless `meta.message` has the key).
    pub fn convert_set(&self, def: &Definition, key: &str, value: &Json, meta: &Meta) -> Result<SetResult> {
        let index = self.find_converter(def, key).ok_or_else(|| anyhow::anyhow!("No converter available for '{key}' ({value})"))?;
        if meta.message.contains_key(key) {
            return self.run_set(def, index, key, value, meta);
        }
        let message = Payload::from_iter([(key.to_string(), value.clone())]);
        self.run_set(def, index, key, value, &Meta { message: &message, ..*meta })
    }

    pub fn convert_get(&self, def: &Definition, key: &str, meta: &Meta) -> Result<Vec<Action>> {
        let index = self.find_converter(def, key).ok_or_else(|| anyhow::anyhow!("No converter available for '{key}'"))?;
        match def.to_zigbee[index].get.as_ref() {
            Some(GetImpl::Native(f)) => f(key, meta),
            Some(GetImpl::Script(s)) => script::call_get(&self.engine, s, key, meta),
            None => anyhow::bail!("No converter available for 'get' '{key}'"),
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
