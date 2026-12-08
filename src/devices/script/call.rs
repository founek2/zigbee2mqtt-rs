//! Calling script converters (`fromZigbee` / `toZigbee` closures).

use anyhow::{Result, anyhow, bail};
use rhai::{Dynamic, Engine, ImmutableString, Map};
use serde_json::Value as Json;

use super::convert::{cast_all, to_dyn, to_json};
use super::native::{self, Context};
use crate::devices::{
    Action, MessageType, Meta, Payload, PayloadExt, ScriptClosure, ScriptFn, SetMeta, SetResult,
    ZclMessage,
};

/// The `meta` map of a `fromZigbee` converter or responder.
fn meta_dyn(meta: &Meta) -> Dynamic {
    to_dyn(&Json::Object(meta_map(meta)))
}

/// The `meta` map of a `/set` / `/get` converter: also `message` and `endpoint_name`.
fn set_meta_dyn(set: &SetMeta) -> Dynamic {
    let mut map = meta_map(&set.meta);
    map.set("message", Json::Object(set.message.clone()));
    map.set("endpoint_name", set.endpoint_name);
    to_dyn(&Json::Object(map))
}

fn meta_map(meta: &Meta) -> serde_json::Map<String, Json> {
    let endpoints: serde_json::Map<String, Json> = meta
        .endpoints
        .resolve(Some(meta.device))
        .into_iter()
        .map(|(n, id)| (n, Json::from(id)))
        .collect();
    let device = serde_json::json!({
        "ieee_address": meta.device.ieee_addr,
        "model_id": meta.device.model_id,
        "manufacturer_name": meta.device.manuf_name,
        "sw_build_id": meta.device.sw_build_id,
    });
    serde_json::Map::from_iter([
        ("model".into(), Json::from(meta.model)),
        ("options".into(), Json::Object(meta.options.clone())),
        ("state".into(), Json::Object(meta.state.clone())),
        ("endpoints".into(), Json::Object(endpoints)),
        (
            "endpoints_defined".into(),
            meta.endpoints.is_defined().into(),
        ),
        (
            "multi_endpoint".into(),
            meta.endpoints.multi_endpoint.into(),
        ),
        (
            "multi_endpoint_skip".into(),
            meta.endpoints.skip.clone().into(),
        ),
        ("device".into(), device),
        (
            "publish_duplicate_transaction".into(),
            meta.flags.publish_duplicate_transaction.into(),
        ),
    ])
}

fn msg_dyn(msg: &ZclMessage, meta: &Meta) -> Dynamic {
    // herdsman hands `raw` messages to converters with the frame as `msg.data`
    let data = if msg.msg_type == MessageType::Raw {
        serde_json::json!({"raw": msg.raw})
    } else {
        Json::Object(msg.data.clone())
    };
    to_dyn(&serde_json::json!({
        "cluster": msg.cluster,
        "type": msg.msg_type.to_string(),
        "endpoint": msg.endpoint,
        "endpoint_name": meta.endpoint_name_of(msg),
        "data": data,
        "linkquality": msg.linkquality,
        "tsn": msg.tsn,
        "group_id": msg.group_id,
    }))
}

/// Calls `f`; `context` is built only when the script calls native converters.
fn call(
    engine: &Engine,
    f: &ScriptFn,
    args: Vec<Dynamic>,
    context: impl FnOnce() -> Context,
) -> Result<Dynamic> {
    native::within(f.calls_native.then(context), || {
        f.ptr.call::<Dynamic>(engine, &f.ast, args)
    })
    .map_err(|e| anyhow!("{e}"))
}

pub fn call_fz(
    engine: &Engine,
    f: &ScriptFn,
    msg: &ZclMessage,
    meta: &Meta,
) -> Result<Option<Payload>> {
    let args = vec![msg_dyn(msg, meta), meta_dyn(meta)];
    let out = call(engine, f, args, || Context::of_message(msg, meta))?;
    if out.is_unit() {
        return Ok(None);
    }
    match to_json(&out) {
        Json::Object(map) => Ok(Some(map)),
        other => bail!("fromZigbee converter must return a map or (), got {other}"),
    }
}

fn actions(d: Dynamic) -> Result<Vec<Action>> {
    if d.is_unit() {
        return Ok(vec![]);
    }
    if let Some(a) = d.clone().try_cast::<Action>() {
        return Ok(vec![a]);
    }
    cast_all(
        d.into_array()
            .map_err(|t| anyhow!("expected array of actions, got {t}"))?,
        "Action",
    )
}

pub fn call_set(
    engine: &Engine,
    f: &ScriptFn,
    key: &str,
    value: &Json,
    set: &SetMeta,
) -> Result<SetResult> {
    let args = vec![
        ImmutableString::from(key).into(),
        to_dyn(value),
        set_meta_dyn(set),
    ];
    let out = call(engine, f, args, || Context::of_set(set))?;
    if let Some(map) = out.clone().try_cast::<Map>() {
        let state = match map.get("state").map(to_json) {
            Some(Json::Object(s)) => s,
            _ => Payload::new(),
        };
        return Ok(SetResult {
            actions: actions(map.get("actions").cloned().unwrap_or(Dynamic::UNIT))?,
            state,
        });
    }
    Ok(SetResult {
        actions: actions(out)?,
        state: Payload::new(),
    })
}

pub fn call_get(engine: &Engine, f: &ScriptFn, key: &str, set: &SetMeta) -> Result<Vec<Action>> {
    let args = vec![ImmutableString::from(key).into(), set_meta_dyn(set)];
    actions(call(engine, f, args, || Context::of_set(set))?)
}

/// A script responder: `|msg, meta|` returning an action, actions or `()`.
pub fn call_respond(
    engine: &Engine,
    f: &ScriptFn,
    msg: &ZclMessage,
    meta: &Meta,
) -> Result<Vec<Action>> {
    let args = vec![msg_dyn(msg, meta), meta_dyn(meta)];
    actions(call(engine, f, args, || Context::of_message(msg, meta))?)
}

impl ScriptClosure {
    /// Calls `|value, meta|` (a Tuya value converter side); `()`, JavaScript's `undefined`, is
    /// `None`. Native converters can't be called from it: there is no message or entity.
    pub fn call_value(&self, value: &Json, meta: &Meta) -> Result<Option<Json>> {
        let env = self
            .env
            .get()
            .ok_or_else(|| anyhow!("a script closure was called while its script loads"))?;
        let out = self
            .ptr
            .call::<Dynamic>(&env.engine, &env.ast, (to_dyn(value), meta_dyn(meta)))
            .map_err(|e| anyhow!("{e}"))?;
        Ok((!out.is_unit()).then(|| to_json(&out)))
    }
}
