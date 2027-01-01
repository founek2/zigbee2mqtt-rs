//! `m.numeric()`: a number attribute, scaled and rounded, with values per endpoint.

use std::sync::Arc;

use super::AttributeArgs;
use crate::REPORT;
use crate::converters::fz;
use crate::exposes::Expose;
use crate::utils::assert_number;
use crate::{Extend, Payload, SetResult, number_json};
use protocol::js;
use serde_json::Value as Json;

/// `scale` of `m.numeric()`.
#[derive(Clone, Debug)]
pub enum Scale {
    /// A number: reports are divided by it, written values multiplied (and rounded).
    Factor(f64),
    /// A function, `scale(value, "from")` of reports; only for read-only numerics
    /// (`m.illuminance()`'s `luxScale`), its `"to"` side isn't ported.
    From(fn(f64) -> f64),
    /// A function written in the script, `|v, meta| ..`, as [`From`](Self::From); `()` publishes
    /// nothing.
    Script(crate::ScriptClosure),
    /// Both sides of `scale(value, direction)` written in the script, `#{ from: |v, meta| ..,
    /// to: |v, meta| .. }`: `to` gives the written value (it may `throw`, as herdsman's asserts).
    Scripts {
        from: crate::ScriptClosure,
        to: crate::ScriptClosure,
    },
}

/// Numeric specifics of `m.numeric()`.
#[derive(Clone, Debug, Default)]
pub struct NumericArgs {
    pub unit: Option<String>,
    pub value_min: Option<Json>,
    pub value_max: Option<Json>,
    pub value_step: Option<Json>,
    pub scale: Option<Scale>,
    pub precision: Option<u32>,
    /// `unit: [..]`, `valueMin: [..]`, ..: the values of each endpoint of `endpoint_names`,
    /// replacing those above
    pub per_endpoint: Option<Vec<NumericValues>>,
}

/// The values of `m.numeric()` that may differ per endpoint.
#[derive(Clone, Debug, Default)]
pub struct NumericValues {
    pub unit: Option<String>,
    pub value_min: Option<Json>,
    pub value_max: Option<Json>,
    pub value_step: Option<Json>,
    pub precision: Option<u32>,
}

impl NumericArgs {
    /// The values of the `i`th endpoint (`None`: of an endpoint without the key).
    fn values_at(&self, i: Option<usize>) -> NumericValues {
        match &self.per_endpoint {
            Some(each) => i.and_then(|i| each.get(i)).cloned().unwrap_or_default(),
            None => NumericValues {
                unit: self.unit.clone(),
                value_min: self.value_min.clone(),
                value_max: self.value_max.clone(),
                value_step: self.value_step.clone(),
                precision: self.precision,
            },
        }
    }
}

/// The numeric expose of the `i`th endpoint.
fn numeric_expose(a: &AttributeArgs, n: &NumericArgs, i: usize) -> Expose {
    let v = n.values_at(Some(i));
    let mut e = a.decorate(Expose::numeric(a.name_at(i), a.access));
    if let Some(u) = &v.unit {
        e = e.with_unit(u);
    }
    if let Some(v) = v.value_min {
        e = e.with_value_min(v);
    }
    if let Some(v) = v.value_max {
        e = e.with_value_max(v);
    }
    if let Some(v) = v.value_step {
        e = e.with_value_step(v);
    }
    e
}

/// `m.numeric()`
pub fn numeric(a: AttributeArgs, n: NumericArgs) -> Extend {
    let (name, attribute, values) = (a.name.clone(), a.key(), n.clone());
    let endpoints = a.endpoint_names.clone();
    let scale = n.scale.clone();
    let n_expose = n.clone();
    let from_zigbee = vec![fz(
        &a.cluster,
        REPORT,
        vec![],
        Arc::new(move |msg, meta| {
            // the endpoint's precision (the reports of other endpoints are dropped by `finish`)
            let i = match &endpoints {
                Some(names) => meta
                    .endpoint_name_of(msg)
                    .and_then(|ep| names.iter().position(|n| *n == ep)),
                None => Some(0),
            };
            let precision = values.values_at(i).precision;
            let mut v = attribute.value(&msg.data, meta)?.as_f64()?;
            match &scale {
                Some(Scale::Factor(s)) => v /= s,
                Some(Scale::From(f)) => v = f(v),
                Some(Scale::Script(f) | Scale::Scripts { from: f, .. }) => {
                    match f.call_value(&number_json(v), meta) {
                        Ok(scaled) => v = js::number(&scaled?),
                        Err(e) => {
                            tracing::error!("{}: {name}: {e:#}", meta.device.ieee_addr);
                            return None;
                        }
                    }
                }
                None => {}
            }
            if let Some(p) = precision {
                v = crate::precision_round(v, p);
            }
            Some(Payload::from_iter([(name.clone(), number_json(v))]))
        }),
    )];
    let w = a.clone();
    let to_zigbee = a.to_zigbee(move |key, value, set| {
        let v = assert_number(value, Some(key))?;
        let i = match w.endpoint_names {
            Some(_) => w.endpoint_index(key, set.endpoint_name),
            None => Some(0),
        };
        let precision = n.values_at(i).precision;
        let mut payload = match &n.scale {
            Some(Scale::Factor(s)) => js::math_round(v * s),
            Some(Scale::Scripts { to, .. }) => match to.call_value_to(&number_json(v), set)? {
                crate::script::ScriptTo::Value(j) => js::number(&j),
                _ => anyhow::bail!("'{key}': the scale's 'to' must return a number"),
            },
            Some(Scale::From(_) | Scale::Script(_)) | None => v,
        };
        if let Some(p) = precision {
            payload = crate::precision_round(payload, p);
        }
        Ok(SetResult {
            actions: vec![w.write(number_json(payload))],
            state: Payload::from_iter([(key.to_string(), value.clone())]),
        })
    });
    let expose = |i| numeric_expose(&a, &n_expose, i);
    a.finish_each(expose, from_zigbee, to_zigbee)
}
