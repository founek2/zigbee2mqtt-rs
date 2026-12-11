//! Calling script converters (`fromZigbee` / `toZigbee` closures).

use std::cell::RefCell;
use std::sync::{Arc, OnceLock};

use anyhow::{Result, anyhow, bail};
use rhai::{AST, Dynamic, Engine, FnPtr, ImmutableString, Map};
use serde_json::Value as Json;

use super::convert::{cast_all, endpoint_map, to_dyn, to_json};
use super::native::{self, Context};
use crate::exposes::Expose;
use crate::{
    Action, MessageType, Meta, Payload, PayloadExt, ScriptClosure, ScriptEnv, ScriptFn, SetMeta,
    SetResult, ZclMessage,
};
use model::database::DeviceRecord;

/// The `device` map of scripts (`meta.device`, the `device` of an exposes function): herdsman's
/// device fields; `None` is herdsman's dummy device (`{isDummyDevice: true}`, every other field
/// `undefined`), which `bridge/definitions` documents.
fn device_json(device: Option<&DeviceRecord>) -> Json {
    let Some(d) = device else {
        return serde_json::json!({"is_dummy_device": true});
    };
    serde_json::json!({
        "ieee_address": d.ieee_addr,
        "type": d.device_type,
        "model_id": d.model_id,
        "manufacturer_name": d.manuf_name,
        "manufacturer_id": d.manuf_id,
        "power_source": d.power_source,
        "app_version": d.app_version,
        "stack_version": d.stack_version,
        "hw_version": d.hw_version,
        "zcl_version": d.zcl_version,
        "date_code": d.date_code,
        "sw_build_id": d.sw_build_id,
        "endpoints": d.ep_list.iter().map(|&id| {
            let ep = d.endpoint(id);
            serde_json::json!({
                "id": id,
                "profile_id": ep.and_then(|e| e.prof_id),
                "device_id": ep.and_then(|e| e.dev_id),
                "input_clusters": ep.map(|e| e.in_cluster_list.as_slice()).unwrap_or_default(),
                "output_clusters": ep.map(|e| e.out_cluster_list.as_slice()).unwrap_or_default(),
            })
        }).collect::<Vec<_>>(),
    })
}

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
    let device = device_json(Some(meta.device));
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

thread_local! {
    /// The engine and script of the converters running on this thread, innermost last: a
    /// closure the script hands to native code (`zcl::read_then`) is called with them later.
    static RUNNING: RefCell<Vec<(Arc<Engine>, Arc<AST>)>> = const { RefCell::new(Vec::new()) };
}

/// Pops [`RUNNING`] when the call ends, also by a panic.
struct Running;

impl Drop for Running {
    fn drop(&mut self) {
        RUNNING.with_borrow_mut(Vec::pop);
    }
}

/// Runs `f` with `engine` / `ast` as the running script.
fn running<T>(engine: &Arc<Engine>, ast: &Arc<AST>, f: impl FnOnce() -> T) -> T {
    RUNNING.with_borrow_mut(|r| r.push((engine.clone(), ast.clone())));
    let _running = Running;
    f()
}

/// A closure of the running converter (or, while a script loads, of that script), for native
/// code to call later.
pub(super) fn closure_of(ptr: FnPtr) -> Result<ScriptClosure, String> {
    match RUNNING.with_borrow(|r| r.last().cloned()) {
        Some((engine, ast)) => Ok(ScriptClosure {
            ptr,
            env: Arc::new(OnceLock::from(ScriptEnv { engine, ast })),
        }),
        None => super::load::closure(ptr),
    }
}

/// Calls `f`; `context` is built only when the script calls native converters.
fn call(
    engine: &Arc<Engine>,
    f: &ScriptFn,
    args: Vec<Dynamic>,
    context: impl FnOnce() -> Context,
) -> Result<Dynamic> {
    running(engine, &f.ast, || {
        native::within(f.calls_native.then(context), || {
            f.ptr.call::<Dynamic>(engine, &f.ast, args)
        })
    })
    .map_err(|e| anyhow!("{e}"))
}

