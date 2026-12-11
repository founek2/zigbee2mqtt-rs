//! Evaluating a script into [`Definition`]s.

use std::path::Path;
use std::sync::{Arc, OnceLock};

use anyhow::{Context, Result, anyhow, bail};
use rhai::{AST, Array, Dynamic, Engine, FnPtr, Map, Module, Scope};

use super::convert::{
    cast_all, endpoint_map, flag, get_array, get_str, opt_u16, strings, u16_list,
};
use super::imports::{self, ImportStamp, Imports, alias_imports};
use super::native;
use super::{Collector, DeviceExpose, ScriptExtend};
use crate::exposes::Expose;
use crate::{
    Action, Definition, DefinitionBody, Extend, Fingerprint, FingerprintEndpoint, FromZigbee,
    FzImpl, GetImpl, IeeePattern, Poll, RespondImpl, Responder, ScriptClosure, ScriptEnv, ScriptFn,
    SetImpl, ToZigbee, WhiteLabel,
};

/// The definitions of a script, and the base module files it imported from a directory.
pub struct Loaded {
    pub definitions: Vec<Definition>,
    pub imports: Vec<ImportStamp>,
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
    Ok(Loaded {
        definitions,
        imports: imported.files,
    })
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

const FINGERPRINT_KEYS: [&str; 14] = [
    "model_id",
    "manufacturer_name",
    "type",
    "app_version",
    "sw_build_id",
    "manufacturer_id",
    "date_code",
    "hardware_version",
    "stack_version",
    "zcl_version",
    "power_source",
    "ieee_addr",
    "endpoints",
    "priority",
];

/// `[#{ model_id, manufacturer_name, type, endpoints: [#{ id, profile_id, device_id, input_clusters, output_clusters }], priority }]`
/// and herdsman's other fingerprint fields (`FINGERPRINT_KEYS`)
fn fingerprints(items: Array) -> Result<Vec<Fingerprint>> {
    items
        .into_iter()
        .map(|f| {
            let f = f
                .try_cast::<Map>()
                .ok_or_else(|| anyhow!("fingerprint entries must be maps"))?;
            // a misspelt key would match every device
            if let Some(k) = f.keys().find(|k| !FINGERPRINT_KEYS.contains(&k.as_str())) {
                bail!(
                    "unknown fingerprint key '{k}' (known: {})",
                    FINGERPRINT_KEYS.join(", ")
                );
            }
            let int = |key: &str| {
                f.get(key)
                    .and_then(|v| v.as_int().ok())
                    .and_then(|v| u64::try_from(v).ok())
            };
            let endpoints = f
                .get("endpoints")
                .and_then(|e| e.clone().into_array().ok())
                .map(|eps| {
                    eps.into_iter()
                        .filter_map(Dynamic::try_cast::<Map>)
                        .map(|e| FingerprintEndpoint {
                            id: opt_u16(&e, "id").and_then(|v| u8::try_from(v).ok()),
                            profile_id: opt_u16(&e, "profile_id"),
                            device_id: opt_u16(&e, "device_id"),
                            input_clusters: u16_list(e.get("input_clusters")),
                            output_clusters: u16_list(e.get("output_clusters")),
                        })
                        .collect()
                });
            Ok(Fingerprint {
                model_id: f.get("model_id").map(ToString::to_string),
                manufacturer_name: f.get("manufacturer_name").map(ToString::to_string),
                device_type: f.get("type").map(|t| t.to_string().parse()).transpose()?,
                application_version: int("app_version"),
                software_build_id: f.get("sw_build_id").map(ToString::to_string),
                manufacturer_id: int("manufacturer_id").and_then(|v| u16::try_from(v).ok()),
                date_code: f.get("date_code").map(ToString::to_string),
                hardware_version: int("hardware_version"),
                stack_version: int("stack_version"),
                zcl_version: int("zcl_version"),
                power_source: f.get("power_source").map(ToString::to_string),
                ieee_addr: (f.get("ieee_addr").map(ToString::to_string))
                    .map(IeeePattern::try_from)
                    .transpose()
                    .map_err(|e| anyhow!(e))?,
                endpoints,
                priority: f.get("priority").and_then(|p| p.as_int().ok()).unwrap_or(0),
            })
        })
        .collect()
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
        to_zigbee.push(ToZigbee {
            keys: map
                .get("key")
                .or_else(|| map.get("keys"))
                .map(strings)
                .unwrap_or_default(),
            options: cast_all(get_array(&map, "options"), "Expose")?,
            set: script_fn(map.get("convert_set"), script).map(SetImpl::Script),
            get: script_fn(map.get("convert_get"), script).map(GetImpl::Script),
            endpoints: map.get("endpoints").map(strings),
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
        configure: cast_all(get_array(m, "configure"), "Action")?,
        responders,
        dynamic_exposes,
        endpoints,
        on_event: event_hooks(m)?,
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
                actions: cast_all(get_array(&p, "actions"), "Action")?,
            })
        })
        .collect()
}

/// `on_device_announce: [actions]` (a `deviceAnnounce` handler) and
/// `on_event: [#{ events: ["start", "deviceJoined", "deviceAnnounce", "deviceInterview"], actions }]`
/// (`"deviceInterview:successful"`: only after a successful interview).
fn event_hooks(m: &Map) -> Result<Vec<crate::EventHook>> {
    let mut hooks = vec![];
    let announce: Vec<Action> = cast_all(get_array(m, "on_device_announce"), "Action")?;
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
        hooks.push(crate::EventHook {
            events,
            actions: cast_all(get_array(&hook, "actions"), "Action")?,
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

/// `device_exposes: [..]` (herdsman `exposes: (device, options) => [..]`): exposes and
/// `e::if_endpoints(..)` entries, evaluated per device.
fn device_exposes(items: Array) -> Result<crate::NativeExposes> {
    let items: Vec<DeviceExpose> = items
        .into_iter()
        .map(|i| {
            if let Some(e) = i.clone().try_cast::<Expose>() {
                return Ok(DeviceExpose {
                    exposes: vec![e],
                    dummy: true,
                    ..Default::default()
                });
            }
            let t = i.type_name();
            i.try_cast::<DeviceExpose>()
                .ok_or_else(|| anyhow!("device_exposes entries must be exposes, got {t}"))
        })
        .collect::<Result<_>>()?;
    Ok(Arc::new(move |device, _| {
        items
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
    let fingerprint = fingerprints(get_array(&m, "fingerprint"))?;
    let white_label = get_array(&m, "white_label")
        .into_iter()
        .filter_map(Dynamic::try_cast::<Map>)
        .map(|w| -> Result<WhiteLabel> {
            Ok(WhiteLabel {
                vendor: w.get("vendor").map(ToString::to_string),
                model: get_str(&w, "model")?,
                description: w.get("description").map(ToString::to_string),
                fingerprint: fingerprints(get_array(&w, "fingerprint"))?,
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
        time_response: None,
        skip_default_response: false,
        flags: definition_flags(&m),
        flag_conditions,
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
