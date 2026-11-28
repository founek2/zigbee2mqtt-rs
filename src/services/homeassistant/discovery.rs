//! Discovery configs from exposes: a port of zigbee2mqtt's `exposeToConfig` (and the bridge
//! entities of `getBridgeEntity`), working on the exposes' JSON form, which is exactly what
//! zigbee2mqtt works on.
//!
//! A config's `payload` still contains zigbee2mqtt's placeholders (`command_topic: true`,
//! `command_topic_prefix`, `state_topic_postfix`, ...); [`super::Discovery::discover`] turns
//! them into topics.

use std::sync::OnceLock;

use serde_json::{Map, Value as Json, json};

const ACCESS_STATE: i64 = 0b001;
const ACCESS_SET: i64 = 0b010;

const COVER_OPENING_LOOKUP: [&str; 5] = ["opening", "open", "forward", "up", "rising"];
const COVER_CLOSING_LOOKUP: [&str; 7] = [
    "closing",
    "close",
    "backward",
    "back",
    "reverse",
    "down",
    "declining",
];
const COVER_STOPPED_LOOKUP: [&str; 4] = ["stopped", "stop", "pause", "paused"];

/// zigbee2mqtt `ACTION_PATTERNS` (JavaScript named groups).
pub const ACTION_PATTERNS: [&str; 5] = [
    "^(?<button>(?:button_)?[a-z0-9]+)_(?<action>(?:press|hold|single|double)(?:_release)?)$",
    "^(?<action>recall|scene)_(?<scene>[0-9]+)$",
    "^(?<actionPrefix>region_)(?<region>[1-9]|10)_(?<action>enter|leave|occupied|unoccupied)$",
    "^(?<action>dial_rotate)_(?<direction>left|right)_(?<speed>step|slow|fast)$",
    "^(?<action>brightness_step|color_temperature_step|color_saturation_step|color_hue_step)(?:_(?<direction>up|down))?$",
];

/// zigbee2mqtt's `*_DISCOVERY_LOOKUP` tables (extracted from zigbee2mqtt 2.14.3).
struct Lookup {
    config_switch: Map<String, Json>,
    binary: Map<String, Json>,
    numeric: Map<String, Json>,
    enumeration: Map<String, Json>,
    list: Map<String, Json>,
}

fn lookup() -> &'static Lookup {
    static LOOKUP: OnceLock<Lookup> = OnceLock::new();
    LOOKUP.get_or_init(|| {
        let mut all: Map<String, Json> =
            serde_json::from_str(include_str!("lookup.json")).expect("valid lookup.json");
        let mut take = |k: &str| match all.remove(k) {
            Some(Json::Object(m)) => m,
            _ => Map::new(),
        };
        Lookup {
            config_switch: take("config_switch"),
            binary: take("binary"),
            numeric: take("numeric"),
            enumeration: take("enum"),
            list: take("list"),
        }
    })
}

/// One discovered entity before topics are filled in.
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    /// Home Assistant component (`sensor`, `light`, ...)
    pub kind: String,
    pub object_id: String,
    pub payload: Map<String, Json>,
}

impl Config {
    fn new(kind: &str, object_id: impl Into<String>, payload: Json) -> Self {
        let Json::Object(payload) = payload else {
            unreachable!("payload literal is an object")
        };
        Self {
            kind: kind.into(),
            object_id: object_id.into(),
            payload,
        }
    }

    fn set(&mut self, key: &str, value: impl Into<Json>) {
        self.payload.insert(key.into(), value.into());
    }

    /// `Object.assign(payload, other)` / `{...payload, ...other}`
    fn assign(&mut self, other: Option<&Json>) {
        if let Some(Json::Object(o)) = other {
            for (k, v) in o {
                self.payload.insert(k.clone(), v.clone());
            }
        }
    }

    fn remove(&mut self, key: &str) {
        self.payload.shift_remove(key);
    }
}

/// What `exposeToConfig` needs besides the exposes.
pub struct Context<'a> {
    pub legacy_action_sensor: bool,
    pub experimental_event_entities: bool,
    /// `definition.model` (one fan needs a quirk)
    pub model: &'a str,
}

// --- expose accessors -----------------------------------------------------------------------

fn text<'a>(e: &'a Json, key: &str) -> Option<&'a str> {
    e.get(key).and_then(Json::as_str)
}

fn name(e: &Json) -> &str {
    text(e, "name").unwrap_or_default()
}

fn kind(e: &Json) -> &str {
    text(e, "type").unwrap_or_default()
}

fn label(e: &Json) -> String {
    text(e, "label").unwrap_or_default().to_string()
}

fn property(e: &Json) -> &str {
    text(e, "property").unwrap_or_default()
}

fn access(e: &Json) -> i64 {
    e.get("access").and_then(Json::as_i64).unwrap_or(0)
}

fn features(e: &Json) -> &[Json] {
    e.get("features")
        .and_then(Json::as_array)
        .map_or(&[], Vec::as_slice)
}

fn feature<'a>(e: &'a Json, feature_name: &str) -> Option<&'a Json> {
    features(e).iter().find(|f| name(f) == feature_name)
}

fn feature_of<'a>(e: &'a Json, feature_name: &str, feature_kind: &str) -> Option<&'a Json> {
    features(e)
        .iter()
        .find(|f| kind(f) == feature_kind && name(f) == feature_name)
}

fn values(e: &Json) -> Vec<Json> {
    e.get("values")
        .and_then(Json::as_array)
        .cloned()
        .unwrap_or_default()
}

