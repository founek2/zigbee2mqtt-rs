//! Calling script converters (`fromZigbee` / `toZigbee` closures).

use std::cell::RefCell;
use std::sync::{Arc, OnceLock};

use anyhow::{Result, anyhow, bail};
use rhai::{AST, Dynamic, Engine, FnPtr, ImmutableString, Map};
use serde_json::Value as Json;

mod args;

use super::convert::{cast_actions, cast_all, endpoint_map, to_dyn, to_json};
use super::native::{self, Context};
use crate::exposes::Expose;
use crate::{
    Action, DeviceEvent, Meta, Payload, PayloadExt, ScriptClosure, ScriptEnv, ScriptFn, SetMeta,
    SetResult, ZclMessage,
};
pub(super) use args::CACHED_ATTRIBUTES;
use args::{
    device_json, meta_dyn, meta_map, msg_dyn, set_meta_dyn, with_cached_attributes, with_reportings,
};
use model::database::DeviceRecord;
use protocol::types::Ieee;
/// What a Tuya value converter's script `from` returned: the value of its datapoint, and the
/// other state it changed (`tuya::with_state`).
#[derive(Default)]
pub struct ScriptFrom {
    /// `None` for `()`, herdsman's `undefined`
    pub value: Option<Json>,
    pub state: Payload,
}

/// `tuya::with_state(value, #{ .. })` in a script.
#[derive(Clone)]
pub struct WithState {
    pub value: Dynamic,
    pub state: Map,
}

