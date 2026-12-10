//! Device `set` / `get` (zigbee2mqtt `publish.ts`): the definition's converters build the
//! actions, the core executes them, the optimistic state is published.

use std::sync::Arc;

use serde_json::{Map, Value as Json};

use super::App;
use devices::{Action, ConvertError, ConvertTarget, Definition, Fields, Payload, Registry, Routed};
use model::database::DeviceRecord;
use protocol::types::{Ieee, OnOff};
use zigbee::{CoreError, CoreResult, KeyError};

impl App {
    /// zigbee2mqtt `publish.ts` for `/set`: the whole message is given to the converters as
    /// `meta.message`, state / brightness go first (last when turning off), a converter handling
    /// several keys (e.g. `light_onoff_brightness`) runs once per endpoint, failures of one key
    /// are reported without stopping the others and the optimistic state is published once at
    /// the end.
    ///
    /// `endpoint` is the one of `<device>/<endpoint>/set`. A key with an endpoint name
    /// (`state_l1`) is sent to that endpoint, and the optimistic state gets the endpoint name back.
    pub async fn set_on(
        &self,
        ieee: Ieee,
        endpoint: Option<&str>,
        values: Map<String, Json>,
    ) -> CoreResult<()> {
        let z = &self.zigbee;
        let dev = z.device_snapshot(ieee)?;
        let def = z.definition_for(&dev).ok_or(CoreError::Unsupported(ieee))?;
        // zigbee2mqtt: `Device '<name>' has no endpoint '<endpoint>'`
        z.registry().route(&def, &dev, endpoint, "")?;
        let cx = self.converter_context(ieee);
        let off = values.get_on_off("state") == Some(OnOff::Off);
        let is_state = |k: &str| ["state", "brightness", "brightness_percent"].contains(&k);
        let mut entries: Vec<(&String, &Json)> = values.iter().collect();
        entries.sort_by_key(|(k, _)| is_state(k) == off);
        // (endpoint, converter) already used
        let mut used: Vec<(u8, usize)> = vec![];
        let mut to_publish = Payload::new();
        let mut errors = vec![];
        for (raw_key, value) in entries {
            let routed = match z.registry().route(&def, &dev, endpoint, raw_key) {
                Ok(r) => r,
                Err(e) => {
                    errors.push(KeyError::new(raw_key, value, e));
                    continue;
                }
            };
            let key = routed.key.as_str();
            let Some(index) = routed.converter else {
                errors.push(KeyError::new(key, value, ConvertError::NoConverter));
                continue;
            };
            if used.contains(&(routed.target, index)) {
                continue;
            }
            used.push((routed.target, index));
            let message = Registry::strip_endpoint(&values, routed.endpoint_name.as_deref());
            let meta = cx
                .meta(&def, &dev)
                .for_set(&message)
                .with_endpoint(routed.endpoint_name.as_deref())
                .with_target(ConvertTarget::Endpoint(Some(routed.target)));
            let result = match z.registry().run_set(&def, index, key, value, &meta) {
                Ok(r) => r,
                Err(e) => {
                    errors.push(KeyError::new(key, value, e));
                    continue;
                }
            };
            // the converter's state, then what its continuations returned
            let mut state = result.state;
            let mut failed = false;
            for action in result.actions {
                let action = match routed.endpoint {
                    Some(ep) => action.with_default_endpoint(ep),
                    None => action,
                };
                match z.execute(ieee, &action).await {
                    Ok(continued) => state.extend(continued),
                    Err(e) => {
                        errors.push(KeyError::new(key, value, anyhow::Error::from(e)));
                        failed = true;
                        break;
                    }
                }
            }
            if !failed && cx.options.options().get_bool("optimistic").unwrap_or(true) {
                match &routed.endpoint_name {
                    Some(name) => to_publish
                        .extend(state.into_iter().map(|(k, v)| (format!("{k}_{name}"), v))),
                    None => to_publish.extend(state),
                }
            }
        }
        if !to_publish.is_empty() {
            self.publish_state(ieee, to_publish);
        }
        KeyError::result(errors)
    }

    /// zigbee2mqtt `publish.ts` for `/get`; `endpoint` is the one of `<device>/<endpoint>/get`
    /// (keys may carry an endpoint name too). Like `set`, a key that fails doesn't stop the
    /// others.
    pub async fn get_on(
        &self,
        ieee: Ieee,
        endpoint: Option<&str>,
        keys: Vec<String>,
    ) -> CoreResult<()> {
        let z = &self.zigbee;
        let dev = z.device_snapshot(ieee)?;
        let def = z.definition_for(&dev).ok_or(CoreError::Unsupported(ieee))?;
        z.registry().route(&def, &dev, endpoint, "")?;
        let empty = Json::String(String::new());
        let message: Payload = keys.iter().map(|k| (k.clone(), empty.clone())).collect();
        let mut used = vec![];
        let mut errors = vec![];
        for key in &keys {
            let routed = match z.registry().route(&def, &dev, endpoint, key) {
                Ok(r) => r,
                Err(e) => {
                    errors.push(KeyError::new(key, &empty, e));
                    continue;
                }
            };
            if let Some(index) = routed.converter {
                if used.contains(&(routed.target, index)) {
                    continue;
                }
                used.push((routed.target, index));
            }
            let message = Registry::strip_endpoint(&message, routed.endpoint_name.as_deref());
            let actions = match self.get_actions_with(&dev, &def, &routed, &message) {
                Ok(a) => a,
                Err(e) => {
                    errors.push(KeyError::new(&routed.key, &empty, e));
                    continue;
                }
            };
            for action in actions {
                if let Err(e) = z.execute(ieee, &action).await {
                    errors.push(KeyError::new(&routed.key, &empty, anyhow::Error::from(e)));
                    break;
                }
            }
        }
        KeyError::result(errors)
    }

    /// `convertGet` of the converter handling `key`: the actions that read it from the device.
    pub fn get_actions(&self, ieee: Ieee, key: &str) -> CoreResult<Vec<Action>> {
        let z = &self.zigbee;
        let dev = z.device_snapshot(ieee)?;
        let def = z.definition_for(&dev).ok_or(CoreError::Unsupported(ieee))?;
        let state = self.state(ieee);
        let routed = z.registry().route(&def, &dev, None, key)?;
        Ok(self.get_actions_with(&dev, &def, &routed, &state)?)
    }

    fn get_actions_with(
        &self,
        dev: &Arc<DeviceRecord>,
        def: &Definition,
        routed: &Routed,
        message: &Payload,
    ) -> Result<Vec<Action>, ConvertError> {
        let cx = self.converter_context(dev.ieee_addr);
        let meta = cx
            .meta(def, dev)
            .for_set(message)
            .with_endpoint(routed.endpoint_name.as_deref());
        let actions = self
            .zigbee
            .registry()
            .convert_get(def, &routed.key, &meta)?;
        Ok(match routed.endpoint {
            Some(ep) => actions
                .into_iter()
                .map(|a| a.with_default_endpoint(ep))
                .collect(),
            None => actions,
        })
    }
}