pub fn call_fz(
    engine: &Arc<Engine>,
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
    engine: &Arc<Engine>,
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
    set_result(call(engine, f, args, || Context::of_set(set))?)
}

/// What a `/set` converter or a continuation returns: `#{ actions, state }`, actions or `()`.
fn set_result(out: Dynamic) -> Result<SetResult> {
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

pub fn call_get(
    engine: &Arc<Engine>,
    f: &ScriptFn,
    key: &str,
    set: &SetMeta,
) -> Result<Vec<Action>> {
    let args = vec![ImmutableString::from(key).into(), set_meta_dyn(set)];
    actions(call(engine, f, args, || Context::of_set(set))?)
}

/// A script responder: `|msg, meta|` returning an action, actions or `()`.
pub fn call_respond(
    engine: &Arc<Engine>,
    f: &ScriptFn,
    msg: &ZclMessage,
    meta: &Meta,
) -> Result<Vec<Action>> {
    let args = vec![msg_dyn(msg, meta), meta_dyn(meta)];
    actions(call(engine, f, args, || Context::of_message(msg, meta))?)
}

impl ScriptClosure {
    /// Calls `|msg, attribute|` (`m.actionEnumLookup`'s `parse`): the value looked up.
    pub fn call_parse(&self, msg: &ZclMessage, meta: &Meta, attribute: &str) -> Result<Json> {
        let out = self.call(vec![
            msg_dyn(msg, meta),
            Dynamic::from(attribute.to_string()),
        ])?;
        Ok(to_json(&out))
    }

    /// Calls `|value, meta|` (a Tuya value converter side); `()`, JavaScript's `undefined`, is
    /// `None`. Native converters can't be called from it: there is no message or entity.
    pub fn call_value(&self, value: &Json, meta: &Meta) -> Result<Option<Json>> {
        let out = self.call(vec![to_dyn(value), meta_dyn(meta)])?;
        Ok((!out.is_unit()).then(|| to_json(&out)))
    }

    /// Calls an exposes function, `|device, options|`, which returns a list of exposes.
    pub fn call_exposes(
        &self,
        device: Option<&DeviceRecord>,
        options: &Payload,
    ) -> Result<Vec<Expose>> {
        let args = vec![
            to_dyn(&device_json(device)),
            to_dyn(&Json::Object(options.clone())),
        ];
        let out = self.call(args)?;
        let list = out
            .into_array()
            .map_err(|t| anyhow!("an exposes function must return an array, got {t}"))?;
        cast_all(list, "Expose")
    }

    /// Calls an endpoint function, `|device|`, which returns the names of the device's endpoints
    /// (`#{ name: id }`, or `[[name, id], ..]` to keep their order).
    pub fn call_endpoints(&self, device: &DeviceRecord) -> Result<Vec<(String, u8)>> {
        let out = self.call(vec![to_dyn(&device_json(Some(device)))])?;
        endpoint_map(Some(&out)).map_err(|e| anyhow!("{e}"))
    }

    /// Calls the continuation of a `zcl::read_then`, `|values, meta|`, which returns like a
    /// `/set` converter. Native converters can't be called from it either.
    pub fn call_then(&self, values: &Payload, meta: &Meta) -> Result<SetResult> {
        let values = to_dyn(&Json::Object(values.clone()));
        set_result(self.call(vec![values, meta_dyn(meta)])?)
    }

    fn call(&self, args: Vec<Dynamic>) -> Result<Dynamic> {
        let env = self
            .env
            .get()
            .ok_or_else(|| anyhow!("a script closure was called while its script loads"))?;
        running(&env.engine, &env.ast, || {
            self.ptr.call::<Dynamic>(&env.engine, &env.ast, args)
        })
        .map_err(|e| anyhow!("{e}"))
    }
}
