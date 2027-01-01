//! herdsman-converters' generic `toZigbee` converters, which `prepareDefinition` puts ahead of
//! every definition's own: the scene converters ([`super::scenes`]), then `read`, `write`,
//! `command`, `reset` and `zclcommand` (the Dev console of the web UI and scripts sending raw
//! ZCL through `<device>/set`).

use anyhow::{Result, anyhow, bail};
use serde_json::{Map, Value as Json};

use crate::utils::assert_object;
use crate::{
    Action, CommandKey, Fields, Meta, Payload, SetResult, ToZigbee, ZclAction, ZclCommand,
    ZclOptions,
};
use protocol::zcl::specific::gen_basic;
use protocol::zcl::{Clusters, status_name};

/// `Zcl.Status.UNSUPPORTED_CLUSTER`
const UNSUPPORTED_CLUSTER: u8 = 0xc3;

/// The generic converters, in herdsman's order.
pub fn generic_to_zigbee() -> Vec<ToZigbee> {
    let mut converters = super::scenes::scene_to_zigbee();
    converters.extend([
        set_only("read", read),
        // these three send with `utils.getOptions(meta.mapped, entity)`
        set_only("write", write).with_meta_options(),
        set_only("command", command).with_meta_options(),
        set_only("reset", factory_reset).with_meta_options(),
        set_only("zclcommand", zcl_command),
    ]);
    converters
}

type Convert = fn(&Json, &Meta) -> Result<Vec<Action>>;

fn set_only(key: &'static str, convert: Convert) -> ToZigbee {
    ToZigbee::new([key]).on_set(move |_, value, set| {
        // `utils.assertObject(value, key)`; `reset` takes any value
        if key != "reset" {
            assert_object(value, Some(key))?;
        }
        Ok(SetResult {
            actions: convert(value, &set.meta)?,
            state: Payload::new(),
        })
    })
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
/// `manufacturerCode`, `disableResponse`, `disableDefaultResponse` and `timeout`.
struct Options {
    manufacturer_code: Option<u16>,
    disable_response: bool,
    disable_default_response: bool,
    timeout_ms: Option<u32>,
}

impl Options {
    fn of(value: &Json) -> Self {
        let options = value.get("options");
        let get = |k: &str| options.and_then(|o| o.get(k));
        Self {
            manufacturer_code: get("manufacturerCode")
                .and_then(Json::as_u64)
                .and_then(|c| u16::try_from(c).ok()),
            disable_response: get("disableResponse")
                .and_then(Json::as_bool)
                .unwrap_or(false),
            disable_default_response: get("disableDefaultResponse")
                .and_then(Json::as_bool)
                .unwrap_or(false),
            timeout_ms: get("timeout")
                .and_then(Json::as_u64)
                .and_then(|t| u32::try_from(t).ok()),
        }
    }

    fn apply(&self, action: ZclAction) -> Action {
        let action = action
            .manufacturer(self.manufacturer_code)
            .disable_response(self.disable_response)
            .disable_default_response(self.disable_default_response);
        match self.timeout_ms {
            Some(timeout_ms) => Action::WithOptions {
                options: ZclOptions {
                    timeout_ms: Some(timeout_ms),
                    ..ZclOptions::default()
                },
                action: Box::new(action),
            },
            None => action.into(),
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
            let typed = v.get_u64("type").filter(|_| v.get("value").is_some());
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
    Ok(vec![
        Options::of(value).apply(ZclAction::write(cluster, attributes)),
    ])
}

/// A cluster specific command with its parameters from `payload`, encoded when it is sent (the
/// cluster and the command may be a custom cluster's: herdsman's `entity.command(cluster,
/// command, payload)` resolves them with the device's custom clusters).
fn specific_command(value: &Json, options: &Options) -> Result<Action> {
    let cluster = match value.get("cluster") {
        Some(Json::String(name)) => name.clone(),
        Some(Json::Number(id)) => id.to_string(),
        _ => cluster_key(value)?,
    };
    let command = value.get("command").map_or_else(
        // herdsman's `${cluster.name}:${undefined}` in its error
        || CommandKey::Name("undefined".into()),
        CommandKey::of_json,
    );
    let params = match value.get("payload") {
        None | Some(Json::Null) => Map::new(),
        Some(p) => assert_object(p, Some("payload"))?.clone(),
    };
    let command = ZclAction::Command(ZclCommand::named(cluster, command, params));
    Ok(options.apply(command))
}

/// `tz.command`: `{cluster, command, payload?}`; the message's `options` are not used.
fn command(value: &Json, _: &Meta) -> Result<Vec<Action>> {
    let options = Options {
        manufacturer_code: None,
        disable_response: false,
        disable_default_response: false,
        timeout_ms: None,
    };
    Ok(vec![specific_command(value, &options)?])
}

/// `tz.zcl_command`: `{cluster, command, payload?, options?}`, a cluster specific command
/// (`frametype` 1, the default).
fn zcl_command(value: &Json, _: &Meta) -> Result<Vec<Action>> {
    if value.get_u64("frametype").is_some_and(|t| t != 1) {
        bail!("zclcommand: only cluster specific commands (frametype 1) are supported");
    }
    Ok(vec![specific_command(value, &Options::of(value))?])
}

/// `tz.factory_reset`: genBasic `resetFactDefault`.
fn factory_reset(_: &Json, _: &Meta) -> Result<Vec<Action>> {
    Ok(vec![super::cluster_command(gen_basic::ResetFactDefault)])
}
