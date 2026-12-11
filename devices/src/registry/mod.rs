//! The definition registry: finds the definition of a device and runs its converters.

mod error;
mod index;
mod loader;

pub use error::{ConvertError, Verb};
pub(crate) use index::file_stamp;
pub use index::{EntryDetails, IndexEntry, ScriptRef};
pub use loader::bundled;
pub use loader::{Location, rhai_files};

use parking_lot::Mutex;
use std::collections::HashMap;
use std::sync::Arc;

use anyhow::Result;
use serde_json::Value as Json;

use crate::DeviceStore;
use crate::FzImpl;
use crate::GetImpl;
use crate::Payload;
use crate::RespondImpl;
use crate::Routed;
use crate::SetImpl;
use crate::SetResult;
use crate::ZclMessage;
use crate::action::Action;
use crate::definition::Definition;
use crate::exposes::{self};
use crate::generate;
use crate::number::number_json;
use crate::script;
use crate::{Meta, SetMeta};
use model::database::DeviceRecord;
use protocol::types::{DeviceType, Ieee};

/// Compiled definitions of one script file (`None`: the script failed to load).
type LoadedFile = Option<Arc<Vec<Arc<Definition>>>>;

/// Device definitions, loaded lazily: at startup only an index (model IDs, fingerprints, white
/// labels) is kept; a script is compiled when a device needs one of its definitions.
pub struct Registry {
    engine: Arc<rhai::Engine>,
    store: Arc<DeviceStore>,
    collector: script::Collector,
    /// The definition directories (where their scripts' imports are looked up)
    dirs: Vec<std::path::PathBuf>,
    index: Vec<IndexEntry>,
    /// Vendor and description per index entry, when loaded with details
    details: Option<Vec<EntryDetails>>,
    /// `(lower case modelID, index entry listing it)` (zigbee model or fingerprint), sorted
    by_model: Vec<(Box<str>, u32)>,
    loaded: Mutex<HashMap<ScriptRef, LoadedFile>>,
    /// `(entry, white label)` -> definition with the white label's model / vendor / description
    white_labels: Mutex<HashMap<(usize, usize), Arc<Definition>>>,
    /// IEEE address -> definition generated for a device without one, and the generator's
    /// inputs it was generated from
    generated: Mutex<HashMap<Ieee, (generate::Inputs, Arc<Definition>)>>,
}

/// The index key of fingerprints without a modelID, and the one a device without a modelID
/// looks up (herdsman's `models-index.json` key `"null"`).
pub(super) const NO_MODEL_ID: &str = "null";

/// Test registries. Every test gets its own registry (and so its own converter store), but the
/// scripts are indexed once per process into a cache, so a registry loads without evaluating
/// every script (only the scripts a test uses are compiled).
#[cfg(any(test, feature = "test-support"))]
impl Registry {
    fn cached_for_tests(location: Location, name: &str) -> Self {
        let cache = std::env::temp_dir().join(format!("zigbee2mqtt-rs-test-index-{name}.json"));
        Self::load_dirs_with_details(&[(location, crate::Source::Native)], Some(&cache))
            .expect("device definitions load")
    }

    /// The definitions of the `devices/` directory.
    pub fn devices_dir_for_tests() -> Self {
        static DIR: std::sync::LazyLock<std::path::PathBuf> =
            std::sync::LazyLock::new(|| std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")));
        static INDEXED: std::sync::Once = std::sync::Once::new();
        INDEXED.call_once(|| drop(Self::cached_for_tests(Location::Dir(&DIR), "dir")));
        Self::cached_for_tests(Location::Dir(&DIR), "dir")
    }

    /// The definitions bundled into the binary.
    pub fn bundled_for_tests() -> Self {
        static INDEXED: std::sync::Once = std::sync::Once::new();
        INDEXED.call_once(|| drop(Self::cached_for_tests(Location::Bundled, "bundled")));
        Self::cached_for_tests(Location::Bundled, "bundled")
    }
}

impl Registry {
    /// Vendor and description of index entry `i` (`None` unless loaded with details, see
    /// [`Self::load_dirs_with_details`]).
    pub fn details(&self, i: usize) -> Option<&EntryDetails> {
        self.details.as_ref()?.get(i)
    }

    /// Index entries listing `model_id` (lower case) as zigbee model or in a fingerprint.
    fn candidates(&self, model_id: &str) -> impl Iterator<Item = usize> + '_ {
        let m = model_id.to_lowercase();
        let start = self.by_model.partition_point(|(k, _)| **k < *m);
        self.by_model[start..]
            .iter()
            .take_while(move |(k, _)| **k == *m)
            .map(|(_, i)| *i as usize)
    }

