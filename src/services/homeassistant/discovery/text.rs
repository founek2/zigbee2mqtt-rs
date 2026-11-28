//! `text`, `composite` and `list` exposes.

use serde_json::{Value as Json, json};

use super::{
    ACCESS_SET, ACCESS_STATE, Config, access, drop_undefined, endpoint_name_or_null, feature_of,
    kind, label_on, lookup, name, object_id_on, opt, property, state_value_template, values,
};

pub(super) fn text_like(expose: &Json, endpoint: Option<&str>, entries: &mut Vec<Config>) {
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
