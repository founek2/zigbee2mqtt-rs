//! `enum` exposes: selects, sensors and action events.

use serde_json::{Value as Json, json};

use super::action::{action_event_types, action_value_template};
use super::{
    ACCESS_SET, ACCESS_STATE, Config, Context, access, drop_undefined, label_on, lookup, name, opt,
    property, state_value_template, values,
};
use protocol::js;

pub(super) fn enumeration(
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
                "payload_press": js::string(&vals[0]),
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
                "options": vals.iter().map(js::string).collect::<Vec<_>>(),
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
