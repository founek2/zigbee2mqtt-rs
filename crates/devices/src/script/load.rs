//! Evaluating a script into [`Definition`]s.

use std::path::Path;
use std::sync::{Arc, OnceLock};

use anyhow::{Context, Result, anyhow, bail};
use rhai::{AST, Array, Dynamic, Engine, FnPtr, Map, Module, Scope};

use super::convert::{
    cast_actions, cast_all, endpoint_map, flag, get_array, get_str, opt_u16, strings,
};
use super::fingerprint;
use super::imports::{self, Imports, alias_imports};
use super::native;
use super::{Collector, DeviceExpose, ScriptExtend};
use crate::exposes::Expose;
use crate::{
    Action, Definition, DefinitionBody, Extend, FromZigbee, FzImpl, GetImpl, Poll, RespondImpl,
    Responder, ScriptClosure, ScriptEnv, ScriptFn, SetImpl, ToZigbee, WhiteLabel,
};

/// The definitions of a script.
pub struct Loaded {
    pub definitions: Vec<Definition>,
}

pub fn load_file(
    engine: &Arc<Engine>,
    collector: &Collector,
    path: &Path,
    imports: Imports,
) -> Result<Loaded> {
    let text =
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    load_source(
        engine,
        collector,
        &path.display().to_string(),
        &text,
        imports,
    )
}

/// Evaluates a definition script given as text; `label` names it in errors, `imports` says where
/// its `import`s are looked up.
pub fn load_source(
    engine: &Arc<Engine>,
    collector: &Collector,
    label: &str,
    text: &str,
    imports: Imports,
) -> Result<Loaded> {
    collector.lock().clear();
    let ast = engine
        .compile(&*alias_imports(text))
        .map_err(|e| anyhow!("{label}: {e}"))?;
    let env = Arc::new(OnceLock::new());
    // evaluated as a module: its functions keep their environment (the imported modules)
    let (module, imported) = imports::loading(imports, &env, || {
        Module::eval_ast_as_new(Scope::new(), &ast, engine.as_ref())
    });
    let mut module = module.map_err(|e| anyhow!("{label}: {e}"))?;
    let raw = std::mem::take(&mut *collector.lock());
    // converters are called with the script's functions; the top level code, e.g. the large
    // `device(#{..})` literal, is not kept. The functions of the imported modules are added for
    // the closures created in them (which Rhai looks up in the AST a closure is called with).
    for m in &imported.modules {
        module.fill_with(m);
    }
    let script = Compiled {
        ast: Arc::new(AST::new_from_module(module)),
        calls_native: native::calls_native(text) || imported.calls_native,
        env: env.clone(),
    };
    // the closures kept by native code ([`closure`]) are called with the same AST
    let _ = env.set(ScriptEnv {
        engine: engine.clone(),
        ast: script.ast.clone(),
    });
    let definitions = raw
        .into_iter()
        .map(|m| parse_definition(m, &script).with_context(|| label.to_string()))
        .collect::<Result<_>>()?;
    Ok(Loaded { definitions })
}

/// A closure of the script being evaluated, for native code to call once the script is loaded
/// (`tuya::datapoints` value converters).
pub(super) fn closure(ptr: FnPtr) -> Result<ScriptClosure, String> {
    let env =
        imports::closure_env().ok_or("a closure can be kept only while its script is evaluated")?;
    Ok(ScriptClosure { ptr, env })
}

/// What the converters of a script are called with.
struct Compiled {
    ast: Arc<AST>,
    calls_native: bool,
    /// The environment of the script's closures kept by native code (set once it is loaded).
    env: Arc<OnceLock<ScriptEnv>>,
}

fn script_fn(d: Option<&Dynamic>, script: &Compiled) -> Option<ScriptFn> {
    d.and_then(|d| d.clone().try_cast::<FnPtr>())
        .map(|ptr| ScriptFn {
            ptr,
            ast: script.ast.clone(),
            calls_native: script.calls_native,
        })
}

