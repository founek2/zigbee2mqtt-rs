//! Generic attribute extends: `m.numeric()`, `m.binary()`, `m.enumLookup()`.

use std::sync::Arc;

use serde_json::{Value as Json, json};

use crate::devices::REPORT;
use crate::devices::converters::{fz, num};
use crate::devices::exposes::{Expose, access};
use crate::devices::extends::ReportingConfig;
use crate::devices::utils::get_from_lookup;
use crate::devices::{
    Action, Extend, FromZigbee, FzImpl, GetImpl, Payload, SetImpl, SetResult, ToZigbee, ZclAction,
    number_json,
};
use crate::js;

/// Common arguments of `m.numeric()`, `m.binary()` and `m.enumLookup()`.
#[derive(Clone, Debug)]
pub struct AttributeArgs {
    pub name: String,
    pub cluster: String,
    pub attribute: String,
    /// Data type of an attribute given by ID (`attribute: {ID, type}`), for writes
    pub data_type: Option<u8>,
    pub description: String,
    pub access: i64,
    pub reporting: Option<ReportingConfig>,
    pub entity_category: Option<String>,
    pub label: Option<String>,
    pub manufacturer_code: Option<u16>,
    /// `zigbeeCommandOptions.disableDefaultResponse` of writes
    pub disable_default_response: bool,
    /// `endpointNames` (`endpointName` of `m.binary`): one expose per endpoint, reports only
    /// from these endpoints (property `<name>_<endpoint>`), configure on each of them.
    pub endpoint_names: Option<Vec<String>>,
    /// `homeassistant`: overrides of the Home Assistant discovery (`expose.withHomeAssistant`)
    pub homeassistant: Option<Json>,
}

impl AttributeArgs {
    /// The extend with the endpoint names applied (or as it is without them).
    fn finish(&self, e: Expose, from_zigbee: Vec<FromZigbee>, to_zigbee: Vec<ToZigbee>) -> Extend {
        let Some(names) = self.endpoint_names.clone() else {
            return Extend {
                exposes: vec![e],
                from_zigbee,
                to_zigbee,
                configure: self.configure(),
                ..Default::default()
            };
        };
        let exposes = names.iter().map(|n| e.clone().with_endpoint(n)).collect();
        let name = self.name.clone();
        let from_zigbee = from_zigbee
            .into_iter()
            .map(|f| {
                let FzImpl::Native(inner) = f.convert else {
                    return f;
                };
                let (names, name) = (names.clone(), name.clone());
                FromZigbee {
                    convert: FzImpl::Native(Arc::new(move |msg, meta| {
                        let ep = meta.endpoint_name_of(msg)?;
                        if !names.contains(&ep) {
                            return None;
                        }
                        let mut p = inner(msg, meta)?;
                        let v = p.remove(&name)?;
                        p.insert(format!("{name}_{ep}"), v);
                        Some(p)
                    })),
                    ..f
                }
            })
            .collect();
        let configure = self.configure();
        Extend {
            exposes,
            from_zigbee,
            to_zigbee,
            configure: if configure.is_empty() {
                vec![]
            } else {
                vec![Action::ForEachEndpoint {
                    endpoints: crate::devices::EndpointSelector::Names(names),
                    actions: configure,
                }]
            },
            ..Default::default()
        }
    }

    fn decorate(&self, mut e: Expose) -> Expose {
        e = e.with_description(&self.description);
        if let Some(l) = &self.label {
            e = e.with_label(l);
        }
        if let Some(c) = &self.entity_category {
            e = e.with_category(c);
        }
        if let Some(h) = &self.homeassistant {
            e = e.with_homeassistant(h.clone());
        }
        e
    }

    fn read(&self) -> Action {
        Action::Zcl(
            ZclAction::read(self.cluster.clone(), vec![self.attribute.clone()])
                .manufacturer(self.manufacturer_code),
        )
    }

    fn write(&self, value: Json) -> Action {
        Action::Zcl(
            ZclAction::write(
                self.cluster.clone(),
                vec![(self.attribute.clone(), self.data_type, value)],
            )
            .manufacturer(self.manufacturer_code)
            .disable_response(self.disable_default_response),
        )
    }

    /// `setupConfigureForReporting`: bind + configure reporting when a reporting config is
    /// given, read when the expose is gettable (read failures are ignored).
    fn configure(&self) -> Vec<Action> {
        let mut v = vec![];
        if let Some(cfg) = self.reporting {
            v.extend(super::setup_reporting(
                &self.cluster,
                &self.attribute,
                cfg,
                false,
            ));
        }
        if self.access & access::GET != 0 {
            v.push(Action::Optional(Box::new(self.read())));
        }
        v
    }

    fn get(&self) -> Option<GetImpl> {
        let read = self.read();
        (self.access & access::GET != 0)
            .then(|| GetImpl::Native(Arc::new(move |_, _| Ok(vec![read.clone()]))))
    }
}

/// Numeric specifics of `m.numeric()`.
#[derive(Clone, Debug, Default)]
pub struct NumericArgs {
    pub unit: Option<String>,
    pub value_min: Option<Json>,
    pub value_max: Option<Json>,
    pub value_step: Option<Json>,
    pub scale: Option<f64>,
    /// A function `scale` (`scale(value, "from")`), used for reports instead of `scale`; for
    /// read-only numerics (`m.illuminance()`'s `luxScale`).
    pub scale_from: Option<fn(f64) -> f64>,
    pub precision: Option<u32>,
}