    /// The index of the definitions: one entry per definition, in load order.
    pub fn index(&self) -> &[IndexEntry] {
        &self.index
    }

    /// Converter state per device (herdsman `globalStore`), for converter contexts in tests.
    #[cfg(any(test, feature = "test-support"))]
    pub fn store(&self) -> &DeviceStore {
        &self.store
    }

    /// The converters' store, which the scripts use too: the application's state cache holds
    /// it (and forgets a device's entry with the device).
    pub fn shared_store(&self) -> Arc<DeviceStore> {
        self.store.clone()
    }

    /// herdsman `findByDevice`: candidates are the definitions listing the modelID (as zigbee
    /// model or in a fingerprint); a matching fingerprint (highest priority) wins over a zigbee
    /// model match; then a white label with a matching fingerprint replaces model / vendor /
    /// description. Only the matched definition's script is compiled.
    pub fn find_device(&self, dev: &DeviceRecord) -> Option<Arc<Definition>> {
        // a device without a modelID gets the fingerprints without one, as in herdsman
        let model_id = dev.model_id.as_deref().unwrap_or(NO_MODEL_ID);
        let candidates: Vec<usize> = self.candidates(model_id).collect();
        if candidates.is_empty() {
            return None;
        }
        let index = if candidates.len() == 1 && !self.index[candidates[0]].zigbee_model.is_empty() {
            Some(candidates[0])
        } else {
            let mut best: Option<(i64, usize)> = None;
            for &i in &candidates {
                if let Some(p) = self.index[i].fingerprint_priority(dev)
                    && best.is_none_or(|(bp, _)| p > bp)
                {
                    best = Some((p, i));
                }
            }
            best.map(|(_, i)| i).or_else(|| {
                dev.model_id.as_ref()?;
                candidates
                    .iter()
                    .copied()
                    .find(|i| self.index[*i].matches_zigbee_model(model_id))
            })
        }?;
        let def = self.definition(index)?;
        let Some(w) = self.index[index]
            .white_label
            .iter()
            .position(|w| w.fingerprint.iter().any(|f| f.matches(dev)))
        else {
            return Some(def);
        };
        let mut wl = self.white_labels.lock();
        let label = &self.index[index].white_label[w];
        Some(
            wl.entry((index, w))
                .or_insert_with(|| Arc::new(def.with_white_label(label)))
                .clone(),
        )
    }

    /// herdsman `findByDevice(device, generateForUnknown = true)`: the definition of the device,
    /// else one generated from its clusters ([`crate::generate`]). The generated
    /// definition is kept while the generator's inputs stay the same (clusters, model, cached
    /// color capabilities, ...).
    pub fn find_or_generate(&self, dev: &DeviceRecord) -> Option<Arc<Definition>> {
        self.find_device(dev)
            .or_else(|| self.generated_definition(dev))
    }

    fn generated_definition(&self, dev: &DeviceRecord) -> Option<Arc<Definition>> {
        let inputs = generate::Inputs::of(dev);
        if let Some((used, def)) = self.generated.lock().get(&dev.ieee_addr)
            && *used == inputs
        {
            return Some(def.clone());
        }
        let source = inputs.source();
        // the collector is shared with the lazily compiled scripts: compile under their lock
        let compiled = {
            let _loaded = self.loaded.lock();
            script::load_source(
                &self.engine,
                &self.collector,
                "generated definition",
                &source,
                script::Imports::none(),
            )
        };
        let mut def = match compiled.map(|d| d.definitions.into_iter().next()) {
            Ok(Some(def)) => def,
            Ok(None) => return None,
            Err(e) => {
                tracing::error!("Generated definition of {} failed: {e:#}", dev.ieee_addr);
                return None;
            }
        };
        def.source = crate::Source::Generated;
        let def = Arc::new(def);
        self.generated
            .lock()
            .insert(dev.ieee_addr, (inputs, def.clone()));
        Some(def)
    }

    /// Drops the definition generated for a device that is gone.
    pub fn forget_generated(&self, ieee: Ieee) {
        self.generated.lock().remove(&ieee);
    }