/// The parts of a definition or local extend (`extend(#{..})`): exposes, device dependent
/// exposes, options, converters, configure steps and endpoint names.
fn parse_extend(m: &Map, script: &Compiled) -> Result<Extend> {
    let mut from_zigbee = vec![];
    // converters that need a responder (timers, answers) come as an extend; in `from_zigbee`
    // their converters keep that position, which decides which wins on the same cluster
    let mut paired_responders = vec![];
    for item in get_array(m, "from_zigbee") {
        if let Some(native) = item.clone().try_cast::<FromZigbee>() {
            from_zigbee.push(native);
            continue;
        }
        // a native pair, or a script's `extend(#{ from_zigbee, responders })`
        let pair = match item.clone().try_cast::<ScriptExtend>() {
            Some(ScriptExtend(map)) => Some(parse_extend(&map, script)?),
            None => item.clone().try_cast::<Extend>(),
        };
        if let Some(pair) = pair {
            if !(pair.exposes.is_empty()
                && pair.to_zigbee.is_empty()
                && pair.configure.is_empty()
                && pair.poll.is_empty()
                && pair.custom_clusters.is_empty()
                && pair.dynamic_exposes.is_empty()
                && pair.endpoints.is_none())
            {
                bail!("from_zigbee: this extend has more than converters, put it in `extend`");
            }
            from_zigbee.extend(pair.from_zigbee);
            paired_responders.extend(pair.responders);
            continue;
        }
        let Some(map) = item.try_cast::<Map>() else {
            bail!("from_zigbee entries must be fz::* or maps")
        };
        from_zigbee.push(FromZigbee {
            cluster: get_str(&map, "cluster")?,
            types: message_types(&map)?,
            options: cast_all(get_array(&map, "options"), "Expose")?,
            convert: FzImpl::Script(
                script_fn(map.get("convert"), script)
                    .ok_or_else(|| anyhow!("from_zigbee: 'convert' must be a function"))?,
            ),
        });
    }

    let responders = get_array(m, "responders")
        .into_iter()
        .map(|item| {
            let map = item
                .try_cast::<Map>()
                .ok_or_else(|| anyhow!("responders entries must be maps"))?;
            Ok(Responder {
                cluster: get_str(&map, "cluster")?,
                types: message_types(&map)?,
                respond: RespondImpl::Script(
                    script_fn(map.get("respond"), script)
                        .ok_or_else(|| anyhow!("responders: 'respond' must be a function"))?,
                ),
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let responders = [responders, paired_responders].concat();

    let mut to_zigbee = vec![];
    for item in get_array(m, "to_zigbee") {
        if let Some(native) = item.clone().try_cast::<ToZigbee>() {
            to_zigbee.push(native);
            continue;
        }
        let Some(map) = item.try_cast::<Map>() else {
            bail!("to_zigbee entries must be tz::* or maps")
        };
        let keys = (map.get("key").or_else(|| map.get("keys"))).filter(|k| !k.is_unit());
        to_zigbee.push(ToZigbee {
            any_key: keys.is_none(),
            keys: keys.map(strings).unwrap_or_default(),
            options: cast_all(get_array(&map, "options"), "Expose")?,
            set: script_fn(map.get("convert_set"), script).map(SetImpl::Script),
            get: script_fn(map.get("convert_get"), script).map(GetImpl::Script),
            endpoints: map.get("endpoints").map(strings),
            endpoint_keys: false,
            meta_options: false,
        });
    }

    let mut dynamic_exposes = match m.get("device_exposes") {
        Some(d) => {
            vec![device_exposes(d.clone().into_array().map_err(|t| {
                anyhow!("device_exposes must be an array, got {t}")
            })?)?]
        }
        None => vec![],
    };
    // `exposes: |device, options| [..]` (herdsman `exposes: (device, options) => [..]`)
    let exposes = match m.get("exposes") {
        Some(f) if f.is_fnptr() => {
            if !dynamic_exposes.is_empty() {
                bail!("exposes: a function can't be combined with device_exposes");
            }
            dynamic_exposes.push(exposes_fn(ScriptClosure {
                ptr: f.clone().cast::<FnPtr>(),
                env: script.env.clone(),
            }));
            vec![]
        }
        _ => cast_all(get_array(m, "exposes"), "Expose")?,
    };
    // `endpoint: (device) => ({..})` + `meta: {multiEndpoint, multiEndpointSkip}`
    let multi_endpoint = flag(m, "multi_endpoint", false);
    let skip = m
        .get("multi_endpoint_skip")
        .map(strings)
        .unwrap_or_default();
    let endpoints = match m.get("endpoints") {
        // `endpoints: |device| #{..}`: computed from the device's endpoints
        Some(f) if f.is_fnptr() => Some(crate::EndpointNames {
            function: Some(crate::EndpointsFn(endpoints_fn(ScriptClosure {
                ptr: f.clone().cast::<FnPtr>(),
                env: script.env.clone(),
            }))),
            multi_endpoint,
            skip,
            ..Default::default()
        }),
        Some(e) => Some(crate::EndpointNames {
            map: endpoint_map(Some(e)).map_err(|e| anyhow!("{e}"))?,
            multi_endpoint,
            skip,
            ..Default::default()
        }),
        None if multi_endpoint => Some(crate::EndpointNames {
            multi_endpoint,
            skip,
            ..Default::default()
        }),
        None => None,
    };
    Ok(Extend {
        exposes,
        options: cast_all(get_array(m, "options"), "Expose")?,
        from_zigbee,
        to_zigbee,
        configure: cast_actions(get_array(m, "configure"))?,
        responders,
        dynamic_exposes,
        endpoints,
        on_event: event_hooks(m, script)?,
        ha_discovery: script_fn(m.get("override_ha_discovery_payload"), script),
        poll: polls(m)?,
        flags: definition_flags(m),
        ..Default::default()
    })
}

/// The `meta` flags of a definition or an extend (`supports_enhanced_hue: true`,
/// `pin_code_count: 250`, ..).
fn definition_flags(m: &Map) -> crate::DefinitionFlags {
    crate::DefinitionFlags {
        supports_enhanced_hue: flag(m, "supports_enhanced_hue", false),
        disable_default_response: flag(m, "disable_default_response", false),
        cover_inverted: flag(m, "cover_inverted", false),
        omit_optional_level_and_color_params: flag(
            m,
            "omit_optional_level_and_color_params",
            false,
        ),
        publish_duplicate_transaction: flag(m, "publish_duplicate_transaction", false),
        disable_action_group: flag(m, "disable_action_group", false),
        pin_code_count: opt_u16(m, "pin_code_count"),
        timeout_ms: m
            .get("timeout")
            .and_then(|v| v.as_int().ok())
            .and_then(|v| u32::try_from(v).ok()),
        separate_white: flag(m, "separate_white", false),
        tuya_color_temp_in_mireds: flag(m, "tuya_color_temp_in_mireds", false),
    }
}

/// `poll: #{ interval, option, actions }` (or a list of them): herdsman `m.poll`.
fn polls(m: &Map) -> Result<Vec<Poll>> {
    let Some(p) = m.get("poll") else {
        return Ok(vec![]);
    };
    let items = if p.is_array() {
        p.clone().into_array().unwrap_or_default()
    } else {
        vec![p.clone()]
    };
    items
        .into_iter()
        .filter_map(Dynamic::try_cast::<Map>)
        .map(|p| -> Result<Poll> {
            Ok(Poll {
                interval_secs: p.get("interval").and_then(|v| v.as_int().ok()).unwrap_or(0),
                option: p.get("option").map(ToString::to_string),
                actions: cast_actions(get_array(&p, "actions"))?,
            })
        })
        .collect()
}

/// `on_device_announce: [actions]` (a `deviceAnnounce` handler) and
/// `on_event: [#{ events: ["start", "deviceJoined", "deviceAnnounce", "deviceInterview"], actions }]`
/// (`"deviceInterview:successful"`: only after a successful interview; `options: [..]` of a
/// `"deviceOptionsChanged"` hook: only when one of them changed; its closure reads the options
/// before and after as `meta.event_data.from` / `.to`).
fn event_hooks(m: &Map, script: &Compiled) -> Result<Vec<crate::EventHook>> {
    let mut hooks = vec![];
    let announce: Vec<Action> = cast_actions(get_array(m, "on_device_announce"))?;
    if !announce.is_empty() {
        hooks.push(crate::EventHook::on_announce(announce));
    }
    for hook in get_array(m, "on_event") {
        let hook = hook
            .try_cast::<Map>()
            .ok_or_else(|| anyhow!("on_event: expected a map"))?;
        let events = get_array(&hook, "events")
            .iter()
            .map(|e| e.to_string().parse())
            .collect::<Result<Vec<_>>>()?;
        if events.is_empty() {
            bail!("on_event: no events");
        }
        // `actions: [..]` (fixed steps) or `actions: |event, meta| [..]`
        let (actions, script) = match hook.get("actions") {
            Some(f) if f.is_fnptr() => (vec![], script_fn(Some(f), script)),
            _ => (cast_actions(get_array(&hook, "actions"))?, None),
        };
        hooks.push(crate::EventHook {
            events,
            options: get_array(&hook, "options")
                .iter()
                .map(ToString::to_string)
                .collect(),
            actions,
            script,
        });
    }
    Ok(hooks)
}

/// `types` (or `type`) of a script converter / responder.
fn message_types(map: &Map) -> Result<Vec<crate::MessageType>> {
    Ok(map
        .get("types")
        .or_else(|| map.get("type"))
        .map(strings)
        .unwrap_or_default()
        .iter()
        .map(|t| t.parse())
        .collect::<Result<_, _>>()?)
}

/// The entries of `device_exposes`, a nested list (`tuya::exposes::schedule_all_days(..)`)
/// adding its entries in its place.
fn device_expose_entries(items: Array, out: &mut Vec<DeviceExpose>) -> Result<()> {
    for i in items {
        if i.is_array() {
            let nested = i
                .into_array()
                .map_err(|t| anyhow!("expected an array, got {t}"))?;
            device_expose_entries(nested, out)?;
        } else if let Some(e) = i.clone().try_cast::<Expose>() {
            out.push(DeviceExpose {
                exposes: vec![e],
                dummy: true,
                ..Default::default()
            });
        } else {
            let t = i.type_name();
            out.push(
                i.try_cast::<DeviceExpose>()
                    .ok_or_else(|| anyhow!("device_exposes entries must be exposes, got {t}"))?,
            );
        }
    }
    Ok(())
}

/// `device_exposes: [..]` (herdsman `exposes: (device, options) => [..]`): exposes and
/// `e::if_endpoints(..)` entries, evaluated per device.
fn device_exposes(items: Array) -> Result<crate::NativeExposes> {
    let mut entries: Vec<DeviceExpose> = vec![];
    device_expose_entries(items, &mut entries)?;
    Ok(Arc::new(move |device, _| {
        entries
            .iter()
            .filter(|i| i.applies(device))
            .flat_map(|i| i.exposes.clone())
            .collect()
    }))
}

/// An exposes function of the script: the exposes of a device (or of herdsman's dummy device)
/// with its options. A failing function is logged and exposes nothing.
fn exposes_fn(f: ScriptClosure) -> crate::NativeExposes {
    Arc::new(move |device, options| {
        f.call_exposes(device, options).unwrap_or_else(|e| {
            // herdsman `processExtensions`
            let ieee =
                device.map_or_else(|| "dummy-device".to_string(), |d| d.ieee_addr.to_string());
            tracing::error!("Failed to process exposes for '{ieee}' ({e:#})");
            vec![]
        })
    })
}

/// An endpoint function of the script: the names of the device's endpoints. A failing function
/// is logged and names none.
fn endpoints_fn(f: ScriptClosure) -> crate::NativeEndpoints {
    Arc::new(move |device| {
        f.call_endpoints(device).unwrap_or_else(|e| {
            tracing::error!(
                "Failed to get the endpoints of '{}' ({e:#})",
                device.ieee_addr
            );
            vec![]
        })
    })
}

fn parse_definition(m: Map, script: &Compiled) -> Result<Definition> {
    let fingerprint = fingerprint::from_rhai(get_array(&m, "fingerprint"))?;
    let white_label = get_array(&m, "white_label")
        .into_iter()
        .filter_map(Dynamic::try_cast::<Map>)
        .map(|w| -> Result<WhiteLabel> {
            Ok(WhiteLabel {
                vendor: w.get("vendor").map(ToString::to_string),
                model: get_str(&w, "model")?,
                description: w.get("description").map(ToString::to_string),
                fingerprint: fingerprint::from_rhai(get_array(&w, "fingerprint"))?,
            })
        })
        .collect::<Result<Vec<_>>>()?;

    let parts = parse_extend(&m, script)?;

    let poll = polls(&m)?;

    // `supports_enhanced_hue: #{ not: true, input_cluster: [[1, 2821]] }`: a device condition
    let mut flag_conditions = vec![];
    for (key, flag) in [
        (
            "supports_enhanced_hue",
            crate::DefinitionFlag::SupportsEnhancedHue,
        ),
        (
            "disable_default_response",
            crate::DefinitionFlag::DisableDefaultResponse,
        ),
    ] {
        if let Some(c) = m.get(key).and_then(|v| v.clone().try_cast::<Map>()) {
            let condition = crate::script::modules::device_condition(&c)
                .map_err(|e| anyhow::anyhow!("{key}: {e}"))?;
            flag_conditions.push((flag, condition));
        }
    }

    let index = parts.exposes.len();
    let body = DefinitionBody {
        exposes: parts.exposes,
        options: parts.options,
        from_zigbee: parts.from_zigbee,
        to_zigbee: parts.to_zigbee,
        configure: parts.configure,
        responders: parts.responders,
        poll,
        custom_clusters: vec![],
        dynamic_exposes: parts
            .dynamic_exposes
            .into_iter()
            .map(|exposes| crate::DynamicExposes { index, exposes })
            .collect(),
        endpoints: parts.endpoints.unwrap_or_default(),
        on_event: parts.on_event,
        ha_discovery: parts.ha_discovery,
        read_response: None,
        skip_default_response: false,
        flags: definition_flags(&m),
        flag_conditions,
        version: m.get("version").map(ToString::to_string),
        device_type: m
            .get("device_type")
            .map(|t| t.to_string().parse())
            .transpose()?,
        ota: match m.get("ota") {
            Some(o) if o.as_bool() == Ok(true) => Some(crate::OtaExtraMetas::default()),
            Some(o) if o.is_map() => {
                let o = o.clone().cast::<Map>();
                let s = |k: &str| o.get(k).map(ToString::to_string);
                Some(crate::OtaExtraMetas {
                    manufacturer_name: s("manufacturer_name"),
                    model_id: s("model_id"),
                    ota_header_string: s("ota_header_string"),
                    hardware_version_min: opt_u16(&o, "hardware_version_min"),
                    hardware_version_max: opt_u16(&o, "hardware_version_max"),
                })
            }
            _ => None,
        },
    };
    // an entry may be a list of extends (a base-module function returning several)
    let extends = get_array(&m, "extend")
        .into_iter()
        .flat_map(|item| match item.clone().try_cast::<Array>() {
            Some(items) => items,
            None => vec![item],
        })
        .map(|item| {
            if let Some(e) = item.clone().try_cast::<Extend>() {
                return Ok(e);
            }
            match item.try_cast::<ScriptExtend>() {
                Some(ScriptExtend(map)) => parse_extend(&map, script),
                None => bail!("extend entries must be extends (on_off(), extend(#{{..}}), ...)"),
            }
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(Definition {
        zigbee_model: m.get("zigbee_model").map(strings).unwrap_or_default(),
        fingerprint,
        model: get_str(&m, "model")?,
        vendor: get_str(&m, "vendor")?,
        description: get_str(&m, "description")?,
        white_label,
        source: crate::Source::Native,
        body: Arc::new(body.finalize(extends, m.contains_key("extend"))),
    })
}
