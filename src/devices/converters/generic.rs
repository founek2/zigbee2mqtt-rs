//! herdsman-converters' generic `toZigbee` converters, which `prepareDefinition` puts ahead of
//! every definition's own: the scene converters ([`super::scenes`]), then `read`, `write`,
//! `command`, `reset` and `zclcommand` (the Dev console of the web UI and scripts sending raw
//! ZCL through `<device>/set`).

use std::sync::Arc;

use anyhow::{Result, anyhow, bail};
use serde_json::Value as Json;

use crate::devices::utils::assert_object;
use crate::devices::{
    Action, DefinitionFlags, Meta, Payload, SetImpl, SetResult, ToZigbee, ZclAction,
};
use crate::protocol::zcl::specific::gen_basic;
use crate::protocol::zcl::{Clusters, encode_command, status_name};

/// `Zcl.Status.UNSUPPORTED_CLUSTER`
const UNSUPPORTED_CLUSTER: u8 = 0xc3;

/// The generic converters, in herdsman's order; `flags` is the definition's meta.
pub fn generic_to_zigbee(flags: DefinitionFlags) -> Vec<ToZigbee> {
    let mut converters = super::scenes::scene_to_zigbee(flags);
    converters.extend([
        set_only("read", read),
        set_only("write", write),
        set_only("command", command),
        set_only("reset", factory_reset),
        set_only("zclcommand", zcl_command),
    ]);
    converters
}

type Convert = fn(&Json, &Meta) -> Result<Vec<Action>>;

fn set_only(key: &'static str, convert: Convert) -> ToZigbee {
    ToZigbee {
        keys: vec![key.into()],
        set: Some(SetImpl::Native(Arc::new(move |_, value, set| {
            // `utils.assertObject(value, key)`; `reset` takes any value
            if key != "reset" {
                assert_object(value, Some(key))?;
            }
            Ok(SetResult {
                actions: convert(value, &set.meta)?,
                state: Payload::new(),
            })
        }))),
        ..ToZigbee::default()
    }
}

/// A cluster given by name or ID, as text for [`ZclAction`]s.
fn cluster_key(value: &Json) -> Result<String> {
    match value.get("cluster") {
        Some(Json::String(name)) => {
            if Clusters::default().resolve_cluster(name).is_none() {
                bail!("Status '{}' {name}", status_name(UNSUPPORTED_CLUSTER));
            }
            Ok(name.clone())
        }
        Some(Json::Number(id)) => Ok(id.to_string()),
        other => bail!(
            "Status '{}' {}",
            status_name(UNSUPPORTED_CLUSTER),
            other.map_or_else(|| "undefined".into(), Json::to_string)
        ),
    }
}

/// The herdsman request options a converter takes from the message (`options`):
/// `manufacturerCode` and `disableDefaultResponse`.
struct Options {
    manufacturer_code: Option<u16>,
    disable_response: bool,
}

impl Options {
    fn of(value: &Json) -> Self {
        let options = value.get("options");
        let get = |k: &str| options.and_then(|o| o.get(k));
        Self {
            manufacturer_code: get("manufacturerCode")
                .and_then(Json::as_u64)
                .and_then(|c| u16::try_from(c).ok()),
            disable_response: get("disableDefaultResponse")
                .and_then(Json::as_bool)
                .unwrap_or(false),
        }
    }
}

fn name_or_id(value: &Json) -> Option<String> {
    match value {
        Json::String(s) => Some(s.clone()),
        Json::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

/// `tz.read`: `{cluster, attributes, options?, state_property?}`.
fn read(value: &Json, _: &Meta) -> Result<Vec<Action>> {
    let cluster = cluster_key(value)?;
    let attributes: Vec<String> = value
        .get("attributes")
        .and_then(Json::as_array)
        .ok_or_else(|| anyhow!("attributes is not an array"))?
        .iter()
        .filter_map(name_or_id)
        .collect();
    let options = Options::of(value);
    let read = ZclAction::read(cluster, attributes).manufacturer(options.manufacturer_code);
    Ok(vec![Action::ReadResult {
        action: Box::new(read),
        state_property: value
            .get("state_property")
            .filter(|p| !p.is_null())
            .and_then(name_or_id),
    }])
}

/// `tz.write`: `{cluster, payload: {attribute: value | {value, type}}, options?}`.
fn write(value: &Json, _: &Meta) -> Result<Vec<Action>> {
    let cluster = cluster_key(value)?;
    let payload = assert_object(value.get("payload").unwrap_or(&Json::Null), Some("payload"))?;
    let attributes = payload
        .iter()
        .map(|(attribute, v)| {
            // an attribute unknown to herdsman, by ID: `{value, type}`
            let typed = v
                .get("type")
                .and_then(Json::as_u64)
                .filter(|_| v.get("value").is_some());
            match typed {
                Some(t) => Ok((
                    attribute.clone(),
                    Some(u8::try_from(t)?),
                    v["value"].clone(),
                )),
                None => Ok((attribute.clone(), None, v.clone())),
            }
        })
        .collect::<Result<Vec<_>>>()?;
    let options = Options::of(value);
    let write = ZclAction::write(cluster, attributes)
        .manufacturer(options.manufacturer_code)
        .disable_response(options.disable_response);
    Ok(vec![write.into()])
}

/// A cluster specific command with its parameters encoded from `payload`.
fn specific_command(value: &Json, options: &Options) -> Result<Action> {
    let cluster = cluster_key(value)?;
    let command = value.get("command").cloned().unwrap_or(Json::Null);
    let payload = match value.get("payload") {
        None | Some(Json::Null) => Json::Null,
        Some(p) => Json::Object(assert_object(p, Some("payload"))?.clone()),
    };
    let (_, id, payload) = encode_command(&cluster, command, &payload)?;
    Ok(ZclAction::command(cluster, id, payload)
        .manufacturer(options.manufacturer_code)
        .disable_response(options.disable_response)
        .into())
}

/// `tz.command`: `{cluster, command, payload?}`; the message's `options` are not used.
fn command(value: &Json, _: &Meta) -> Result<Vec<Action>> {
    let options = Options {
        manufacturer_code: None,
        disable_response: false,
    };
    Ok(vec![specific_command(value, &options)?])
}

/// `tz.zcl_command`: `{cluster, command, payload?, options?}`, a cluster specific command
/// (`frametype` 1, the default).
fn zcl_command(value: &Json, _: &Meta) -> Result<Vec<Action>> {
    if value
        .get("frametype")
        .and_then(Json::as_u64)
        .is_some_and(|t| t != 1)
    {
        bail!("zclcommand: only cluster specific commands (frametype 1) are supported");
    }
    Ok(vec![specific_command(value, &Options::of(value))?])
}

/// `tz.factory_reset`: genBasic `resetFactDefault`.
fn factory_reset(_: &Json, _: &Meta) -> Result<Vec<Action>> {
    Ok(vec![super::cluster_command(gen_basic::ResetFactDefault)])
}
