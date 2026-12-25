//! zigbee2mqtt `publish.ts`: a key of a device's `/set` / `/get` routed to its endpoint and
//! converter, and the converter run as zigbee2mqtt runs it.

use serde_json::Value as Json;

use super::{ConvertError, Registry, Verb};
use crate::definition::Definition;
use crate::{ConvertTarget, Meta, Payload, Routed, SetResult};
use model::database::DeviceRecord;

impl Registry {
    /// zigbee2mqtt `publish.ts` for a group: the index of the first `toZigbee` converter of a
    /// member's definition that lists `key` as it is. A group has no endpoint names (`state_l1`
    /// is not `state` of `l1`), and a converter limited to some endpoints (`m.onOff({endpointNames})`
    /// of a multi-gang switch) takes the group's key too.
    pub fn find_converter_for_group(&self, def: &Definition, key: &str) -> Option<usize> {
        def.to_zigbee.iter().position(|t| t.handles_in_group(key))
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

    /// zigbee2mqtt `publish.ts` for one key of a device's `/set` or `/get`, once [routed](Self::route):
    /// the converter gets `meta.message` without the endpoint name, `meta.endpoint_name` and the
    /// routed endpoint (`localTarget`), and its requests go to the addressed endpoint unless they
    /// name one. `value` is the key's (`""` for a `/get`); a `/get` gives no state.
    pub fn convert_routed(
        &self,
        def: &Definition,
        routed: &Routed,
        verb: Verb,
        value: &Json,
        message: &Payload,
        meta: Meta,
    ) -> Result<SetResult, ConvertError> {
        let index = routed.converter.ok_or(ConvertError::NoConverter)?;
        let message = Self::strip_endpoint(message, routed.endpoint_name.as_deref());
        let set = meta
            .for_set(&message)
            .with_endpoint(routed.endpoint_name.as_deref())
            .with_target(ConvertTarget::Endpoint(Some(routed.target)));
        let mut result = match verb {
            Verb::Set => self.run_set(def, index, &routed.key, value, &set)?,
            Verb::Get => SetResult {
                actions: self.run_get(def, index, &routed.key, &set)?,
                ..SetResult::default()
            },
        };
        if let Some(endpoint) = routed.endpoint {
            result.actions = (result.actions.into_iter())
                .map(|a| a.with_default_endpoint(endpoint))
                .collect();
        }
        Ok(result)
    }
}