    /// [`Self::find_device`] for a device known only by modelID and manufacturer name.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn find(
        &self,
        model_id: Option<&str>,
        manufacturer: Option<&str>,
    ) -> Option<Arc<Definition>> {
        let dev = DeviceRecord {
            model_id: model_id.map(String::from),
            manuf_name: manufacturer.map(String::from),
            device_type: DeviceType::Unknown,
            ..Default::default()
        };
        self.find_device(&dev)
    }

    /// Actions with which the matching responders answer `msg`.
    pub fn respond(&self, def: &Definition, msg: &ZclMessage, meta: &Meta) -> Vec<Action> {
        def.responders
            .iter()
            .filter(|r| r.cluster == msg.cluster && r.types.contains(&msg.msg_type))
            .flat_map(|r| match &r.respond {
                RespondImpl::Native(f) => f(msg, meta),
                RespondImpl::Script(s) => script::call_respond(&self.engine, s, msg, meta)
                    .unwrap_or_else(|e| {
                        tracing::error!(
                            "{}: responder script for {} failed: {e}",
                            def.model,
                            msg.cluster
                        );
                        vec![]
                    }),
            })
            .collect()
    }

    /// Runs all matching `fromZigbee` converters and applies calibration / precision.
    pub fn convert_from_zigbee(&self, def: &Definition, msg: &ZclMessage, meta: &Meta) -> Payload {
        let mut payload = Payload::new();
        for fz in def.converters_of(msg) {
            let result = match &fz.convert {
                FzImpl::Native(f) => f(msg, meta),
                FzImpl::Script(s) => match script::call_fz(&self.engine, s, msg, meta) {
                    Ok(p) => p,
                    Err(e) => {
                        tracing::error!(
                            "{}: fromZigbee script for {} failed: {e}",
                            def.model,
                            msg.cluster
                        );
                        None
                    }
                },
            };
            if let Some(p) = result {
                payload.extend(p);
            }
        }
        post_process(def, &mut payload, meta);
        payload
    }

    /// Index of the `toZigbee` converter for `key` (zigbee2mqtt: the first one listing it).
    #[cfg(test)]
    pub fn find_converter(&self, def: &Definition, key: &str) -> Option<usize> {
        self.find_converter_on(def, key, None)
    }

    /// [`Self::find_converter`] for a key addressed to an endpoint: converters limited to some
    /// endpoints (`endpoints`) only handle those.
    pub fn find_converter_on(
        &self,
        def: &Definition,
        key: &str,
        endpoint_name: Option<&str>,
    ) -> Option<usize> {
        def.to_zigbee.iter().position(|t| {
            t.keys.iter().any(|k| k == key)
                && t.endpoints
                    .as_ref()
                    .is_none_or(|eps| endpoint_name.is_some_and(|n| eps.iter().any(|e| e == n)))
        })
    }

    /// zigbee2mqtt `publish.ts`: the endpoint and converter of one key of a `/set` / `/get`
    /// message. `topic_endpoint` is the endpoint of `<device>/<endpoint>/set`; a key with an
    /// endpoint name (`state_l1`) overrides it.
    pub fn route(
        &self,
        def: &Definition,
        device: &DeviceRecord,
        topic_endpoint: Option<&str>,
        key: &str,
    ) -> Result<Routed, ConvertError> {
        let endpoints = &def.endpoints;
        // `re.endpoint(key)`
        let resolve = |name: Option<&str>| -> Option<u8> {
            match name {
                Some(n) if n.parse::<u8>().is_ok() => {
                    let id = n.parse::<u8>().ok()?;
                    device.ep_list.contains(&id).then_some(id)
                }
                Some(n) => endpoints
                    .id_of(Some(device), n)
                    .filter(|id| device.ep_list.contains(id)),
                None => endpoints
                    .id_of(Some(device), "default")
                    .filter(|id| device.ep_list.contains(id))
                    .or_else(|| device.first_endpoint()),
            }
        };
        let mut endpoint_name = topic_endpoint.map(String::from);
        let mut target = resolve(topic_endpoint)
            .ok_or_else(|| ConvertError::NoEndpoint(topic_endpoint.unwrap_or("default").into()))?;
        let mut key = key.to_string();
        // `^(.*?)_(<endpoint names>)$`
        let names = endpoints.names(Some(device));
        let matched = key.match_indices('_').find_map(|(i, _)| {
            let suffix = &key[i + 1..];
            names.iter().any(|n| n == suffix).then_some(i)
        });
        let mut addressed = topic_endpoint.is_some();
        if let Some(i) = matched {
            let name = key[i + 1..].to_string();
            key.truncate(i);
            target = resolve(Some(&name)).ok_or_else(|| ConvertError::NoEndpoint(name.clone()))?;
            endpoint_name = Some(name);
            addressed = true;
        }
        // a numeric endpoint is published with its name when it has one
        if let Some(n) = &endpoint_name
            && n.parse::<f64>().is_ok()
            && let Some(name) = endpoints.name_of(Some(device), target)
            && name != "default"
        {
            endpoint_name = Some(name);
        }
        let converter = self.find_converter_on(def, &key, endpoint_name.as_deref());
        Ok(Routed {
            key,
            endpoint_name,
            endpoint: addressed.then_some(target),
            target,
            converter,
        })
    }

    /// zigbee2mqtt strips the endpoint name from the keys of `meta.message`.
    pub fn strip_endpoint(message: &Payload, endpoint_name: Option<&str>) -> Payload {
        let Some(name) = endpoint_name else {
            return message.clone();
        };
        let mut out = message.clone();
        for (k, v) in message {
            if k.ends_with(name) {
                out.remove(k);
                let base = k
                    .get(..k.len().saturating_sub(name.len() + 1))
                    .unwrap_or_default();
                out.insert(base.to_string(), v.clone());
            }
        }
        out
    }

    /// Runs `convertSet` of converter `index`.
    pub fn run_set(
        &self,
        def: &Definition,
        index: usize,
        key: &str,
        value: &Json,
        set: &SetMeta,
    ) -> Result<SetResult, ConvertError> {
        let mut result = match def.to_zigbee.get(index).and_then(|t| t.set.as_ref()) {
            Some(SetImpl::Native(f)) => f(key, value, set),
            Some(SetImpl::Script(s)) => script::call_set(&self.engine, s, key, value, set),
            None => return Err(ConvertError::NoConvert(Verb::Set)),
        }?;
        if set.definition_flag(|f| f.disable_default_response) {
            for a in &mut result.actions {
                match a {
                    Action::Zcl(crate::ZclAction::Command(c)) => c.disable_default_response = true,
                    Action::ExpectStatus { command, .. } => {
                        command.disable_default_response = true;
                    }
                    _ => {}
                }
            }
        }
        Ok(result)
    }

    /// Finds the `toZigbee` converter handling `key` and runs its `convertSet`.
    #[cfg_attr(not(test), allow(dead_code))]
    /// A single key `/set` (the message is `{key: value}` unless `meta.message` has the key).
    pub fn convert_set(
        &self,
        def: &Definition,
        key: &str,
        value: &Json,
        set: &SetMeta,
    ) -> Result<SetResult, ConvertError> {
        let index = self
            .find_converter_on(def, key, set.endpoint_name)
            .ok_or(ConvertError::NoConverter)?;
        if set.message.contains_key(key) {
            return self.run_set(def, index, key, value, set);
        }
        let message = Payload::from_iter([(key.to_string(), value.clone())]);
        self.run_set(def, index, key, value, &set.with_message(&message))
    }

    pub fn convert_get(
        &self,
        def: &Definition,
        key: &str,
        set: &SetMeta,
    ) -> Result<Vec<Action>, ConvertError> {
        let index = self
            .find_converter_on(def, key, set.endpoint_name)
            .ok_or(ConvertError::NoConverter)?;
        Ok(match def.to_zigbee[index].get.as_ref() {
            Some(GetImpl::Native(f)) => f(key, set),
            Some(GetImpl::Script(s)) => script::call_get(&self.engine, s, key, set),
            None => return Err(ConvertError::NoConvert(Verb::Get)),
        }?)
    }
}

/// Port of `postProcessConvertedFromZigbeeMessage` (calibration and precision rounding).
fn post_process(def: &Definition, payload: &mut Payload, meta: &Meta) {
    let options = meta.options;
    // `definition.exposes(device, options)`
    let dynamic;
    let exposes = if def.dynamic_exposes.is_empty() {
        &def.exposes
    } else {
        dynamic = def.exposes_for_with(Some(meta.device), meta.options);
        &dynamic
    };
    for (key, value) in payload.iter_mut() {
        let Some(number) = value.as_f64() else {
            continue;
        };
        let Some(expose) = exposes.iter().find(|e| e.property.as_deref() == Some(key)) else {
            continue;
        };
        let Some(name) = expose.name.as_deref() else {
            continue;
        };
        if exposes::default_precision(name).is_none() {
            continue;
        }
        match crate::utils::calibrate_and_precision_round(number, options, name) {
            Ok(v) => *value = number_json(v),
            Err(e) => tracing::error!("Failed to apply calibration to '{name}': {e:#}"),
        }
    }
}
