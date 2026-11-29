//! `m.actionEnumLookup()`: an attribute whose values name the actions (`parse` and `commands`
//! are not ported).

use std::sync::Arc;

use serde_json::{Value as Json, json};

use crate::devices::converters::fz;
use crate::devices::exposes::{Expose, access};
use crate::devices::{Extend, Payload, REPORT};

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
}

/// `utils.getFromLookupByValue(value, lookup)`: the name whose value is `===` the value.
fn by_value(value: &Json, lookup: &[(String, Json)]) -> Option<String> {
    lookup
        .iter()
        .find(|(_, v)| match (v, value) {
            (Json::Number(a), Json::Number(b)) => a.as_f64() == b.as_f64(),
            (a, b) => a == b,
        })
        .map(|(k, _)| k.clone())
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
        ..
    } = args;
    let from_zigbee = fz(
        &cluster,
        REPORT,
        vec![],
        Arc::new(move |msg, meta| {
            let raw = msg.data.get(&attribute)?;
            // a value missing from the lookup throws in herdsman: nothing is published
            let mut value = by_value(raw, &lookup)?;
            if endpoint_names.is_some() {
                value = meta.postfix(&value, msg);
            }
            if let Some(buttons) = &button_lookup {
                let button = by_value(&json!(msg.endpoint), buttons)?;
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