/// What a Tuya value converter's script `to` returned.
pub enum ScriptTo {
    /// `()`: nothing to send (herdsman `undefined`)
    Nothing,
    /// the datapoint value
    Value(Json),
    /// actions that send it (herdsman's `to` sending itself)
    Actions(Vec<Action>),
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
    cast_actions(
        d.into_array()
            .map_err(|t| anyhow!("expected array of actions, got {t}"))?,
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

/// A script `on_event` handler: `|event, meta|` (the event's name as in `events`) returning
/// an action, actions or `()`.
pub fn call_on_event(
    engine: &Arc<Engine>,
    f: &ScriptFn,
    event: DeviceEvent,
    meta: &Meta,
    data: Option<&Json>,
) -> Result<Vec<Action>> {
    let mut map = meta_map(meta);
    if let Some(data) = data {
        map.insert("event_data".into(), data.clone());
    }
    let args = vec![Dynamic::from(event.as_str()), to_dyn(&Json::Object(map))];
    actions(call(engine, f, args, || Context::of_meta(meta))?)
}

/// herdsman `meta.overrideHaDiscoveryPayload(payload, options)`: `|payload, options|` returns
/// the changed payload (Rhai passes maps by value, where herdsman changes its argument). There is
/// no message or entity, so native converters can't be called from it.
pub fn call_ha_discovery(
    engine: &Arc<Engine>,
    f: &ScriptFn,
    payload: &Payload,
    options: &Payload,
) -> Result<Payload> {
    let args = vec![
        to_dyn(&Json::Object(payload.clone())),
        to_dyn(&Json::Object(options.clone())),
    ];
    let out = running(engine, &f.ast, || {
        f.ptr.call::<Dynamic>(engine, &f.ast, args)
    })
    .map_err(|e| anyhow!("{e}"))?;
    match to_json(&out) {
        Json::Object(map) => Ok(map),
        other => bail!("override_ha_discovery_payload must return the payload, got {other}"),
    }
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

    /// Calls the `from` side of a Tuya value converter, `|value, meta|`, with the message it came
    /// in as `meta.msg` (herdsman's `msg` argument). It returns the value, or
    /// `tuya::with_state(value, #{ .. })` when it changes other state too.
    pub fn call_value_from(
        &self,
        value: &Json,
        meta: &Meta,
        msg: Option<&ZclMessage>,
    ) -> Result<ScriptFrom> {
        let mut map = meta_map(meta);
        if let Some(msg) = msg {
            map.insert("msg".into(), to_json(&msg_dyn(msg, meta)));
        }
        let out = self.call(vec![to_dyn(value), to_dyn(&Json::Object(map))])?;
        let (value, state) = match out.clone().try_cast::<WithState>() {
            Some(with) => (
                with.value,
                with.state
                    .iter()
                    .map(|(k, v)| (k.to_string(), to_json(v)))
                    .collect(),
            ),
            None => (out, Payload::new()),
        };
        Ok(ScriptFrom {
            value: (!value.is_unit()).then(|| to_json(&value)),
            state,
        })
    }

    /// Calls the `to` side of a Tuya value converter, `|value, meta|`, with the `/set` meta
    /// (`message`, `endpoint_name`), as herdsman's `to(value, meta)`. A list of actions
    /// (`tuya::send_dp(..)`) is sent as it is, instead of a value.
    pub fn call_value_to(&self, value: &Json, set: &SetMeta) -> Result<ScriptTo> {
        let out = self.call(vec![to_dyn(value), set_meta_dyn(set)])?;
        if out.is_unit() {
            return Ok(ScriptTo::Nothing);
        }
        let is_actions = out
            .read_lock::<rhai::Array>()
            .is_some_and(|a| all_actions(&a));
        if is_actions {
            let list = out
                .into_array()
                .map_err(|t| anyhow!("expected an array, got {t}"))?;
            return Ok(ScriptTo::Actions(cast_actions(list)?));
        }
        Ok(ScriptTo::Value(to_json(&out)))
    }

    /// Calls an exposes function, `|device, options|`, which returns a list of exposes.
    pub fn call_exposes(
        &self,
        device: Option<&DeviceRecord>,
        options: &Payload,
    ) -> Result<Vec<Expose>> {
        let mut json = device_json(device);
        if let Some(d) = device {
            with_cached_attributes(&mut json, d);
        }
        let args = vec![to_dyn(&json), to_dyn(&Json::Object(options.clone()))];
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
    /// `/set` converter; `meta.error` is the error of a read that failed (`on_failure:
    /// "continue"`). Native converters can't be called from it either.
    pub fn call_then(
        &self,
        values: &Payload,
        meta: &Meta,
        error: Option<&str>,
    ) -> Result<SetResult> {
        let values = to_dyn(&Json::Object(values.clone()));
        let mut meta = meta_map(meta);
        if let Some(error) = error {
            meta.set("error", error);
        }
        set_result(self.call(vec![values, to_dyn(&Json::Object(meta))])?)
    }

    /// Calls the closure of a `zcl::computed`, `|meta|` (with the coordinator's address), which
    /// returns the steps to run then (an action, actions or `()`).
    pub fn call_computed(&self, meta: &Meta, coordinator: Ieee) -> Result<Vec<Action>> {
        let mut map = meta_map(meta);
        map.set("coordinator", serde_json::json!(coordinator));
        // `cluster_attribute_value(meta.device.get_endpoint(1), ..)`, as in an exposes function,
        // and each endpoint's `configured_reportings`
        if let Some(device) = map.get_mut("device") {
            with_cached_attributes(device, meta.device);
            with_reportings(device, meta.device, &meta.clusters);
        }
        actions(self.call(vec![to_dyn(&Json::Object(map))])?)
    }

    /// Calls a `convertSet` closure, `|key, value, meta|`, which returns like a `/set` converter
    /// (`#{ actions, state }`, actions or `()`).
    pub fn call_set(&self, key: &str, value: &Json, set: &SetMeta) -> Result<SetResult> {
        let key = ImmutableString::from(key).into();
        set_result(self.call(vec![key, to_dyn(value), set_meta_dyn(set)])?)
    }

    /// Calls a `convertGet` closure, `|key, meta|`, which returns actions.
    pub fn call_get(&self, key: &str, set: &SetMeta) -> Result<Vec<Action>> {
        let key = ImmutableString::from(key).into();
        actions(self.call(vec![key, set_meta_dyn(set)])?)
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

/// A non-empty list of actions, or of lists of them (`[reporting::on_off(), zcl::read(..)]`).
fn all_actions(list: &rhai::Array) -> bool {
    !list.is_empty()
        && list.iter().all(|d| {
            d.is::<Action>()
                || d.read_lock::<rhai::Array>()
                    .is_some_and(|a| all_actions(&a))
        })
}
