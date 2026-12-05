//! Discovery configs from exposes: a port of zigbee2mqtt's `exposeToConfig` (and the bridge
//! entities of `getBridgeEntity`), working on the exposes' JSON form, which is exactly what
//! zigbee2mqtt works on.
//!
//! A config's `payload` still contains zigbee2mqtt's placeholders (`command_topic: true`,
//! `command_topic_prefix`, `state_topic_postfix`, ...); [`super::Discovery::discover`] turns
//! them into topics.

mod action;
mod basic;
mod bridge;
mod climate;
mod cover;
mod enumeration;
mod fan;
mod text;

use basic::{binary, light, lock, numeric, switch};
pub use bridge::{bridge_configs, last_seen_config, scene_config, update_config};
use climate::climate;
use cover::cover;
use enumeration::enumeration;
use fan::fan;
use text::text_like;

use std::sync::OnceLock;

use serde_json::{Map, Value as Json, json};

use crate::js;
use crate::util::capitalize;

pub(crate) const ACCESS_STATE: i64 = 0b001;

pub(crate) const ACCESS_SET: i64 = 0b010;

/// zigbee2mqtt's `*_DISCOVERY_LOOKUP` tables (extracted from zigbee2mqtt 2.14.3).
pub(crate) struct Lookup {
    config_switch: Map<String, Json>,
    binary: Map<String, Json>,
    numeric: Map<String, Json>,
    enumeration: Map<String, Json>,
    list: Map<String, Json>,
}

pub(crate) fn lookup() -> &'static Lookup {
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
    /// For configs made from a device expose: the expose's endpoint name (`Some(None)` for the
    /// default endpoint). Used to find the member entities of groups.
    pub endpoint: Option<Option<String>>,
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
            endpoint: None,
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

pub(crate) fn text<'a>(e: &'a Json, key: &str) -> Option<&'a str> {
    e.get(key).and_then(Json::as_str)
}

pub(crate) fn name(e: &Json) -> &str {
    text(e, "name").unwrap_or_default()
}

pub(crate) fn kind(e: &Json) -> &str {
    text(e, "type").unwrap_or_default()
}

pub(crate) fn label(e: &Json) -> String {
    text(e, "label").unwrap_or_default().to_string()
}

pub(crate) fn property(e: &Json) -> &str {
    text(e, "property").unwrap_or_default()
}

pub(crate) fn access(e: &Json) -> i64 {
    e.get("access").and_then(Json::as_i64).unwrap_or(0)
}

pub(crate) fn features(e: &Json) -> &[Json] {
    e.get("features")
        .and_then(Json::as_array)
        .map_or(&[], Vec::as_slice)
}

pub(crate) fn feature<'a>(e: &'a Json, feature_name: &str) -> Option<&'a Json> {
    features(e).iter().find(|f| name(f) == feature_name)
}

pub(crate) fn feature_of<'a>(
    e: &'a Json,
    feature_name: &str,
    feature_kind: &str,
) -> Option<&'a Json> {
    features(e)
        .iter()
        .find(|f| kind(f) == feature_kind && name(f) == feature_name)
}

pub(crate) fn values(e: &Json) -> Vec<Json> {
    e.get("values")
        .and_then(Json::as_array)
        .cloned()
        .unwrap_or_default()
}

/// `featurePropertyWithoutEndpoint`
pub(crate) fn property_without_endpoint(f: &Json) -> String {
    let p = property(f);
    match text(f, "endpoint") {
        Some(ep) if !ep.is_empty() => p[..p.len().saturating_sub(ep.len() + 1)].to_string(),
        _ => p.to_string(),
    }
}

/// `cleanName`
pub(crate) fn clean_name(n: &str) -> &str {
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
pub(crate) fn label_on(e: &Json, endpoint: Option<&str>) -> String {
    match endpoint {
        Some(ep) => format!("{} {ep}", label(e)),
        None => label(e),
    }
}

pub(crate) fn object_id_on(base: &str, endpoint: Option<&str>) -> String {
    match endpoint {
        Some(ep) => format!("{base}_{ep}"),
        None => base.to_string(),
    }
}

pub(crate) fn endpoint_name_or_null(endpoint: Option<&str>) -> Json {
    endpoint.map_or(Json::Null, |ep| json!(capitalize(ep)))
}

pub(crate) fn opt(v: Option<&str>) -> Json {
    v.map_or(Json::Null, |s| json!(s))
}

/// Drops keys with `null` values the way `JSON.stringify` drops `undefined` ones (only for
/// placeholders that zigbee2mqtt leaves undefined).
pub(crate) fn drop_undefined(c: &mut Config, keys: &[&str]) {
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
        "light" => light(
            std::slice::from_ref(expose),
            all_exposes,
            endpoint,
            &mut entries,
        ),
        "switch" => switch(expose, endpoint, false, lk, &mut entries),
        "climate" => climate(expose, all_exposes, endpoint, &mut entries),
        "lock" => lock(expose, endpoint, &mut entries),
        "cover" => cover(
            std::slice::from_ref(expose),
            all_exposes,
            endpoint,
            false,
            &mut entries,
        ),
        "fan" => fan(expose, endpoint, ctx, &mut entries),
        "binary" => binary(expose, endpoint, lk, &mut entries),
        "numeric" => numeric(expose, endpoint, lk, &mut entries),
        "enum" => enumeration(expose, endpoint, ctx, &mut entries),
        "text" | "composite" | "list" => text_like(expose, endpoint, &mut entries),
        _ => {}
    }
    finish(expose, &mut entries);
    for e in &mut entries {
        e.endpoint = Some(endpoint.map(String::from));
    }
    entries
}

