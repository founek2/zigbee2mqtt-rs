//! The definition registry: finds the definition of a device and runs its converters.

mod error;
mod external;
mod index;
/// The lexer `build.rs` indexes the bundled scripts with (included there by path).
#[cfg(test)]
mod literal;
mod loader;
mod routing;

pub use error::{ConvertError, Verb};
pub use external::{ExternalError, ExternalFile};
pub use index::{Indexed, ScriptRef};
pub use loader::bundled;
pub use loader::{Location, rhai_files};

use parking_lot::Mutex;
use std::collections::HashMap;
use std::sync::Arc;

use anyhow::Result;
use serde_json::Value as Json;

use crate::DeviceEvent;
use crate::DeviceStore;
use crate::FzImpl;
use crate::GetImpl;
use crate::Payload;
use crate::RespondImpl;
use crate::SetImpl;
use crate::SetResult;
use crate::ZclMessage;
use crate::action::Action;
use crate::definition::Definition;
use crate::exposes::{self};
use crate::generate;
use crate::number::number_json;
use crate::script;
use crate::{FromZigbee, MessageType, Meta, SetMeta};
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
    /// The definition sets, in order (a directory is where its scripts' imports are looked up)
    sets: Vec<(loader::LocationBuf, crate::Source)>,
    index: Vec<Indexed>,
    by_model: index::ModelIndex,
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

/// Test registries: every test gets its own registry (and so its own converter store); only
/// the scripts a test uses are compiled.
#[cfg(any(test, feature = "test-support"))]
impl Registry {
    /// The definitions bundled into the binary.
    pub fn bundled_for_tests() -> Self {
        Self::load_dirs(&[(Location::Bundled, crate::Source::Native)])
            .expect("device definitions load")
    }
}

impl Registry {
    /// Index entries listing `model_id` (lower case) as zigbee model or in a fingerprint, else
    /// its normalized form (herdsman `getFromIndex`).
    fn candidates(&self, model_id: &str) -> Vec<usize> {
        let m = model_id.to_lowercase();
        let listed = self.by_model.find(&m);
        if listed.is_empty() {
            return self.by_model.find(index::normalize_model_id(&m));
        }
        listed
    }

    /// The index of the definitions: one entry per definition, in load order.
    pub fn index(&self) -> &[Indexed] {
        &self.index
    }

    /// The model index (`(lower case modelID, index entry)`, sorted).
    #[cfg(test)]
    pub(crate) fn models(&self) -> Vec<(String, u32)> {
        self.by_model.all()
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
        let index = self.find_index(dev)?;
        let def = self.definition(index)?;
        let label = (self.index[index].white_label.iter())
            .position(|fingerprints| fingerprints.iter().any(|f| f.matches(dev)))
            .and_then(|w| Some((w, def.white_label.get(w)?)));
        let Some((w, label)) = label else {
            return Some(def);
        };
        let mut wl = self.white_labels.lock();
        Some(
            wl.entry((index, w))
                .or_insert_with(|| Arc::new(def.with_white_label(label)))
                .clone(),
        )
    }

    /// The position in [`Self::index`] of the definition [`Self::find_device`] picks, without
    /// compiling its script.
    pub(crate) fn find_index(&self, dev: &DeviceRecord) -> Option<usize> {
        // a device without a modelID gets the fingerprints without one, as in herdsman; an empty
        // one is none (`zigbeeModel ? .. : "null"`, `if (device.modelID)`)
        let given = dev.model_id.as_deref().filter(|m| !m.is_empty());
        let model_id = given.unwrap_or(NO_MODEL_ID);
        let candidates = self.candidates(model_id);
        if candidates.is_empty() {
            return None;
        }
        if candidates.len() == 1 && !self.index[candidates[0]].zigbee_model.is_empty() {
            return Some(candidates[0]);
        }
        let mut best: Option<(i64, usize)> = None;
        for &i in &candidates {
            if let Some(p) = self.index[i].fingerprint_priority(dev)
                && best.is_none_or(|(bp, _)| p > bp)
            {
                best = Some((p, i));
            }
        }
        best.map(|(_, i)| i).or_else(|| {
            given?;
            candidates
                .iter()
                .copied()
                .find(|i| self.index[*i].matches_zigbee_model(model_id))
        })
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
        let decoded = def
            .converters_of(msg)
            .filter_map(|fz| decoded_report(fz, msg));
        let mut actions: Vec<Action> = decoded
            .flat_map(|report| self.respond(def, &report, meta))
            .collect();
        let responders = (def.responders.iter())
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
            .map(|action| match action {
                // zigbee2mqtt's `publish` post-processes what a converter publishes
                Action::PublishBefore(mut payload) => {
                    post_process(def, &mut payload, meta);
                    Action::PublishBefore(payload)
                }
                other => other,
            });
        actions.extend(responders);
        actions
    }

