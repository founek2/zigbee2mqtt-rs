//! Native converters called from script converters, as herdsman's local converters call
//! `fz.battery.convert(model, msg, publish, options, meta)`:
//!
//! * `fz::battery().convert(msg, meta)`: the payload, or `()`. Also on a native extend of one
//!   converter and its responders (`fz::occupancy_with_timeout()`), whose timers a script
//!   responder gets from `.respond(msg, meta)`: the actions of its responders. A `type` in `msg`
//!   stands for herdsman's `{...msg, type: "attributeReport", data: {..}}`.
//! * `tz::on_off().convert_set(key, value, meta)`: `#{ actions, state }`.
//! * `tz::on_off().convert_get(key, meta)`: the actions.
//! * `cluster_attribute_value(msg, cluster, attribute)`: an attribute cached on the message's
//!   endpoint (herdsman `msg.endpoint.getClusterAttributeValue(cluster, attribute)`), or `()`.
//!
//! A native converter needs the real message and `Meta`, which a script only sees as maps. While
//! a script converter runs, an owned copy of its context is kept here, and a native converter it
//! calls runs in that context. `msg.data` comes from the script's `msg`, which a local converter
//! may change before passing it on (`msg.data.measuredValue *= 10`).

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use rhai::{Array, Dynamic, Engine, FuncRegistration, Map};
use serde_json::Value as Json;

use super::RhaiResult;
use super::convert::{strict_bytes, to_dyn, to_json};
use crate::converter_model::SetRequest;
use crate::{
    DefinitionFlags, DeviceStore, EndpointNames, Extend, FromZigbee, MessageType, Meta, Payload,
    RespondImpl, SetMeta, ToZigbee, ZclMessage,
};
use model::database::DeviceRecord;

/// Names of the functions that need the converter's context.
const CALLS: [&str; 5] = [
    "convert",
    "respond",
    "convert_set",
    "convert_get",
    "cluster_attribute_value",
];

/// Whether script `text` may call a function that needs the converter's context (`CALLS`)
/// followed by `(`, as a method (`fz::battery().convert(msg, meta)`) or a function. Map keys
/// (`convert: |msg, meta| ..`) and fields (`c.convert.call(..)`) don't count. A false positive
/// only costs a copy of the context.
pub(super) fn calls_native(text: &str) -> bool {
    let ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
    CALLS.iter().any(|call| {
        text.match_indices(call).any(|(at, _)| {
            let before = text[..at].chars().next_back();
            let rest = &text[at + call.len()..];
            !before.is_some_and(ident)
                && !rest.starts_with(ident)
                && rest.trim_start().starts_with('(')
        })
    })
}

/// What a script converter runs with.
pub(super) struct Context {
    /// The message of a `fromZigbee` converter or responder.
    msg: Option<ZclMessage>,
    model: String,
    device: Arc<DeviceRecord>,
    options: Payload,
    state: Payload,
    endpoints: EndpointNames,
    flags: DefinitionFlags,
    /// The request of a `/set` / `/get` converter.
    set: Option<SetRequest>,
}

impl Context {
    fn of_meta(meta: &Meta) -> Self {
        Self {
            msg: None,
            model: meta.model.to_string(),
            device: meta.device.clone(),
            options: meta.options.clone(),
            state: meta.state.clone(),
            endpoints: meta.endpoints.clone(),
            flags: meta.flags,
            set: None,
        }
    }

    /// The context of a `fromZigbee` converter or responder.
    pub(super) fn of_message(msg: &ZclMessage, meta: &Meta) -> Self {
        Self {
            msg: Some(msg.clone()),
            ..Self::of_meta(meta)
        }
    }

    /// The context of a `/set` / `/get` converter.
    pub(super) fn of_set(set: &SetMeta) -> Self {
        Self {
            set: Some(SetRequest::of(set)),
            ..Self::of_meta(&set.meta)
        }
    }

    fn meta<'a>(&'a self, store: &'a DeviceStore) -> Meta<'a> {
        Meta {
            model: &self.model,
            device: &self.device,
            options: &self.options,
            state: &self.state,
            endpoints: &self.endpoints,
            store,
            flags: self.flags,
        }
    }

