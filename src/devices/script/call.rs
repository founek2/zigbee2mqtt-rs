//! Calling script converters (`fromZigbee` / `toZigbee` closures).

use anyhow::{Result, anyhow, bail};
use rhai::{Dynamic, Engine, ImmutableString, Map};
use serde_json::Value as Json;

use super::convert::{cast_all, to_dyn, to_json};
use crate::devices::{Action, MessageType, Meta, Payload, ScriptFn, SetResult, ZclMessage};

fn meta_dyn(meta: &Meta) -> Dynamic {
    let endpoints: serde_json::Map<String, Json> = meta
        .endpoints
        .resolve(Some(meta.device))
        .into_iter()
        .map(|(n, id)| (n, Json::from(id)))
        .collect();
    to_dyn(&serde_json::json!({
        "model": meta.model,
        "options": meta.options,
        "state": meta.state,
        "message": meta.message,
        "endpoint_name": meta.endpoint_name,
        "endpoints": endpoints,
        "endpoints_defined": meta.endpoints.is_defined(),
        "multi_endpoint": meta.endpoints.multi_endpoint,
        "multi_endpoint_skip": meta.endpoints.skip,
        "device": {
            "ieee_address": meta.device.ieee_addr,
            "model_id": meta.device.model_id,
            "manufacturer_name": meta.device.manuf_name,
        },
    }))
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

fn call(engine: &Engine, f: &ScriptFn, args: Vec<Dynamic>) -> Result<Dynamic> {
    f.ptr
        .call::<Dynamic>(engine, &f.ast, args)
        .map_err(|e| anyhow!("{e}"))
}

pub fn call_fz(
    engine: &Engine,
    f: &ScriptFn,
    msg: &ZclMessage,
    meta: &Meta,
) -> Result<Option<Payload>> {
    let out = call(engine, f, vec![msg_dyn(msg, meta), meta_dyn(meta)])?;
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
    meta: &Meta,
) -> Result<SetResult> {
    let out = call(
        engine,
        f,
        vec![
            ImmutableString::from(key).into(),
            to_dyn(value),
            meta_dyn(meta),
        ],
    )?;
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

pub fn call_get(engine: &Engine, f: &ScriptFn, key: &str, meta: &Meta) -> Result<Vec<Action>> {
    actions(call(
        engine,
        f,
        vec![ImmutableString::from(key).into(), meta_dyn(meta)],
    )?)
}

/// A script responder: `|msg, meta|` returning an action, actions or `()`.
pub fn call_respond(
    engine: &Engine,
    f: &ScriptFn,
    msg: &ZclMessage,
    meta: &Meta,
) -> Result<Vec<Action>> {
    actions(call(engine, f, vec![msg_dyn(msg, meta), meta_dyn(meta)])?)
}