/// JavaScript `String(value)`
fn js_string(v: &Json) -> String {
    match v {
        Json::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// JavaScript truthiness of an optional JSON value.
fn truthy(v: Option<&Json>) -> bool {
    match v {
        None | Some(Json::Null) => false,
        Some(Json::Bool(b)) => *b,
        Some(Json::Number(n)) => n.as_f64().is_some_and(|f| f != 0.0),
        Some(Json::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// `utils.capitalize`
fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(first) => first.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// `featurePropertyWithoutEndpoint`
fn property_without_endpoint(f: &Json) -> String {
    let p = property(f);
    match text(f, "endpoint") {
        Some(ep) if !ep.is_empty() => p[..p.len().saturating_sub(ep.len() + 1)].to_string(),
        _ => p.to_string(),
    }
}

/// `cleanName`
fn clean_name(n: &str) -> &str {
    n.strip_prefix("analog_in_")
        .or_else(|| n.strip_prefix("analog_out_"))
        .unwrap_or(n)
}

/// `stateValueTemplate`: reads `property` from the state, guarded against it being absent.
pub fn state_value_template(property: &str, body: Option<&str>) -> String {
    let default = format!("{{{{ value_json[\"{property}\"] }}}}");
    format!(
        "{{% if \"{property}\" in value_json %}}{}{{% endif %}}",
        body.unwrap_or(&default)
    )
}

/// `name` of an entity on an endpoint: `"<label> <endpoint>"` or the label.
fn label_on(e: &Json, endpoint: Option<&str>) -> String {
    match endpoint {
        Some(ep) => format!("{} {ep}", label(e)),
        None => label(e),
    }
}

fn object_id_on(base: &str, endpoint: Option<&str>) -> String {
    match endpoint {
        Some(ep) => format!("{base}_{ep}"),
        None => base.to_string(),
    }
}

fn endpoint_name_or_null(endpoint: Option<&str>) -> Json {
    endpoint.map_or(Json::Null, |ep| json!(capitalize(ep)))
}

fn opt(v: Option<&str>) -> Json {
    v.map_or(Json::Null, |s| json!(s))
}

/// Drops keys with `null` values the way `JSON.stringify` drops `undefined` ones (only for
/// placeholders that zigbee2mqtt leaves undefined).
fn drop_undefined(c: &mut Config, keys: &[&str]) {
    for k in keys {
        if c.payload.get(*k).is_some_and(Json::is_null) {
            c.remove(k);
        }
    }
}

/// `exposeToConfig` for one expose of a device.
pub fn expose_to_config(expose: &Json, all_exposes: &[Json], ctx: &Context<'_>) -> Vec<Config> {
    let mut entries: Vec<Config> = Vec::new();
    let endpoint = text(expose, "endpoint");
    let lk = lookup();
    match kind(expose) {
        "light" => {
            let has = |n: &str| feature(expose, n).is_some();
            if feature(expose, "state").is_none() {
                return entries;
            }
            let idx = |n: &str| features(expose).iter().position(|f| name(f) == n);
            let prefer_hs =
                matches!((idx("color_xy"), idx("color_hs")), (Some(xy), Some(hs)) if hs < xy);
            let mut c = Config::new(
                "light",
                object_id_on("light", endpoint),
                json!({
                    "name": endpoint_name_or_null(endpoint),
                    "brightness": has("brightness"),
                    "schema": "json",
                    "command_topic": true,
                    "brightness_scale": 254,
                    "command_topic_prefix": opt(endpoint),
                    "state_topic_postfix": opt(endpoint),
                }),
            );
            let mut modes = vec![];
            if has("color_xy") && !prefer_hs {
                modes.push("xy");
            }
            if (!has("color_xy") || prefer_hs) && has("color_hs") {
                modes.push("hs");
            }
            if has("color_temp") {
                modes.push("color_temp");
            }
            if modes.is_empty() {
                modes.push("brightness");
            }
            c.set("supported_color_modes", json!(modes));
            if let Some(ct) = feature_of(expose, "color_temp", "numeric") {
                if let Some(max) = ct.get("value_max") {
                    c.set("max_mireds", max.clone());
                }
                if let Some(min) = ct.get("value_min") {
                    c.set("min_mireds", min.clone());
                }
            }
            let mut effects: Vec<Json> = vec![];
            for e in all_exposes
                .iter()
                .filter(|e| kind(e) == "enum" && name(e) == "effect")
            {
                for v in values(e) {
                    if !effects.contains(&v) {
                        effects.push(v);
                    }
                }
            }
            if !effects.is_empty() {
                c.set("effect", true);
                c.set("effect_list", effects);
            }
            drop_undefined(&mut c, &["command_topic_prefix", "state_topic_postfix"]);
            entries.push(c);
        }
        "switch" => {
            let Some(state) = feature_of(expose, "state", "binary") else {
                return entries;
            };
            let prop = property(state);
            let mut c = Config::new(
                "switch",
                object_id_on("switch", endpoint),
                json!({
                    "name": endpoint_name_or_null(endpoint),
                    "payload_off": state.get("value_off"),
                    "payload_on": state.get("value_on"),
                    "value_template": state_value_template(prop, None),
                    "command_topic": true,
                    "command_topic_prefix": opt(endpoint),
                }),
            );
            if let Some(extra) = lk.config_switch.get(prop) {
                c.set("name", label(expose));
                c.set("command_topic_postfix", prop);
                c.set(
                    "state_off",
                    state.get("value_off").cloned().unwrap_or(Json::Null),
                );
                c.set(
                    "state_on",
                    state.get("value_on").cloned().unwrap_or(Json::Null),
                );
                c.object_id = prop.to_string();
                c.assign(Some(extra));
            }
            drop_undefined(&mut c, &["command_topic_prefix"]);
            entries.push(c);
        }
        "climate" => climate(expose, all_exposes, endpoint, &mut entries),
        "lock" => {
            let Some(state) = feature_of(expose, "state", "binary") else {
                return entries;
            };
            let mut c = Config::new(
                "lock",
                object_id_on("lock", endpoint),
                json!({
                    "name": endpoint_name_or_null(endpoint),
                    "command_topic_prefix": opt(endpoint),
                    "command_topic": true,
                    "value_template": state_value_template(property(state), None),
                    "state_locked": state.get("value_on"),
                    "state_unlocked": state.get("value_off"),
                    "command_topic_postfix": if endpoint.is_some() { json!(property(state)) } else { Json::Null },
                }),
            );
            drop_undefined(&mut c, &["command_topic_prefix"]);
            entries.push(c);
        }
        "cover" => cover(expose, all_exposes, endpoint, &mut entries),
        "fan" => fan(expose, endpoint, ctx, &mut entries),
        "binary" => {
            let prop = property(expose);
            let extra = lk.binary.get(name(expose));
            if access(expose) & ACCESS_SET != 0 {
                let value_on = expose.get("value_on").cloned().unwrap_or(Json::Null);
                let body = value_on.is_boolean().then(|| {
                    format!("{{% if value_json[\"{prop}\"] %}}true{{% else %}}false{{% endif %}}")
                });
                let mut c = Config::new(
                    "switch",
                    object_id_on(&format!("switch_{}", name(expose)), endpoint),
                    json!({
                        "name": label_on(expose, endpoint),
                        "value_template": state_value_template(prop, body.as_deref()),
                        "payload_on": js_string(&value_on),
                        "payload_off": js_string(expose.get("value_off").unwrap_or(&Json::Null)),
                        "command_topic": true,
                        "command_topic_prefix": opt(endpoint),
                        "command_topic_postfix": prop,
                    }),
                );
                c.assign(extra);
                drop_undefined(&mut c, &["command_topic_prefix"]);
                entries.push(c);
            } else {
                let mut c = Config::new(
                    "binary_sensor",
                    object_id_on(name(expose), endpoint),
                    json!({
                        "name": label_on(expose, endpoint),
                        "value_template": state_value_template(prop, None),
                        "payload_on": expose.get("value_on"),
                        "payload_off": expose.get("value_off"),
                    }),
                );
                c.assign(extra);
                entries.push(c);
            }
        }
        "numeric" => {
            let n = name(expose);
            let prop = property(expose);
            let unit = text(expose, "unit").filter(|u| !u.is_empty());
            if access(expose) & ACCESS_SET != 0 {
                let mut c = Config::new(
                    "number",
                    object_id_on(n, endpoint),
                    json!({
                        "name": label_on(expose, endpoint),
                        "value_template": state_value_template(prop, None),
                        "command_topic": true,
                        "command_topic_prefix": opt(endpoint),
                        "command_topic_postfix": prop,
                    }),
                );
                if let Some(u) = unit {
                    c.set("unit_of_measurement", u);
                }
                if truthy(expose.get("value_step")) {
                    c.set("step", expose["value_step"].clone());
                }
                c.assign(lk.numeric.get(clean_name(n)));
                match lk.numeric.get(n).and_then(|l| l.get("device_class")) {
                    Some(dc) if dc == "temperature" => c.set("device_class", dc.clone()),
                    _ => c.remove("device_class"),
                }
                for (from, to) in [("value_min", "min"), ("value_max", "max")] {
                    if let Some(v) = expose.get(from).filter(|v| !v.is_null()) {
                        c.set(to, v.clone());
                    }
                }
                drop_undefined(&mut c, &["command_topic_prefix"]);
                entries.push(c);
            } else {
                let extra = match unit {
                    Some("Wh" | "kWh") => {
                        Some(json!({"device_class": "energy", "state_class": "total_increasing"}))
                    }
                    Some("A" | "mA") => {
                        Some(json!({"device_class": "current", "state_class": "measurement"}))
                    }
                    Some("mW" | "W" | "kW") => {
                        Some(json!({"device_class": "power", "state_class": "measurement"}))
                    }
                    _ => None,
                };
                let key = if n == "voc" && matches!(unit, Some("ppb" | "ppm")) {
                    "voc_parts"
                } else {
                    clean_name(n)
                };
                let mut c = Config::new(
                    "sensor",
                    object_id_on(n, endpoint),
                    json!({
                        "name": label_on(expose, endpoint),
                        "value_template": state_value_template(prop, None),
                        "enabled_by_default": true,
                    }),
                );
                if let Some(u) = unit {
                    c.set("unit_of_measurement", u);
                }
                c.assign(lk.numeric.get(key));
                c.assign(extra.as_ref());
                if c.payload.get("device_class").is_some()
                    && !truthy(c.payload.get("unit_of_measurement"))
                {
                    c.remove("device_class");
                }
                if c.payload
                    .get("entity_category")
                    .is_some_and(|v| v == "config")
                {
                    c.set("entity_category", "diagnostic");
                }
                entries.push(c);
            }
        }
        "enum" => enumeration(expose, endpoint, ctx, &mut entries),
        "text" | "composite" | "list" => text_like(expose, endpoint, &mut entries),
        _ => {}
    }

    // Exposes with category 'config' or 'diagnostic' always get it.
    if let Some(category) =
        text(expose, "category").filter(|c| *c == "config" || *c == "diagnostic")
    {
        for e in &mut entries {
            e.set("entity_category", category);
        }
    }
    let ha = expose.get("homeassistant");
    for e in &mut entries {
        apply_expose_metadata(e, ha);
        if (e.kind == "binary_sensor" || e.kind == "sensor")
            && e.payload
                .get("entity_category")
                .is_some_and(|v| v == "config")
        {
            e.set("entity_category", "diagnostic");
        }
        if e.kind == "event" {
            e.remove("entity_category");
        }
        let explicit_name = ha.and_then(|h| h.get("name")).is_some();
        if e.payload.get("device_class").is_some() && !explicit_name {
            e.remove("name");
        }
    }
    entries
}

/// `applyHomeAssistantExposeMetadata`
fn apply_expose_metadata(e: &mut Config, ha: Option<&Json>) {
    let Some(ha) = ha.and_then(Json::as_object) else {
        return;
    };
    if let Some(t) = ha.get("type").and_then(Json::as_str) {
        e.kind = t.to_string();
    }
    for (from, to) in [
        ("schema", "schema"),
        ("entityCategory", "entity_category"),
        ("deviceClass", "device_class"),
        ("enabledByDefault", "enabled_by_default"),
        ("icon", "icon"),
        ("name", "name"),
    ] {
        if let Some(v) = ha.get(from) {
            e.set(to, v.clone());
        }
    }
    match ha.get("valueTemplate") {
        Some(Json::Null) => e.remove("value_template"),
        Some(v) => e.set("value_template", v.clone()),
        None => {}
    }
}

fn climate(expose: &Json, all_exposes: &[Json], endpoint: Option<&str>, entries: &mut Vec<Config>) {
    let numeric = |n: &str| feature_of(expose, n, "numeric");
    let enumf = |n: &str| feature_of(expose, n, "enum");
    let heating =
        numeric("occupied_heating_setpoint").or_else(|| numeric("current_heating_setpoint"));
    let cooling = numeric("occupied_cooling_setpoint");
    let Some(primary) = heating.or(cooling) else {
        return;
    };
    let (Some(min), Some(max)) = (primary.get("value_min"), primary.get("value_max")) else {
        return;
    };
    let Some(temperature) = feature(expose, "local_temperature") else {
        return;
    };
    let mut c = Config::new(
        "climate",
        object_id_on("climate", endpoint),
        json!({
            "name": endpoint_name_or_null(endpoint),
            "state_topic": false,
            "temperature_unit": "C",
            "temp_step": primary.get("value_step"),
            "min_temp": js_string(min),
            "max_temp": js_string(max),
            "current_temperature_topic": true,
            "current_temperature_template": state_value_template(property(temperature), None),
            "command_topic_prefix": opt(endpoint),
        }),
    );
    if let Some(mode) = enumf("system_mode") {
        let mut modes: Vec<Json> = values(mode).into_iter().filter(|v| v != "sleep").collect();
        let mp = property(mode);
        c.set("mode_state_topic", true);
        c.set("mode_state_template", state_value_template(mp, None));
        if modes.iter().any(|v| v == "emergency_heating") {
            let body = format!(
                "{{% set mode = value_json[\"{mp}\"] %}}{{{{ 'heat' if mode == 'emergency_heating' else mode }}}}"
            );
            c.set("mode_state_template", state_value_template(mp, Some(&body)));
            modes.retain(|v| v != "emergency_heating");
        }
        c.set("modes", modes);
        c.set("mode_command_topic", true);
    }
    if let Some(state) = feature(expose, "running_state") {
        let sp = property(state);
        let body = format!(
            "{{% set values = {{None:None,'idle':'idle','heat':'heating','cool':'cooling','fan_only':'fan'}} %}}{{{{ values[value_json[\"{sp}\"]] }}}}"
        );
        c.set("action_topic", true);
        c.set("action_template", state_value_template(sp, Some(&body)));
    }
    if let (Some(h), Some(cl)) = (heating, cooling) {
        c.set("temperature_low_command_topic", name(h));
        c.set(
            "temperature_low_state_template",
            state_value_template(property(h), None),
        );
        c.set("temperature_low_state_topic", true);
        c.set("temperature_high_command_topic", name(cl));
        c.set(
            "temperature_high_state_template",
            state_value_template(property(cl), None),
        );
        c.set("temperature_high_state_topic", true);
    } else {
        c.set("temperature_command_topic", name(primary));
        c.set(
            "temperature_state_template",
            state_value_template(property(primary), None),
        );
        c.set("temperature_state_topic", true);
    }
    for (feature_name, prefix) in [("fan_mode", "fan_mode"), ("swing_mode", "swing_mode")] {
        if let Some(f) = enumf(feature_name) {
            c.set(&format!("{prefix}s"), values(f));
            c.set(&format!("{prefix}_command_topic"), true);
            c.set(
                &format!("{prefix}_state_template"),
                state_value_template(property(f), None),
            );
            c.set(&format!("{prefix}_state_topic"), true);
        }
    }
    if let Some(preset) = enumf("preset") {
        c.set("preset_modes", values(preset));
        c.set("preset_mode_command_topic", "preset");
        c.set(
            "preset_mode_value_template",
            state_value_template(property(preset), None),
        );
        c.set("preset_mode_state_topic", true);
    }
    if let Some(cal) = numeric("local_temperature_calibration") {
        let mut e = Config::new(
            "number",
            object_id_on(name(cal), endpoint),
            json!({
                "name": label_on(cal, endpoint),
                "value_template": state_value_template(property(cal), None),
                "command_topic": true,
                "command_topic_prefix": opt(endpoint),
                "command_topic_postfix": property(cal),
                "device_class": "temperature_delta",
                "entity_category": "config",
            }),
        );
        if let Some(u) = text(cal, "unit").filter(|u| !u.is_empty()) {
            e.set("unit_of_measurement", u);
        }
        for (from, to) in [
            ("value_min", "min"),
            ("value_max", "max"),
            ("value_step", "step"),
        ] {
            if let Some(v) = cal.get(from).filter(|v| !v.is_null()) {
                e.set(to, v.clone());
            }
        }
        drop_undefined(&mut e, &["command_topic_prefix"]);
        entries.push(e);
    }
    if let Some(demand) = numeric("pi_heating_demand") {
        let mut e = Config::new(
            "sensor",
            object_id_on(name(demand), endpoint),
            json!({
                "name": label_on(demand, endpoint),
                "value_template": state_value_template(property(demand), None),
            }),
        );
        if let Some(u) = text(demand, "unit").filter(|u| !u.is_empty()) {
            e.set("unit_of_measurement", u);
        }
        e.set("icon", "mdi:radiator");
        if access(demand) & ACCESS_SET != 0 {
            e.kind = "number".into();
            e.set("command_topic", true);
            if let Some(ep) = endpoint {
                e.set("command_topic_prefix", ep);
            }
            e.set("command_topic_postfix", property(demand));
            e.set(
                "min",
                demand.get("value_min").cloned().unwrap_or(Json::Null),
            );
            e.set(
                "max",
                demand.get("value_max").cloned().unwrap_or(Json::Null),
            );
        } else {
            e.set("entity_category", "diagnostic");
        }
        entries.push(e);
    }
    if let Some(demand) = numeric("pi_cooling_demand") {
        let mut e = Config::new(
            "sensor",
            object_id_on(name(demand), endpoint),
            json!({
                "name": label_on(demand, endpoint),
                "value_template": state_value_template(property(demand), None),
            }),
        );
        if let Some(u) = text(demand, "unit").filter(|u| !u.is_empty()) {
            e.set("unit_of_measurement", u);
        }
        e.set("entity_category", "diagnostic");
        e.set("icon", "mdi:air-conditioner");
        entries.push(e);
    }
    let state_numeric = |n: &str| {
        all_exposes
            .iter()
            .find(|e| kind(e) == "numeric" && name(e) == n && access(e) & ACCESS_STATE != 0)
    };
    if let Some(local) = numeric("local_temperature")
        && state_numeric("temperature").is_none()
        && state_numeric("local_temperature").is_none()
    {
        let mut e = Config::new(
            "sensor",
            object_id_on(name(local), endpoint),
            json!({
                "name": label_on(local, endpoint),
                "value_template": state_value_template(property(local), None),
            }),
        );
        if let Some(u) = text(local, "unit").filter(|u| !u.is_empty()) {
            e.set("unit_of_measurement", u);
        }
        e.set("device_class", "temperature");
        e.set("state_class", "measurement");
        entries.push(e);
    }
    let humidities: Vec<&Json> = all_exposes
        .iter()
        .filter(|e| kind(e) == "numeric" && name(e) == "humidity" && access(e) & ACCESS_STATE != 0)
        .collect();
    let humidity = humidities
        .iter()
        .find(|e| text(e, "endpoint") == endpoint)
        .or_else(|| humidities.iter().find(|e| text(e, "endpoint").is_none()));
    if let Some(h) = humidity {
        c.set(
            "current_humidity_template",
            state_value_template(property(h), None),
        );
        c.set("current_humidity_topic", true);
    }
    drop_undefined(&mut c, &["command_topic_prefix", "temp_step"]);
    entries.push(c);
}

fn cover(expose: &Json, all_exposes: &[Json], endpoint: Option<&str>, entries: &mut Vec<Config>) {
    let Some(state) = feature(expose, "state") else {
        return;
    };
    let position = feature(expose, "position");
    let tilt = feature(expose, "tilt");
    let motor_state = all_exposes.iter().find(|e| {
        kind(e) == "enum"
            && (name(e) == "motor_state" || name(e) == "moving")
            && access(e) & ACCESS_STATE != 0
    });
    let running = all_exposes
        .iter()
        .find(|e| kind(e) == "binary" && name(e) == "running");
    let mut c = Config::new(
        "cover",
        object_id_on("cover", endpoint),
        json!({
            "name": endpoint_name_or_null(endpoint),
            "command_topic_prefix": opt(endpoint),
            "command_topic": true,
            "state_topic": true,
            "state_topic_postfix": opt(endpoint),
        }),
    );
    if let (Some(running), Some(position)) = (running, position) {
        let rp = property_without_endpoint(running);
        let pp = property_without_endpoint(position);
        c.set(
            "value_template",
            format!(
                "{{% if \"{rp}\" in value_json and value_json[\"{rp}\"] and \"{pp}\" in value_json %}} {{% if value_json[\"{pp}\"] > 0 %}} closing {{% else %}} opening {{% endif %}} {{% else %}} stopped {{% endif %}}"
            ),
        );
    }
    if let Some(motor) = motor_state {
        let msp = property_without_endpoint(motor);
        let sp = property_without_endpoint(state);
        let find = |lookup: &[&str]| {
            values(motor)
                .into_iter()
                .find(|v| lookup.contains(&js_string(v).to_lowercase().as_str()))
                .map(|v| js_string(&v))
        };
        if let (Some(opening), Some(closing), Some(stopped)) = (
            find(&COVER_OPENING_LOOKUP),
            find(&COVER_CLOSING_LOOKUP),
            find(&COVER_STOPPED_LOOKUP),
        ) {
            c.set("state_opening", opening.as_str());
            c.set("state_closing", closing.as_str());
            c.set("state_open", "OPEN");
            c.set("state_closed", "CLOSE");
            c.set("state_stopped", stopped.as_str());
            let position_value = position.map_or("none".to_string(), |p| {
                format!(
                    "value_json[\"{}\"] | default(none)",
                    property_without_endpoint(p)
                )
            });
            c.set(
                "value_template",
                format!(
                    "{{% set motor = value_json[\"{msp}\"] | default(none) %}}{{% set position = {position_value} %}}{{% set state = value_json[\"{sp}\"] | default(none) %}}{{% if (motor == \"{opening}\" and position != 100) or (motor == \"{closing}\" and position != 0) %}}{{{{ motor }}}}{{% elif position == 0 %}}CLOSE{{% elif position == 100 %}}OPEN{{% elif motor == \"{stopped}\" and position is not none %}}OPEN{{% elif state in [\"OPEN\", \"CLOSE\"] %}}{{{{ state }}}}{{% else %}}{stopped}{{% endif %}}"
                ),
            );
        }
    }
    if !c.payload.contains_key("value_template") {
        c.set(
            "value_template",
            state_value_template(&property_without_endpoint(state), None),
        );
        c.set("state_open", "OPEN");
        c.set("state_closed", "CLOSE");
        c.set("state_stopped", "STOP");
    }
    if position.is_none() && tilt.is_none() {
        c.set("optimistic", true);
    }
    if let Some(p) = position {
        c.set(
            "position_template",
            state_value_template(&property_without_endpoint(p), None),
        );
        c.set(
            "set_position_template",
            format!("{{ \"{}\": {{{{ position }}}} }}", property(p)),
        );
        c.set("set_position_topic", true);
        c.set("position_topic", true);
    }
    if let Some(t) = tilt {
        c.set("tilt_command_topic", true);
        c.set("tilt_status_topic", true);
        c.set(
            "tilt_status_template",
            state_value_template(&property_without_endpoint(t), None),
        );
    }
    drop_undefined(&mut c, &["command_topic_prefix", "state_topic_postfix"]);
    entries.push(c);
}

fn fan(expose: &Json, endpoint: Option<&str>, ctx: &Context<'_>, entries: &mut Vec<Config>) {
    let state_property = feature_of(expose, "state", "binary").map_or("state", property);
    let mut c = Config::new(
        "fan",
        object_id_on("fan", endpoint),
        json!({
            "name": endpoint_name_or_null(endpoint),
            "command_topic_prefix": opt(endpoint),
            "state_topic": true,
            "command_topic": true,
        }),
    );
    let mode = feature_of(expose, "mode", "enum");
    let speed = feature_of(expose, "speed", "numeric");
    if mode.is_some() == speed.is_some() {
        return; // fans are either mode- or speed-controlled
    }
    if let Some(mode) = mode {
        let mode_values: Vec<String> = values(mode).iter().map(js_string).collect();
        let mut speeds: Vec<&str> = vec!["off"];
        speeds.extend(
            [
                "low", "medium", "high", "1", "2", "3", "4", "5", "6", "7", "8", "9",
            ]
            .into_iter()
            .filter(|s| mode_values.iter().any(|v| v == s)),
        );
        let mut presets: Vec<&str> = ["on", "auto", "smart"]
            .into_iter()
            .filter(|s| mode_values.iter().any(|v| v == s))
            .collect();
        if ctx.model == "99432" {
            speeds = vec!["off", "low", "medium", "high", "on"];
            presets = vec!["smart"];
        }
        if presets.is_empty() {
            return;
        }
        let mp = property(mode);
        let percent_values = speeds
            .iter()
            .enumerate()
            .map(|(i, s)| format!("'{s}':{i}"))
            .collect::<Vec<_>>()
            .join(", ");
        let percent_commands = speeds
            .iter()
            .enumerate()
            .map(|(i, s)| format!("{i}:'{s}'"))
            .collect::<Vec<_>>()
            .join(", ");
        let preset_list = presets
            .iter()
            .map(|s| format!("'{s}'"))
            .collect::<Vec<_>>()
            .join(", ");
        let command = if endpoint.is_some() { mp } else { "fan_mode" };
        c.set("percentage_state_topic", true);
        c.set("percentage_command_topic", command);
        c.set(
            "percentage_value_template",
            state_value_template(
                mp,
                Some(&format!(
                    "{{{{ {{{percent_values}}}[value_json[\"{mp}\"]] | default('None') }}}}"
                )),
            ),
        );
        c.set(
            "percentage_command_template",
            format!("{{{{ {{{percent_commands}}}[value] | default('') }}}}"),
        );
        c.set("speed_range_min", 1);
        c.set("speed_range_max", speeds.len() - 1);
        c.set("preset_mode_state_topic", true);
        c.set("preset_mode_command_topic", command);
        c.set(
            "preset_mode_value_template",
            state_value_template(
                mp,
                Some(&format!(
                    "{{{{ value_json[\"{mp}\"] if value_json[\"{mp}\"] in [{preset_list}] else 'None' }}}}"
                )),
            ),
        );
        c.set("preset_modes", presets);
        let state = if endpoint.is_some() {
            state_property
        } else {
            "fan_state"
        };
        c.set("state_value_template", state_value_template(state, None));
        c.set("command_topic_postfix", state);
    } else if let Some(speed) = speed {
        let sp = property(speed);
        c.set("percentage_state_topic", true);
        c.set(
            "percentage_command_topic",
            if endpoint.is_some() { sp } else { "speed" },
        );
        c.set("percentage_value_template", state_value_template(sp, None));
        c.set("percentage_command_template", "{{ value | default('') }}");
        c.set(
            "speed_range_min",
            speed.get("value_min").cloned().unwrap_or(Json::Null),
        );
        c.set(
            "speed_range_max",
            speed.get("value_max").cloned().unwrap_or(Json::Null),
        );
        let state = if endpoint.is_some() {
            state_property
        } else {
            "state"
        };
        c.set("state_value_template", state_value_template(state, None));
        c.set("command_topic_postfix", state);
    }
    drop_undefined(&mut c, &["command_topic_prefix"]);
    entries.push(c);
}

fn enumeration(
    expose: &Json,
    endpoint: Option<&str>,
    ctx: &Context<'_>,
    entries: &mut Vec<Config>,
) {
    let prop = property(expose);
    let lk = lookup();
    let extra = lk.enumeration.get(name(expose));
    let acc = access(expose);
    if prop == "action" {
        if ctx.experimental_event_entities && acc & ACCESS_STATE != 0 && acc & ACCESS_SET == 0 {
            let mut c = Config::new(
                "event",
                prop,
                json!({
                    "name": label_on(expose, endpoint),
                    "state_topic": true,
                    "event_types": action_event_types(&values(expose)),
                    "value_template": action_value_template(),
                }),
            );
            c.assign(extra);
            entries.push(c);
        }
        if !ctx.legacy_action_sensor {
            return;
        }
    }
    let value_template = (acc & ACCESS_STATE != 0).then(|| state_value_template(prop, None));
    let vals = values(expose);
    if acc & ACCESS_SET != 0 && vals.len() == 1 {
        let mut c = Config::new(
            "button",
            prop,
            json!({
                "name": label_on(expose, endpoint),
                "state_topic": false,
                "command_topic_prefix": opt(endpoint),
                "command_topic": true,
                "command_topic_postfix": prop,
                "payload_press": js_string(&vals[0]),
            }),
        );
        c.assign(extra);
        drop_undefined(&mut c, &["command_topic_prefix"]);
        entries.push(c);
        return;
    }
    if acc & ACCESS_SET != 0 {
        let mut c = Config::new(
            "select",
            prop,
            json!({
                "name": label_on(expose, endpoint),
                "value_template": value_template,
                "state_topic": acc & ACCESS_STATE != 0,
                "command_topic_prefix": opt(endpoint),
                "command_topic": true,
                "command_topic_postfix": prop,
                "options": vals.iter().map(js_string).collect::<Vec<_>>(),
            }),
        );
        c.assign(extra);
        drop_undefined(&mut c, &["command_topic_prefix", "value_template"]);
        entries.push(c);
        return;
    }
    if acc & ACCESS_STATE != 0 {
        let mut c = Config::new(
            "sensor",
            prop,
            json!({
                "name": label_on(expose, endpoint),
                "value_template": value_template,
            }),
        );
        if prop == "action" {
            c.set("entity_category", "diagnostic");
        }
        c.assign(extra);
        entries.push(c);
    }
}

fn text_like(expose: &Json, endpoint: Option<&str>, entries: &mut Vec<Config>) {
    let lk = lookup();
    let acc = access(expose);
    let prop = property(expose);
    if kind(expose) == "composite" && name(expose) == "warning" && acc & ACCESS_SET != 0 {
        let mut c = Config::new(
            "siren",
            object_id_on("siren", endpoint),
            json!({
                "name": endpoint_name_or_null(endpoint),
                "command_topic": true,
                "command_topic_prefix": opt(endpoint),
                "state_topic": false,
                "optimistic": true,
            }),
        );
        if let Some(mode) = feature_of(expose, "mode", "enum") {
            let tones: Vec<Json> = values(mode).into_iter().filter(|v| v != "stop").collect();
            if !tones.is_empty() {
                c.set("available_tones", tones);
            }
        }
        if feature_of(expose, "level", "enum").is_some() {
            c.set("support_volume_set", true);
        }
        if feature_of(expose, "duration", "numeric").is_some() {
            c.set("support_duration", true);
        }
        let level = "{% if volume_level is defined %}{% if volume_level | float <= 0.25 %}low{% elif volume_level | float <= 0.5 %}medium{% elif volume_level | float <= 0.75 %}high{% else %}very_high{% endif %}{% else %}medium{% endif %}";
        c.set(
            "command_template",
            format!(
                "{{\"warning\": {{\"mode\": \"{{{{ tone | default('emergency') }}}}\", \"level\": \"{level}\", \"duration\": {{{{ duration | default(10) }}}}}}}}"
            ),
        );
        c.set(
            "command_off_template",
            "{\"warning\": {\"mode\": \"stop\"}}",
        );
        drop_undefined(&mut c, &["command_topic_prefix"]);
        entries.push(c);
        return;
    }
    if kind(expose) == "text" && acc & ACCESS_SET != 0 {
        let mut c = Config::new(
            "text",
            prop,
            json!({
                "name": label_on(expose, endpoint),
                "state_topic": acc & ACCESS_STATE != 0,
                "value_template": state_value_template(prop, None),
                "command_topic_prefix": opt(endpoint),
                "command_topic": true,
                "command_topic_postfix": prop,
            }),
        );
        c.assign(lk.list.get(name(expose)));
        drop_undefined(&mut c, &["command_topic_prefix"]);
        entries.push(c);
        return;
    }
    if acc & ACCESS_STATE != 0 {
        let body = format!(
            "{{{{ value_json[\"{prop}\"] | default('',True) | string | truncate(254, True, '', 0) }}}}"
        );
        let mut c = Config::new(
            "sensor",
            prop,
            json!({
                "name": label_on(expose, endpoint),
                "value_template": state_value_template(prop, Some(&body)),
            }),
        );
        c.assign(lk.list.get(name(expose)));
        entries.push(c);
    }
}

// --- actions ----------------------------------------------------------------------------------

/// `parseActionValue(...).action`: the event type of an action value, matching
/// [`ACTION_PATTERNS`] by hand (no regex engine in the binary).
fn action_event_type(action: &str) -> String {
    let alnum = |s: &str| {
        !s.is_empty()
            && s.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    };
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    // <button>_<press|hold|single|double>[_release], button = (button_)?[a-z0-9]+
    for rest in [Some(action), action.strip_prefix("button_")]
        .into_iter()
        .flatten()
    {
        if let Some((button, a)) = rest.split_once('_')
            && alnum(button)
        {
            let base = a.strip_suffix("_release").unwrap_or(a);
            if ["press", "hold", "single", "double"].contains(&base) {
                return a.to_string();
            }
        }
    }
    // <recall|scene>_<n>
    for a in ["recall", "scene"] {
        if action
            .strip_prefix(a)
            .and_then(|r| r.strip_prefix('_'))
            .is_some_and(digits)
        {
            return a.to_string();
        }
    }
    // region_<1..10>_<enter|leave|occupied|unoccupied>
    if let Some((region, a)) = action
        .strip_prefix("region_")
        .and_then(|r| r.split_once('_'))
        && digits(region)
        && (1..=10).contains(&region.parse::<u32>().unwrap_or(0))
        && !region.starts_with('0')
        && ["enter", "leave", "occupied", "unoccupied"].contains(&a)
    {
        return format!("region_{a}");
    }
    // dial_rotate_<left|right>_<step|slow|fast>
    if let Some((direction, speed)) = action
        .strip_prefix("dial_rotate_")
        .and_then(|r| r.split_once('_'))
        && ["left", "right"].contains(&direction)
        && ["step", "slow", "fast"].contains(&speed)
    {
        return "dial_rotate".into();
    }
    // <brightness|color_temperature|color_saturation|color_hue>_step[_up|_down]
    for a in [
        "brightness_step",
        "color_temperature_step",
        "color_saturation_step",
        "color_hue_step",
    ] {
        if let Some(r) = action.strip_prefix(a)
            && (r.is_empty() || r == "_up" || r == "_down")
        {
            return a.to_string();
        }
    }
    // wildcard actions keep their `*`, which `prepareActionEventTypes` filters out
    action.to_string()
}

/// `prepareActionEventTypes`
fn action_event_types(values: &[Json]) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for v in values {
        let t = action_event_type(&js_string(v));
        if !t.contains('*') && !out.contains(&t) {
            out.push(t);
        }
    }
    out
}

/// `getActionValueTemplate`
fn action_value_template() -> String {
    let patterns = ACTION_PATTERNS
        .iter()
        .map(|p| {
            let groups = p
                .match_indices("(?<")
                .map(|(i, _)| {
                    let rest = &p[i + 3..];
                    format!("\"{}\"", &rest[..rest.find('>').unwrap_or(0)])
                })
                .collect::<Vec<_>>()
                .join(", ");
            format!(
                "{{\"pattern\": '{}', \"groups\": [{groups}]}}",
                p.replace("?<", "?P<")
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    format!(
        "{{% set patterns = [\n{patterns}\n] %}}\n{{% set action_value = value_json.action|default('') %}}\n{{% set ns = namespace(r=[('action', action_value)]) %}}\n{{% for p in patterns %}}\n  {{% set m = action_value|regex_findall(p.pattern) %}}\n  {{% if m[0] is undefined %}}{{% continue %}}{{% endif %}}\n  {{% for key, value in zip(p.groups, m[0]) %}}\n    {{% set ns.r = ns.r|rejectattr(0, 'eq', key)|list + [(key, value)] %}}\n  {{% endfor %}}\n{{% endfor %}}\n{{% if (ns.r|selectattr(0, 'eq', 'actionPrefix')|first) is defined %}}\n  {{% set ns.r = ns.r|rejectattr(0, 'eq', 'action')|list + [('action', ns.r|selectattr(0, 'eq', 'actionPrefix')|map(attribute=1)|first + ns.r|selectattr(0, 'eq', 'action')|map(attribute=1)|first)] %}}\n{{% endif %}}\n{{% set ns.r = ns.r + [('event_type', ns.r|selectattr(0, 'eq', 'action')|map(attribute=1)|first)] %}}\n{{{{dict.from_keys(ns.r|rejectattr(0, 'in', ('action', 'actionPrefix'))|reject('eq', ('event_type', None))|reject('eq', ('event_type', '')))|to_json}}}}"
    )
}

// --- bridge -----------------------------------------------------------------------------------

/// `settings.LOG_LEVELS`
const LOG_LEVELS: [&str; 4] = ["error", "warning", "info", "debug"];

/// The bridge's own entities (`getBridgeEntity`); `bridge_topic` is `<base_topic>/bridge`.
pub fn bridge_configs(bridge_topic: &str) -> Vec<Config> {
    vec![
        Config::new(
            "binary_sensor",
            "connection_state",
            json!({
                "name": "Connection state",
                "device_class": "connectivity",
                "entity_category": "diagnostic",
                "state_topic": true,
                "state_topic_postfix": "state",
                "value_template": "{{ value_json.state }}",
                "payload_on": "online",
                "payload_off": "offline",
                "availability": false,
            }),
        ),
        Config::new(
            "binary_sensor",
            "restart_required",
            json!({
                "name": "Restart required",
                "device_class": "problem",
                "entity_category": "diagnostic",
                "enabled_by_default": false,
                "state_topic": true,
                "state_topic_postfix": "info",
                "value_template": "{{ value_json.restart_required }}",
                "payload_on": true,
                "payload_off": false,
            }),
        ),
        Config::new(
            "button",
            "restart",
            json!({
                "name": "Restart",
                "device_class": "restart",
                "state_topic": false,
                "command_topic": format!("{bridge_topic}/request/restart"),
                "payload_press": "",
            }),
        ),
        Config::new(
            "select",
            "log_level",
            json!({
                "name": "Log level",
                "entity_category": "config",
                "state_topic": true,
                "state_topic_postfix": "info",
                "value_template": "{{ value_json.log_level | lower }}",
                "command_topic": format!("{bridge_topic}/request/options"),
                "command_template": "{\"options\": {\"advanced\": {\"log_level\": \"{{ value }}\" } } }",
                "options": LOG_LEVELS,
            }),
        ),
        Config::new(
            "sensor",
            "version",
            json!({
                "name": "Version",
                "icon": "mdi:zigbee",
                "entity_category": "diagnostic",
                "state_topic": true,
                "state_topic_postfix": "info",
                "value_template": "{{ value_json.version }}",
            }),
        ),
        Config::new(
            "sensor",
            "coordinator_version",
            json!({
                "name": "Coordinator version",
                "icon": "mdi:chip",
                "entity_category": "diagnostic",
                "enabled_by_default": false,
                "state_topic": true,
                "state_topic_postfix": "info",
                "value_template": "{{ value_json.coordinator.meta.revision }}",
            }),
        ),
        Config::new(
            "sensor",
            "network_map",
            json!({
                "name": "Network map",
                "entity_category": "diagnostic",
                "enabled_by_default": false,
                "state_topic": true,
                "state_topic_postfix": "response/networkmap",
                "value_template": "{{ now().strftime('%Y-%m-%d %H:%M:%S') }}",
                "json_attributes_topic": format!("{bridge_topic}/response/networkmap"),
                "json_attributes_template": "{{ value_json.data.value | tojson }}",
            }),
        ),
        Config::new(
            "switch",
            "permit_join",
            json!({
                "name": "Permit join",
                "icon": "mdi:human-greeting-proximity",
                "state_topic": true,
                "state_topic_postfix": "info",
                "value_template": "{{ value_json.permit_join | lower }}",
                "command_topic": format!("{bridge_topic}/request/permit_join"),
                "state_on": "true",
                "state_off": "false",
                "payload_on": "{\"time\": 254}",
                "payload_off": "{\"time\": 0}",
            }),
        ),
    ]
}

/// The `last_seen` diagnostic sensor (when `advanced.last_seen` is not `disable`).
pub fn last_seen_config(last_seen: &str) -> Config {
    let mut c = Config::new(
        "sensor",
        "last_seen",
        json!({
            "name": "Last seen",
            "value_template": state_value_template("last_seen", None),
            "icon": "mdi:clock",
            "enabled_by_default": false,
            "entity_category": "diagnostic",
        }),
    );
    if last_seen.starts_with("ISO_8601") {
        c.set("device_class", "timestamp");
    }
    c
}

/// The firmware `update` entity of devices that support OTA.
pub fn update_config(base_topic: &str, ieee: &str) -> Config {
    Config::new(
        "update",
        "update",
        json!({
            "name": null,
            "entity_picture": "https://github.com/Koenkk/zigbee2mqtt/raw/master/images/logo.png",
            "state_topic": true,
            "device_class": "firmware",
            "entity_category": "config",
            "command_topic": format!("{base_topic}/bridge/request/device/ota_update/update"),
            "payload_install": format!("{{\"id\": \"{ieee}\"}}"),
            "value_template": state_value_template("update", Some("{\"latest_version\":\"{{ value_json['update']['latest_version'] }}\",\"installed_version\":\"{{ value_json['update']['installed_version'] }}\",\"update_percentage\":{{ value_json['update'].get('progress', 'null') }},\"in_progress\":{{ (value_json['update'].get('state') == 'updating')|lower }}}")),
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> Context<'static> {
        Context {
            legacy_action_sensor: false,
            experimental_event_entities: false,
            model: "TEST",
        }
    }

    fn configs(expose: Json) -> Vec<Config> {
        expose_to_config(&expose, std::slice::from_ref(&expose), &ctx())
    }

    #[test]
    fn templates() {
        assert_eq!(
            state_value_template("battery", None),
            "{% if \"battery\" in value_json %}{{ value_json[\"battery\"] }}{% endif %}"
        );
    }

    #[test]
    fn numeric_sensor_with_device_class_loses_name() {
        let c = configs(
            json!({"type": "numeric", "name": "temperature", "label": "Temperature", "property": "temperature", "access": 1, "unit": "°C"}),
        );
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].kind, "sensor");
        assert_eq!(c[0].object_id, "temperature");
        assert_eq!(
            Json::Object(c[0].payload.clone()),
            json!({
                "value_template": "{% if \"temperature\" in value_json %}{{ value_json[\"temperature\"] }}{% endif %}",
                "enabled_by_default": true,
                "unit_of_measurement": "°C",
                "device_class": "temperature",
                "state_class": "measurement",
            })
        );
    }

    #[test]
    fn linkquality_is_a_diagnostic_sensor() {
        let c = configs(
            json!({"type": "numeric", "name": "linkquality", "label": "Linkquality", "property": "linkquality", "access": 1, "unit": "lqi", "category": "diagnostic"}),
        );
        let p = &c[0].payload;
        assert_eq!(p["entity_category"], "diagnostic");
        assert_eq!(p["name"], "Linkquality");
        assert_eq!(p["enabled_by_default"], false, "lookup disables it");
    }

    #[test]
    fn settable_binary_is_a_switch() {
        let c = configs(
            json!({"type": "binary", "name": "child_lock", "label": "Child lock", "property": "child_lock", "access": 7, "value_on": "LOCK", "value_off": "UNLOCK"}),
        );
        assert_eq!(
            (c[0].kind.as_str(), c[0].object_id.as_str()),
            ("switch", "switch_child_lock")
        );
        let p = &c[0].payload;
        assert_eq!(p["payload_on"], "LOCK");
        assert_eq!(p["command_topic_postfix"], "child_lock");
        assert_eq!(p["entity_category"], "config");
        assert!(!p.contains_key("command_topic_prefix"));
    }

    #[test]
    fn contact_binary_sensor() {
        let c = configs(
            json!({"type": "binary", "name": "contact", "label": "Contact", "property": "contact", "access": 1, "value_on": false, "value_off": true}),
        );
        assert_eq!(c[0].kind, "binary_sensor");
        assert_eq!(c[0].payload["device_class"], "door");
        assert_eq!(c[0].payload["payload_on"], false);
        assert!(!c[0].payload.contains_key("name"));
    }

    #[test]
    fn light_with_color_and_effects() {
        let light = json!({"type": "light", "features": [
            {"type": "binary", "name": "state", "property": "state", "access": 7, "value_on": "ON", "value_off": "OFF"},
            {"type": "numeric", "name": "brightness", "property": "brightness", "access": 7},
            {"type": "numeric", "name": "color_temp", "property": "color_temp", "access": 7, "value_min": 153, "value_max": 500},
            {"type": "composite", "name": "color_xy", "property": "color", "access": 7},
            {"type": "composite", "name": "color_hs", "property": "color", "access": 7},
        ]});
        let effect = json!({"type": "enum", "name": "effect", "property": "effect", "access": 2, "values": ["blink", "breathe"]});
        let c = expose_to_config(&light, &[light.clone(), effect], &ctx());
        assert_eq!(
            (c[0].kind.as_str(), c[0].object_id.as_str()),
            ("light", "light")
        );
        let p = Json::Object(c[0].payload.clone());
        assert_eq!(
            p,
            json!({
                "name": null, "brightness": true, "schema": "json", "command_topic": true,
                "brightness_scale": 254, "supported_color_modes": ["xy", "color_temp"],
                "max_mireds": 500, "min_mireds": 153, "effect": true, "effect_list": ["blink", "breathe"],
            })
        );
    }

    #[test]
    fn endpoint_switch() {
        let c = configs(json!({"type": "switch", "endpoint": "l1", "features": [
            {"type": "binary", "name": "state", "property": "state_l1", "endpoint": "l1", "access": 7, "value_on": "ON", "value_off": "OFF"}]}));
        assert_eq!(c[0].object_id, "switch_l1");
        assert_eq!(c[0].payload["name"], "L1");
        assert_eq!(c[0].payload["command_topic_prefix"], "l1");
    }

    #[test]
    fn enums() {
        let select = configs(
            json!({"type": "enum", "name": "power_on_behavior", "label": "Power-on behavior", "property": "power_on_behavior", "access": 7, "values": ["off", "on", "previous"]}),
        );
        assert_eq!(select[0].kind, "select");
        assert_eq!(
            select[0].payload["options"],
            json!(["off", "on", "previous"])
        );
        assert_eq!(select[0].payload["entity_category"], "config");
        let action = configs(
            json!({"type": "enum", "name": "action", "label": "Action", "property": "action", "access": 1, "values": ["single"]}),
        );
        assert!(
            action.is_empty(),
            "actions are device triggers unless legacy/event entities"
        );
        let button = configs(
            json!({"type": "enum", "name": "identify", "label": "Identify", "property": "identify", "access": 2, "values": ["identify"]}),
        );
        assert_eq!(
            (
                button[0].kind.as_str(),
                button[0].payload["payload_press"].as_str()
            ),
            ("button", Some("identify"))
        );
    }

    #[test]
    fn action_event_entities() {
        let ctx = Context {
            experimental_event_entities: true,
            ..ctx()
        };
        let e = json!({"type": "enum", "name": "action", "label": "Action", "property": "action", "access": 1, "values": ["button_1_single", "button_2_single", "recall_1", "recall_*", "on"]});
        let c = expose_to_config(&e, std::slice::from_ref(&e), &ctx);
        assert_eq!(c[0].kind, "event");
        assert_eq!(
            c[0].payload["event_types"],
            json!(["single", "recall", "on"])
        );
        assert!(
            c[0].payload["value_template"]
                .as_str()
                .unwrap()
                .contains("(?P<button>")
        );
    }

    #[test]
    fn action_patterns() {
        for (value, event) in [
            ("button_1_single", "single"),
            ("button_single", "single"),
            ("left_press_release", "press_release"),
            ("1_double", "double"),
            ("recall_12", "recall"),
            ("scene_3", "scene"),
            ("region_10_enter", "region_enter"),
            ("region_11_enter", "region_11_enter"),
            ("dial_rotate_left_fast", "dial_rotate"),
            ("brightness_step_up", "brightness_step"),
            ("color_hue_step", "color_hue_step"),
            ("on", "on"),
            ("brightness_move_up", "brightness_move_up"),
            ("recall_*", "recall_*"),
        ] {
            assert_eq!(action_event_type(value), event, "{value}");
        }
    }

    #[test]
    fn expose_metadata_overrides() {
        let c = configs(
            json!({"type": "numeric", "name": "power", "label": "Power", "property": "power", "access": 1, "unit": "W", "homeassistant": {"name": null, "entityCategory": "diagnostic"}}),
        );
        assert_eq!(
            c[0].payload["name"],
            Json::Null,
            "explicit name is kept with a device class"
        );
        assert_eq!(c[0].payload["device_class"], "power");
        assert_eq!(c[0].payload["entity_category"], "diagnostic");
    }
}