    fn set_meta<'a>(&'a self, store: &'a DeviceStore, caller: &str) -> RhaiResult<SetMeta<'a>> {
        let Some(set) = &self.set else {
            return Err(format!("{caller}: only inside a toZigbee converter").into());
        };
        Ok(set.set_meta(self.meta(store)))
    }
}

thread_local! {
    /// Contexts of the script converters running on this thread (innermost last).
    static CONTEXTS: RefCell<Vec<Rc<Context>>> = const { RefCell::new(Vec::new()) };
}

/// Pops the context when the converter returns, or unwinds.
struct Entered;

impl Drop for Entered {
    fn drop(&mut self) {
        CONTEXTS.with_borrow_mut(Vec::pop);
    }
}

/// Runs a script converter `f` with `context` for the native converters it calls; without one
/// (the script calls none) `f` runs as is, and a native call reports that it needs a converter.
pub(super) fn within<T>(context: Option<Context>, f: impl FnOnce() -> T) -> T {
    let Some(context) = context else {
        return f();
    };
    CONTEXTS.with_borrow_mut(|c| c.push(Rc::new(context)));
    let _entered = Entered;
    f()
}

fn current(caller: &str) -> RhaiResult<Rc<Context>> {
    CONTEXTS
        .with_borrow(|c| c.last().cloned())
        .ok_or_else(|| format!("{caller}: only inside a converter").into())
}

/// The context's message with the data of the script's `msg`.
fn message(context: &Context, msg: &Map) -> RhaiResult<ZclMessage> {
    let Some(mut message) = context.msg.clone() else {
        return Err("convert: only inside a fromZigbee converter".into());
    };
    if let Some(t) = msg.get("type") {
        message.msg_type = t
            .to_string()
            .parse()
            .map_err(|e: crate::converter_model::InvalidMessageType| e.to_string())?;
    }
    let Some(data) = msg.get("data") else {
        return Ok(message);
    };
    if message.msg_type == MessageType::Raw {
        if let Some(raw) = data.read_lock::<Map>().and_then(|d| d.get("raw").cloned())
            && let Some(bytes) = raw.read_lock::<Array>()
        {
            message.raw = strict_bytes(&bytes, "msg.data.raw")?;
        }
    } else if let Json::Object(data) = to_json(data) {
        message.data = data;
    }
    Ok(message)
}

fn convert(store: &DeviceStore, fz: &FromZigbee, msg: &Map) -> RhaiResult<Dynamic> {
    let f = fz
        .native()
        .ok_or("convert: only native converters can be called")?;
    let context = current("convert")?;
    let message = message(&context, msg)?;
    Ok(f(&message, &context.meta(store)).map_or(Dynamic::UNIT, |p| to_dyn(&Json::Object(p))))
}

/// The native converter of an extend (`fz::occupancy_with_timeout()`).
fn extend_converter(extend: &Extend) -> RhaiResult<&FromZigbee> {
    match extend.from_zigbee.as_slice() {
        [fz] => Ok(fz),
        _ => Err("convert: only an extend of one converter can be called".into()),
    }
}

/// The actions of an extend's native responders for the message.
fn respond(store: &DeviceStore, extend: &Extend, msg: &Map) -> RhaiResult<Array> {
    let context = current("respond")?;
    let message = message(&context, msg)?;
    let meta = context.meta(store);
    let mut actions = Array::new();
    for r in &extend.responders {
        let RespondImpl::Native(f) = &r.respond else {
            return Err("respond: only native responders can be called".into());
        };
        actions.extend(f(&message, &meta).into_iter().map(Dynamic::from));
    }
    Ok(actions)
}

fn convert_set(store: &DeviceStore, tz: &ToZigbee, key: &str, value: &Dynamic) -> RhaiResult<Map> {
    let f = tz
        .native_set()
        .ok_or("convert_set: only native converters can be called")?;
    let context = current("convert_set")?;
    let result = f(
        key,
        &to_json(value),
        &context.set_meta(store, "convert_set")?,
    )
    .map_err(|e| e.to_string())?;
    let actions: Array = result.actions.into_iter().map(Dynamic::from).collect();
    Ok(Map::from_iter([
        ("actions".into(), actions.into()),
        ("state".into(), to_dyn(&Json::Object(result.state))),
    ]))
}