/// The expose types a group is discovered with (`GROUP_SUPPORTED_TYPES`).
pub const GROUP_SUPPORTED_TYPES: [&str; 4] = ["light", "switch", "lock", "cover"];

/// The key a group's member exposes are collected under (`getConfigs`): the type, plus the
/// state property for switches, locks and covers on an endpoint (a device can have several).
pub fn group_expose_key(expose: &Json) -> Option<String> {
    let k = kind(expose);
    if !GROUP_SUPPORTED_TYPES.contains(&k) {
        return None;
    }
    let mut key = k.to_string();
    if k != "light" && text(expose, "endpoint").is_some_and(|ep| !ep.is_empty()) {
        key.push_str(&property_without_endpoint(feature(expose, "state")?));
    }
    Some(key)
}

/// `exposeToConfig` for a group: `exposes` are the members' exposes of one
/// [`group_expose_key`], `all_exposes` all exposes of the members.
pub fn group_exposes_to_config(exposes: &[Json], all_exposes: &[Json]) -> Vec<Config> {
    let mut entries: Vec<Config> = Vec::new();
    let Some(first) = exposes.first() else {
        return entries;
    };
    match kind(first) {
        "light" => light(exposes, all_exposes, None, &mut entries),
        "switch" => switch(first, None, true, lookup(), &mut entries),
        "lock" => lock(first, None, &mut entries),
        "cover" => cover(exposes, all_exposes, None, true, &mut entries),
        _ => {}
    }
    finish(first, &mut entries);
    entries
}

/// The end of `exposeToConfig`: categories and the expose's Home Assistant metadata.
fn finish(expose: &Json, entries: &mut [Config]) {
    // Exposes with category 'config' or 'diagnostic' always get it.
    if let Some(category) =
        text(expose, "category").filter(|c| *c == "config" || *c == "diagnostic")
    {
        for e in entries.iter_mut() {
            e.set("entity_category", category);
        }
    }
    let ha = expose.get("homeassistant");
    for e in entries.iter_mut() {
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

/// [`js::truthy`] of an optional value (missing is false).
pub(crate) fn is_truthy(v: Option<&Json>) -> bool {
    v.is_some_and(js::truthy)
}

#[cfg(test)]
mod tests {
    use super::action::action_event_type;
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
    fn group_configs_merge_the_members() {
        let state = |ep: Option<&str>| {
            let prop = ep.map_or("state".to_string(), |e| format!("state_{e}"));
            json!({"type": "binary", "name": "state", "property": prop, "endpoint": ep, "access": 7, "value_on": "ON", "value_off": "OFF"})
        };
        let xy = json!({"type": "light", "features": [state(None),
            {"type": "numeric", "name": "color_temp", "property": "color_temp", "access": 7, "value_min": 153, "value_max": 500},
            {"type": "composite", "name": "color_xy", "property": "color", "access": 7},
            {"type": "composite", "name": "color_hs", "property": "color", "access": 7}]});
        let hs = json!({"type": "light", "features": [state(None),
            {"type": "numeric", "name": "brightness", "property": "brightness", "access": 7},
            {"type": "numeric", "name": "color_temp", "property": "color_temp", "access": 7, "value_min": 200, "value_max": 454},
            {"type": "composite", "name": "color_hs", "property": "color", "access": 7},
            {"type": "composite", "name": "color_xy", "property": "color", "access": 7}]});
        let c = group_exposes_to_config(&[xy.clone(), hs.clone()], &[xy, hs]);
        let p = &c[0].payload;
        assert_eq!(
            p["supported_color_modes"],
            json!(["hs", "color_temp"]),
            "one light prefers HS"
        );
        assert_eq!(
            (&p["min_mireds"], &p["max_mireds"]),
            (&json!(200), &json!(454))
        );
        assert_eq!(p["brightness"], true);
        assert!(c[0].endpoint.is_none());

        let switch = json!({"type": "switch", "endpoint": "l2", "features": [state(Some("l2"))]});
        assert_eq!(group_expose_key(&switch).as_deref(), Some("switchstate"));
        let c =
            group_exposes_to_config(std::slice::from_ref(&switch), std::slice::from_ref(&switch));
        assert_eq!(c[0].object_id, "switch");
        assert_eq!(c[0].payload["name"], Json::Null);
        assert_eq!(
            c[0].payload["value_template"],
            state_value_template("state", None)
        );
        assert!(!c[0].payload.contains_key("command_topic_prefix"));

        let cover = json!({"type": "cover", "endpoint": "left", "features": [state(Some("left")),
            {"type": "numeric", "name": "position", "property": "position_left", "endpoint": "left", "access": 7}]});
        let c = group_exposes_to_config(std::slice::from_ref(&cover), std::slice::from_ref(&cover));
        assert_eq!(
            c[0].payload["set_position_template"],
            "{ \"position\": {{ position }} }"
        );
        assert_eq!(
            group_expose_key(&json!({"type": "numeric", "name": "power"})),
            None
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