/// `m.numeric()`
pub fn numeric(a: AttributeArgs, n: NumericArgs) -> Extend {
    let mut e = a.decorate(Expose::numeric(&a.name, a.access));
    if let Some(u) = &n.unit {
        e = e.with_unit(u);
    }
    if let Some(v) = &n.value_min {
        e = e.with_value_min(v.clone());
    }
    if let Some(v) = &n.value_max {
        e = e.with_value_max(v.clone());
    }
    if let Some(v) = &n.value_step {
        e = e.with_value_step(v.clone());
    }
    let (name, attribute, scale, scale_from, precision) = (
        a.name.clone(),
        a.attribute.clone(),
        n.scale,
        n.scale_from,
        n.precision,
    );
    let from_zigbee = vec![fz(
        &a.cluster,
        REPORT,
        vec![],
        Arc::new(move |msg, _| {
            let mut v = num(&msg.data, &attribute)?;
            if let Some(f) = scale_from {
                v = f(v);
            } else if let Some(s) = scale {
                v /= s;
            }
            if let Some(p) = precision {
                v = crate::devices::precision_round(v, p);
            }
            Some(Payload::from_iter([(name.clone(), number_json(v))]))
        }),
    )];
    let set = (a.access & access::SET != 0).then(|| {
        let a = a.clone();
        SetImpl::Native(Arc::new(move |key, value, _| {
            let v = value
                .as_f64()
                .ok_or_else(|| anyhow::anyhow!("'{key}' must be a number, got {value}"))?;
            let mut payload = scale.map_or(v, |s| (v * s).round());
            if let Some(p) = precision {
                payload = crate::devices::precision_round(payload, p);
            }
            Ok(SetResult {
                actions: vec![a.write(number_json(payload))],
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        })) as SetImpl
    });
    let to_zigbee = vec![ToZigbee {
        endpoints: None,
        keys: vec![a.name.clone()],
        options: vec![],
        set,
        get: a.get(),
    }];
    a.finish(e, from_zigbee, to_zigbee)
}

/// `m.binary()`: `value_on` / `value_off` are `(state value, attribute value)`.
pub fn binary(a: AttributeArgs, value_on: (Json, Json), value_off: (Json, Json)) -> Extend {
    let e = a.decorate(Expose::binary(
        &a.name,
        a.access,
        value_on.0.clone(),
        value_off.0.clone(),
    ));
    let (name, attribute) = (a.name.clone(), a.attribute.clone());
    let (on, off) = (value_on.clone(), value_off.clone());
    let from_zigbee = vec![fz(
        &a.cluster,
        REPORT,
        vec![],
        Arc::new(move |msg, _| {
            let v = msg.data.get(&attribute)?;
            let state = if js::strict_eq(v, &on.1) {
                on.0.clone()
            } else {
                off.0.clone()
            };
            Some(Payload::from_iter([(name.clone(), state)]))
        }),
    )];
    let set = (a.access & access::SET != 0).then(|| {
        let a = a.clone();
        SetImpl::Native(Arc::new(move |key, value, _| {
            let payload = if js::strict_eq(value, &value_on.0) {
                value_on.1.clone()
            } else {
                value_off.1.clone()
            };
            Ok(SetResult {
                actions: vec![a.write(payload)],
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        })) as SetImpl
    });
    let to_zigbee = vec![ToZigbee {
        endpoints: None,
        keys: vec![a.name.clone()],
        options: vec![],
        set,
        get: a.get(),
    }];
    a.finish(e, from_zigbee, to_zigbee)
}

/// `m.enumLookup()`
pub fn enum_lookup(a: AttributeArgs, lookup_table: Vec<(String, Json)>) -> Extend {
    let values = lookup_table.iter().map(|(k, _)| json!(k)).collect();
    let e = a.decorate(Expose::enumeration(&a.name, a.access, values));
    let (name, attribute, table_fz) = (a.name.clone(), a.attribute.clone(), lookup_table.clone());
    let from_zigbee = vec![fz(
        &a.cluster,
        REPORT,
        vec![],
        Arc::new(move |msg, _| {
            let v = msg.data.get(&attribute)?;
            match table_fz.iter().find(|(_, tv)| js::strict_eq(tv, v)) {
                Some((k, _)) => Some(Payload::from_iter([(name.clone(), json!(k))])),
                None => {
                    tracing::debug!("{name}: unexpected value {v}");
                    None
                }
            }
        }),
    )];
    let set = (a.access & access::SET != 0).then(|| {
        let a = a.clone();
        SetImpl::Native(Arc::new(move |key, value, _| {
            let payload = get_from_lookup(value, &lookup_table)?.clone();
            Ok(SetResult {
                actions: vec![a.write(payload)],
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        })) as SetImpl
    });
    let to_zigbee = vec![ToZigbee {
        endpoints: None,
        keys: vec![a.name.clone()],
        options: vec![],
        set,
        get: a.get(),
    }];
    a.finish(e, from_zigbee, to_zigbee)
}