    /// The steps of the definition's `onEvent` hooks for `event`, in order: each hook's fixed
    /// actions, then those its script returns (a failing script is logged and gives none).
    pub fn event_actions(&self, def: &Definition, event: DeviceEvent, meta: &Meta) -> Vec<Action> {
        self.hook_actions(def, event, meta, None, def.event_hooks(event))
    }

    /// [`Self::event_actions`] of [`DeviceEvent::OptionsChanged`], for the hooks watching an
    /// option that got another value; scripts read the options as `meta.event_data.from` / `.to`.
    pub fn options_changed_actions(
        &self,
        def: &Definition,
        change: &crate::OptionsChange,
        meta: &Meta,
    ) -> Vec<Action> {
        let event = DeviceEvent::OptionsChanged;
        let changed = change.changed();
        let hooks = def.event_hooks(event).filter(|h| h.watches(&changed));
        self.hook_actions(def, event, meta, Some(&change.data()), hooks)
    }

    fn hook_actions<'a>(
        &self,
        def: &Definition,
        event: DeviceEvent,
        meta: &Meta,
        data: Option<&Json>,
        hooks: impl Iterator<Item = &'a crate::EventHook>,
    ) -> Vec<Action> {
        hooks
            .flat_map(|h| {
                let script = h.script.as_ref().map(|s| {
                    script::call_on_event(&self.engine, s, event, meta, data).unwrap_or_else(|e| {
                        tracing::error!("{}: on_event script failed: {e}", def.model);
                        vec![]
                    })
                });
                h.actions
                    .iter()
                    .cloned()
                    .chain(script.into_iter().flatten())
            })
            .collect()
    }

    /// zigbee2mqtt's call of `meta.overrideHaDiscoveryPayload(payload, entity.options)`: the
    /// definition's hook changes a device's discovery payload in place. On an error the payload
    /// stays as it was.
    pub fn override_ha_discovery(
        &self,
        def: &Definition,
        payload: &mut Payload,
        options: &Payload,
    ) -> Result<()> {
        if let Some(f) = &def.ha_discovery {
            *payload = script::call_ha_discovery(&self.engine, f, payload, options)?;
        }
        Ok(())
    }

    /// Runs all matching `fromZigbee` converters and applies calibration / precision.
    pub fn convert_from_zigbee(&self, def: &Definition, msg: &ZclMessage, meta: &Meta) -> Payload {
        let mut payload = self.run_converters(def, msg, meta);
        post_process(def, &mut payload, meta);
        payload
    }

    fn run_converters(&self, def: &Definition, msg: &ZclMessage, meta: &Meta) -> Payload {
        let mut payload = Payload::new();
        // the message as the converters so far left it
        let mut current = std::borrow::Cow::Borrowed(msg);
        for fz in def.converters_of(msg) {
            let msg = &*current;
            let result = match &fz.convert {
                FzImpl::RemoveAttributes(names) => {
                    let data = &mut current.to_mut().data;
                    names.iter().for_each(|n| _ = data.remove(n));
                    None
                }
                FzImpl::Decode(_) => fz_contained(|| decoded_report(fz, msg))
                    .map(|report| self.run_converters(def, &report, meta)),
                FzImpl::Native(f) => fz_contained(|| f(msg, meta)),
                FzImpl::Script(s) => fz_contained(|| {
                    script::call_fz(&self.engine, s, msg, meta).unwrap_or_else(|e| {
                        let cluster = &msg.cluster;
                        tracing::error!(
                            "{}: fromZigbee script for {cluster} failed: {e}",
                            def.model
                        );
                        None
                    })
                }),
            };
            if let Some(p) = result {
                payload.extend(p);
            }
        }
        payload
    }

    /// Index of the `toZigbee` converter for `key` (zigbee2mqtt: the first one listing it).
    #[cfg(test)]
    pub fn find_converter(&self, def: &Definition, key: &str) -> Option<usize> {
        self.find_converter_on(def, key, None)
    }

    /// Index of the `toZigbee` converter for `key` (zigbee2mqtt: the first one listing it), sent
    /// to the endpoint `endpoint_name` when there is one: converters limited to some endpoints
    /// (`endpoints`) only handle those.
    pub fn find_converter_on(
        &self,
        def: &Definition,
        key: &str,
        endpoint_name: Option<&str>,
    ) -> Option<usize> {
        def.to_zigbee
            .iter()
            .position(|t| t.handles(key, endpoint_name))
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
        let convert = || match def.to_zigbee.get(index).and_then(|t| t.set.as_ref()) {
            Some(SetImpl::Native(f)) => Ok(f(key, value, set)?),
            Some(SetImpl::Script(s)) => Ok(script::call_set(&self.engine, s, key, value, set)?),
            None => Err(ConvertError::NoConvert(Verb::Set)),
        };
        let mut result = tz_contained(convert)?;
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
        if def.to_zigbee.get(index).is_some_and(|t| t.meta_options) {
            result.actions = with_request_timeout(result.actions, set);
        }
        Ok(result)
    }

    /// Finds the `toZigbee` converter handling `key` and runs its `convertSet`.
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

    /// Finds the `toZigbee` converter handling `key` and runs its `convertGet`.
    pub fn convert_get(
        &self,
        def: &Definition,
        key: &str,
        set: &SetMeta,
    ) -> Result<Vec<Action>, ConvertError> {
        let index = self
            .find_converter_on(def, key, set.endpoint_name)
            .ok_or(ConvertError::NoConverter)?;
        self.run_get(def, index, key, set)
    }

    /// Runs `convertGet` of converter `index`.
    pub fn run_get(
        &self,
        def: &Definition,
        index: usize,
        key: &str,
        set: &SetMeta,
    ) -> Result<Vec<Action>, ConvertError> {
        let convert = || match def.to_zigbee.get(index).and_then(|t| t.get.as_ref()) {
            Some(GetImpl::Native(f)) => Ok(f(key, set)?),
            Some(GetImpl::Script(s)) => Ok(script::call_get(&self.engine, s, key, set)?),
            None => Err(ConvertError::NoConvert(Verb::Get)),
        };
        let actions = tz_contained(convert)?;
        Ok(
            match def.to_zigbee.get(index).is_some_and(|t| t.meta_options) {
                true => with_request_timeout(actions, set),
                false => actions,
            },
        )
    }
}

