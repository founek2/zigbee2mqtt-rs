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
    Action, ConvertTarget, DeviceEvent, MessageType, Meta, Payload, PayloadExt, ScriptClosure,
    ScriptEnv, ScriptFn, SetMeta, SetResult, ZclMessage,
};
use model::database::DeviceRecord;
use protocol::types::Ieee;

/// The `device` map of scripts (`meta.device`, the `device` of an exposes function): herdsman's
/// device fields; `None` is herdsman's dummy device (`{isDummyDevice: true}`, every other field
/// `undefined`), which `bridge/definitions` documents.
fn device_json(device: Option<&DeviceRecord>) -> Json {
    let Some(d) = device else {
        return serde_json::json!({"is_dummy_device": true});
    };
    serde_json::json!({
        "ieee_address": d.ieee_addr,
        "network_address": d.nwk_addr,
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
        "meta": d.meta,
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

/// The key of an endpoint of an exposes function's `device` that holds its cached attributes
/// (`#{ <cluster>: #{ <attribute>: value } }`), which `cluster_attribute_value(ep, ..)` reads.
pub(super) const CACHED_ATTRIBUTES: &str = "cached_attributes";

/// The `device` map of a script with the cached attributes of each endpoint.
fn with_cached_attributes(json: &mut Json, device: &DeviceRecord) {
    let endpoints = json["endpoints"].as_array_mut();
    for (ep, id) in endpoints.into_iter().flatten().zip(&device.ep_list) {
        ep[CACHED_ATTRIBUTES] = cached_attributes(device, *id);
    }
}

/// herdsman `endpoint.configuredReportings` on each endpoint of a `device` map: `#{ cluster,
/// attribute, min, max, change }`, the cluster and the attribute by name (an attribute neither
/// herdsman nor the definition knows by its ID).
fn with_reportings(json: &mut Json, device: &DeviceRecord, clusters: &protocol::zcl::Clusters) {
    let endpoints = json["endpoints"].as_array_mut();
    for (ep, id) in endpoints.into_iter().flatten().zip(&device.ep_list) {
        let records = device
            .endpoint(*id)
            .map(|e| e.configured_reportings.as_slice());
        let reportings = records.unwrap_or_default().iter().map(|r| {
            let code = r.extra.get("manufacturerCode").and_then(Json::as_u64);
            let code = code.and_then(|c| u16::try_from(c).ok());
            serde_json::json!({
                "cluster": clusters.cluster_name(r.cluster),
                "attribute": clusters.attribute_name(r.cluster, r.attribute, code),
                "min": r.min,
                "max": r.max,
                "change": r.change,
            })
        });
        ep["configured_reportings"] = Json::Array(reportings.collect());
    }
}

fn cached_attributes(device: &DeviceRecord, endpoint: u8) -> Json {
    let clusters = device.endpoint(endpoint).map(|e| &e.clusters);
    let attributes = clusters
        .into_iter()
        .flatten()
        .filter_map(|(name, c)| Some((name.clone(), c.get("attributes")?.clone())));
    Json::Object(attributes.collect())
}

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

/// The `meta` map of a `fromZigbee` converter or responder.
fn meta_dyn(meta: &Meta) -> Dynamic {
    to_dyn(&Json::Object(meta_map(meta)))
}

/// The `meta` map of a `/set` / `/get` converter: also `message`, `endpoint_name` and `is_group`
/// (a request of a group, herdsman's `Array.isArray(meta.mapped)`).
fn set_meta_dyn(set: &SetMeta) -> Dynamic {
    let mut map = meta_map(&set.meta);
    map.set("message", Json::Object(set.message.clone()));
    map.set("endpoint_name", set.endpoint_name);
    map.set("is_group", matches!(set.target, ConvertTarget::Group(_)));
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
        to_dyn(&serde_json::json!({"raw": msg.raw}))
    } else {
        attribute_values(&msg.data)
    };
    let mut map = to_dyn(&serde_json::json!({
        "cluster": msg.cluster,
        "type": msg.msg_type.to_string(),
        "endpoint": msg.endpoint,
        "endpoint_name": meta.endpoint_name_of(msg),
        "linkquality": msg.linkquality,
        "tsn": msg.tsn,
        "group_id": msg.group_id,
    }))
    .try_cast::<Map>()
    .unwrap_or_default();
    map.insert("data".into(), data);
    if let Some(frame) = msg.frame() {
        map.insert("frame".into(), Dynamic::from_blob(frame.to_vec()));
    }
    map.into()
}

/// The script's `msg.data`: herdsman's `NaN` of a type's non-value (`null` in the message,
/// as JSON has no `NaN`) is a float `NaN`, which scripts compute with as JavaScript does
/// (`NaN / 100` is `NaN`, published as `null`).
fn attribute_values(data: &Payload) -> Dynamic {
    let values: Map = data
        .iter()
        .map(|(key, value)| {
            let value = if value.is_null() {
                Dynamic::from_float(f64::NAN)
            } else {
                to_dyn(value)
            };
            (key.as_str().into(), value)
        })
        .collect();
    values.into()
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
            .is_some_and(|a| !a.is_empty() && a.iter().all(Dynamic::is::<Action>));
        if is_actions {
            let list = out
                .into_array()
                .map_err(|t| anyhow!("expected an array, got {t}"))?;
            return Ok(ScriptTo::Actions(cast_all(list, "Action")?));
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