fn convert_get(store: &DeviceStore, tz: &ToZigbee, key: &str) -> RhaiResult<Array> {
    let f = tz
        .native_get()
        .ok_or("convert_get: only native converters can be called")?;
    let context = current("convert_get")?;
    let actions = f(key, &context.set_meta(store, "convert_get")?).map_err(|e| e.to_string())?;
    Ok(actions.into_iter().map(Dynamic::from).collect())
}

/// `cluster_attribute_value(msg, cluster, attribute)`: the attribute cached on the endpoint of
/// the converter's message.
fn cluster_attribute_value(cluster: &str, attribute: &str) -> RhaiResult<Dynamic> {
    let context = current("cluster_attribute_value")?;
    let Some(msg) = &context.msg else {
        return Err("cluster_attribute_value: only inside a fromZigbee converter".into());
    };
    let value = context
        .device
        .endpoint(msg.endpoint)
        .and_then(|e| e.cached_attribute(cluster, attribute));
    Ok(value.map_or(Dynamic::UNIT, to_dyn))
}

/// Registers `convert`, `convert_set`, `convert_get` and `cluster_attribute_value`. Volatile: what they return depends on
/// the converter's context, not only their arguments. The `meta` argument mirrors herdsman's
/// call; the native converter gets the caller's own meta.
pub(super) fn register(engine: &mut Engine, store: &Arc<DeviceStore>) {
    let s = store.clone();
    FuncRegistration::new("convert")
        .with_volatility(true)
        .register_into_engine(engine, move |fz: &mut FromZigbee, msg: Map, _meta: Map| {
            convert(&s, fz, &msg)
        });
    let s = store.clone();
    FuncRegistration::new("convert")
        .with_volatility(true)
        .register_into_engine(engine, move |e: &mut Extend, msg: Map, _meta: Map| {
            convert(&s, extend_converter(e)?, &msg)
        });
    let s = store.clone();
    FuncRegistration::new("respond")
        .with_volatility(true)
        .register_into_engine(engine, move |e: &mut Extend, msg: Map, _meta: Map| {
            respond(&s, e, &msg)
        });
    let s = store.clone();
    FuncRegistration::new("convert_set")
        .with_volatility(true)
        .register_into_engine(
            engine,
            move |tz: &mut ToZigbee, key: &str, value: Dynamic, _meta: Map| {
                convert_set(&s, tz, key, &value)
            },
        );
    let s = store.clone();
    FuncRegistration::new("convert_get")
        .with_volatility(true)
        .register_into_engine(engine, move |tz: &mut ToZigbee, key: &str, _meta: Map| {
            convert_get(&s, tz, key)
        });
    // the `msg` argument mirrors herdsman's `msg.endpoint`; the converter's own message is used
    FuncRegistration::new("cluster_attribute_value")
        .with_volatility(true)
        .register_into_engine(engine, |_msg: Map, cluster: &str, attribute: &str| {
            cluster_attribute_value(cluster, attribute)
        });
}

#[cfg(test)]
mod tests {
    use super::calls_native;

    #[test]
    fn finds_native_calls() {
        assert!(calls_native("fz::battery().convert(msg, meta)"));
        assert!(calls_native(
            "tz::on_off()\n    .convert_set (key, value, meta)"
        ));
        assert!(calls_native("convert_get(tz::on_off(), key, meta)"));
        assert!(calls_native(
            "fz::occupancy_with_timeout().respond(m, meta)"
        ));
        assert!(!calls_native("#{ respond: |msg, meta| [] }"));
        assert!(calls_native(
            r#"cluster_attribute_value(msg, "seMetering", "divisor")"#
        ));
        // map keys, fields and other names
        assert!(!calls_native("#{ convert: |msg, meta| () }"));
        assert!(!calls_native("c.convert.call(msg, meta)"));
        assert!(!calls_native(
            "my_convert(1); convert_value(2); converter(3)"
        ));
    }
}
