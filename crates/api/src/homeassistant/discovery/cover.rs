//! `cover` exposes.

use serde_json::{Value as Json, json};

use super::{
    ACCESS_STATE, Config, access, drop_undefined, endpoint_name_or_null, feature, kind, name,
    object_id_on, opt, property, property_without_endpoint, state_value_template, values,
};
use protocol::js;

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

/// `exposes` holds one expose of a device, or the cover exposes of a group's members (the first
/// one with a feature is used); a group sets the position without endpoint.
pub(super) fn cover(
    exposes: &[Json],
    all_exposes: &[Json],
    endpoint: Option<&str>,
    group: bool,
    entries: &mut Vec<Config>,
) {
    let first_feature = |n: &str| exposes.iter().find_map(|e| feature(e, n));
    let Some(state) = first_feature("state") else {
        return;
    };
    let position = first_feature("position");
    let tilt = first_feature("tilt");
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
                .find(|v| lookup.contains(&js::string(v).to_lowercase().as_str()))
                .map(|v| js::string(&v))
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
            format!(
                "{{ \"{}\": {{{{ position }}}} }}",
                if group {
                    property_without_endpoint(p)
                } else {
                    property(p).to_string()
                }
            ),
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
