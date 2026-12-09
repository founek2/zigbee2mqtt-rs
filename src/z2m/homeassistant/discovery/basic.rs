//! Lights, switches, locks, binary and numeric exposes.

use serde_json::{Value as Json, json};

use super::{
    ACCESS_SET, Config, Lookup, access, clean_name, drop_undefined, endpoint_name_or_null, feature,
    feature_of, features, is_truthy, kind, label, label_on, name, object_id_on, opt, property,
    property_without_endpoint, state_value_template, text, values,
};
use crate::devices::Fields;
use protocol::js;

/// `light`: one light entity with the supported color modes. `exposes` holds one expose of a
/// device, or the light exposes of all members of a group.
pub(super) fn light(
    exposes: &[Json],
    all_exposes: &[Json],
    endpoint: Option<&str>,
    entries: &mut Vec<Config>,
) {
    let Some(first) = exposes.first() else {
        return;
    };
    let has = |n: &str| exposes.iter().any(|e| feature(e, n).is_some());
    if feature(first, "state").is_none() {
        return;
    }
    // HS is preferred when at least one light lists it before XY
    let prefer_hs = exposes.iter().any(|e| {
        let idx = |n: &str| features(e).iter().position(|f| name(f) == n);
        matches!((idx("color_xy"), idx("color_hs")), (Some(xy), Some(hs)) if hs < xy)
    });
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
    let color_temps: Vec<&Json> = exposes
        .iter()
        .filter_map(|e| feature(e, "color_temp"))
        .filter(|f| kind(f) == "numeric")
        .collect();
    if !color_temps.is_empty() {
        // the range all lights support: `Math.min(...max)` / `Math.max(...min)`
        let bound = |key: &str, smallest: bool| {
            color_temps
                .iter()
                .filter_map(|f| f.get(key).filter(|v| v.is_number()))
                .reduce(|a, b| {
                    let b_wins = if smallest {
                        js::number(b) < js::number(a)
                    } else {
                        js::number(b) > js::number(a)
                    };
                    if b_wins { b } else { a }
                })
                .cloned()
        };
        if let Some(max) = bound("value_max", true) {
            c.set("max_mireds", max);
        }
        if let Some(min) = bound("value_min", false) {
            c.set("min_mireds", min);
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

/// `switch`: a switch for the `state` feature; a group uses the property without endpoint.
pub(super) fn switch(
    expose: &Json,
    endpoint: Option<&str>,
    group: bool,
    lk: &Lookup,
    entries: &mut Vec<Config>,
) {
    let Some(state) = feature_of(expose, "state", "binary") else {
        return;
    };
    let prop = if group {
        property_without_endpoint(state)
    } else {
        property(state).to_string()
    };
    let prop = prop.as_str();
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

/// `lock`: a lock for the `state` feature.
pub(super) fn lock(expose: &Json, endpoint: Option<&str>, entries: &mut Vec<Config>) {
    let Some(state) = feature_of(expose, "state", "binary") else {
        return;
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

/// `binary`: a binary sensor, or a switch when settable.
pub(super) fn binary(
    expose: &Json,
    endpoint: Option<&str>,
    lk: &Lookup,
    entries: &mut Vec<Config>,
) {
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
                "payload_on": js::string(&value_on),
                "payload_off": js::string(expose.get("value_off").unwrap_or(&Json::Null)),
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

/// `numeric`: a sensor, or a number when settable.
pub(super) fn numeric(
    expose: &Json,
    endpoint: Option<&str>,
    lk: &Lookup,
    entries: &mut Vec<Config>,
) {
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
        if is_truthy(expose.get("value_step")) {
            c.set("step", expose["value_step"].clone());
        }
        c.assign(lk.numeric.get(clean_name(n)));
        match lk.numeric.get(n).and_then(|l| l.get("device_class")) {
            Some(dc) if dc == "temperature" => c.set("device_class", dc.clone()),
            _ => c.remove("device_class"),
        }
        for (from, to) in [("value_min", "min"), ("value_max", "max")] {
            if let Some(v) = expose.defined(from) {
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
            && !is_truthy(c.payload.get("unit_of_measurement"))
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