/// The definition's `meta.timeout` on the ZCL requests of a converter calling herdsman's
/// `utils.getOptions` ([`ToZigbee::meta_options`]) that give none themselves (the options of a
/// `write` request win, herdsman's `Object.assign(options, value.options)`).
fn with_request_timeout(actions: Vec<Action>, set: &SetMeta) -> Vec<Action> {
    let Some(timeout) = set.request_timeout() else {
        return actions;
    };
    let options = |mut options: crate::ZclOptions| {
        options.timeout_ms.get_or_insert(timeout);
        options
    };
    (actions.into_iter())
        .map(|a| match a {
            Action::Zcl(action) => Action::WithOptions {
                options: options(crate::ZclOptions::default()),
                action: Box::new(action),
            },
            Action::WithOptions { options: o, action } => Action::WithOptions {
                options: options(o),
                action,
            },
            other => other,
        })
        .collect()
}

/// A fromZigbee converter's result; a panic is logged as zigbee2mqtt logs a converter's
/// exception (`receive.ts`, its stray `}` included), and the other converters still run.
fn fz_contained<T>(convert: impl FnOnce() -> Option<T>) -> Option<T> {
    model::util::catch_panic(convert).unwrap_or_else(|message| {
        tracing::error!("Exception while calling fromZigbee converter: {message}}}");
        None
    })
}

/// A toZigbee conversion; a panic fails the key with its message, as an exception of
/// `convertSet` / `convertGet` does in zigbee2mqtt (`publish.ts`).
fn tz_contained<T>(convert: impl FnOnce() -> Result<T, ConvertError>) -> Result<T, ConvertError> {
    model::util::catch_panic(convert)
        .unwrap_or_else(|message| Err(ConvertError::Failed(anyhow::anyhow!(message))))
}

/// The attribute report an [`FzImpl::Decode`] converter finds in `msg`.
fn decoded_report(fz: &FromZigbee, msg: &ZclMessage) -> Option<ZclMessage> {
    let FzImpl::Decode(decode) = &fz.convert else {
        return None;
    };
    Some(ZclMessage {
        msg_type: MessageType::AttributeReport,
        data: decode(msg)?,
        ..msg.clone()
    })
}

/// Port of `postProcessConvertedFromZigbeeMessage` (calibration and precision rounding).
fn post_process(def: &Definition, payload: &mut Payload, meta: &Meta) {
    let options = meta.options;
    // `definition.exposes(device, {})`: herdsman passes no options
    let dynamic;
    let exposes = if def.dynamic_exposes.is_empty() {
        &def.exposes
    } else {
        dynamic = def.exposes_for_with(Some(meta.device), &Payload::new());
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
