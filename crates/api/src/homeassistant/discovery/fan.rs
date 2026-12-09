//! `fan` exposes.

use serde_json::{Value as Json, json};

use super::{
    Config, Context, drop_undefined, endpoint_name_or_null, feature_of, object_id_on, opt,
    property, state_value_template, values,
};
use protocol::js;

pub(super) fn fan(
    expose: &Json,
    endpoint: Option<&str>,
    ctx: &Context<'_>,
    entries: &mut Vec<Config>,
) {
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
        let mode_values: Vec<String> = values(mode).iter().map(js::string).collect();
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
