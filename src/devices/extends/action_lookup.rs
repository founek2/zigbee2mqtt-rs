//! `m.actionEnumLookup()`: an attribute whose values name the actions (`parse` and `commands`
//! are not ported).

use std::sync::Arc;

use serde_json::{Value as Json, json};

use crate::devices::converters::fz;
use crate::devices::exposes::{Expose, access};
use crate::devices::utils::get_from_lookup_by_value;
use crate::devices::{Extend, MessageType, Payload, REPORT};

pub struct ActionLookupArgs {
    /// `actionLookup`, in its order: `(action, attribute value)`
    pub lookup: Vec<(String, Json)>,
    pub cluster: String,
    /// The `msg.data` key: an attribute name, or its ID as a decimal string
    pub attribute: String,
    /// `endpointNames`: actions postfixed with the endpoint name
    pub endpoint_names: Option<Vec<String>>,
    /// `buttonLookup`: `(button, endpoint ID)`, appended to the action
    pub button_lookup: Option<Vec<(String, Json)>>,
    pub extra_actions: Vec<String>,
    /// `commands`: the message types converted (`attributeReport` / `readResponse` when empty)
    pub commands: Vec<MessageType>,
}

/// `m.actionEnumLookup(args)`
pub fn action_enum_lookup(args: ActionLookupArgs) -> Extend {
    let mut actions: Vec<Json> = args
        .lookup
        .iter()
        .flat_map(|(a, _)| match &args.endpoint_names {
            Some(eps) => eps.iter().map(|e| json!(format!("{a}_{e}"))).collect(),
            None => vec![json!(a)],
        })
        .collect();
    actions.extend(args.extra_actions.iter().map(|a| json!(a)));
    let expose = Expose::enumeration("action", access::STATE, actions)
        .with_description("Triggered action (e.g. a button click)")
        .with_category("diagnostic");
    let ActionLookupArgs {
        lookup,
        cluster,
        attribute,
        endpoint_names,
        button_lookup,
        commands,
        ..
    } = args;
    let types = if commands.is_empty() {
        REPORT.to_vec()
    } else {
        commands
    };
    let from_zigbee = fz(
        &cluster,
        types,
        vec![],
        Arc::new(move |msg, meta| {
            let raw = msg.data.get(&attribute)?;
            // a value missing from the lookup throws in herdsman: nothing is published
            let mut value = get_from_lookup_by_value(raw, &lookup)?.clone();
            if endpoint_names.is_some() {
                value = meta.postfix(&value, msg);
            }
            if let Some(buttons) = &button_lookup {
                let button = get_from_lookup_by_value(&json!(msg.endpoint), buttons)?.clone();
                value = format!("{value}_{button}");
            }
            Some(Payload::from_iter([("action".into(), json!(value))]))
        }),
    );
    Extend {
        exposes: vec![expose],
        from_zigbee: vec![from_zigbee],
        ..Default::default()
    }
}
