//! Generic attribute extends: `m.numeric()`, `m.binary()`, `m.enumLookup()`.

use std::sync::Arc;

use anyhow::Result;
use serde_json::{Value as Json, json};

use crate::REPORT;
use crate::converters::fz;
use crate::exposes::{Expose, access};
use crate::extends::ReportingConfig;
use crate::utils::get_from_lookup;
use crate::{
    Action, Extend, FromZigbee, Meta, Payload, SetMeta, SetResult, ToZigbee, ZclAction, ZclOptions,
};
use protocol::js;

mod numeric;

pub use numeric::{NumericArgs, NumericValues, Scale, numeric};

/// Common arguments of `m.numeric()`, `m.binary()` and `m.enumLookup()`.
#[derive(Clone, Debug)]
pub struct AttributeArgs {
    pub name: String,
    pub cluster: String,
    pub attribute: String,
    /// Data type of an attribute given by ID (`attribute: {ID, type}`), for writes
    pub data_type: Option<u8>,
    pub description: String,
    /// `description: [..]`: one description per endpoint of `endpoint_names`
    pub endpoint_descriptions: Option<Vec<String>>,
    pub access: i64,
    pub reporting: Option<ReportingConfig>,
    pub entity_category: Option<String>,
    pub label: Option<String>,
    pub manufacturer_code: Option<u16>,
    /// `zigbeeCommandOptions: {disableDefaultResponse: false}`: the read of `/get` and the
    /// write ask for a default response (`true` is herdsman's default for them)
    pub default_response: bool,
    /// `endpointNames` (`endpointName` of `m.binary`): one expose per endpoint, reports only
    /// from these endpoints (property `<name>_<endpoint>`), configure on each of them.
    pub endpoint_names: Option<Vec<String>>,
    /// `homeassistant`: overrides of the Home Assistant discovery (`expose.withHomeAssistant`);
    /// a list has those of each endpoint of `endpoint_names`
    pub homeassistant: Option<Json>,
    /// `name: [..]` of `m.numeric`: the name of each endpoint of `endpoint_names`; the endpoints
    /// of one name share a converter
    pub endpoint_properties: Option<Vec<String>>,
    /// `label: [..]`: the label of each endpoint of `endpoint_names` (`None`: the default label)
    pub endpoint_labels: Option<Vec<Option<String>>>,
}

/// The attribute an extend reads from reports and read responses.
#[derive(Clone)]
struct AttributeKey {
    cluster: String,
    attribute: String,
    manufacturer_code: Option<u16>,
}

impl AttributeKey {
    /// herdsman `getAttributeValue`: the attribute's value in `data`. An attribute given by ID
    /// is also found under the name zigbee-herdsman decodes it with (the device's custom
    /// clusters first, with the extend's manufacturer code).
    fn value<'m>(&self, data: &'m Payload, meta: &Meta) -> Option<&'m Json> {
        if let Some(v) = data.get(&self.attribute) {
            return Some(v);
        }
        let id = self.attribute.parse::<u16>().ok()?;
        let cluster = meta.clusters.resolve_cluster(&self.cluster)?;
        let name = (meta.clusters).find_attribute_name(cluster, id, self.manufacturer_code)?;
        data.get(&name)
    }
}

impl AttributeArgs {
    fn key(&self) -> AttributeKey {
        AttributeKey {
            cluster: self.cluster.clone(),
            attribute: self.attribute.clone(),
            manufacturer_code: self.manufacturer_code,
        }
    }

    /// The required arguments; the others are unset (`..AttributeArgs::new(..)` sets them).
    pub fn new(name: &str, cluster: &str, attribute: &str, description: &str, access: i64) -> Self {
        Self {
            name: name.into(),
            cluster: cluster.into(),
            attribute: attribute.into(),
            data_type: None,
            description: description.into(),
            endpoint_descriptions: None,
            access,
            reporting: None,
            entity_category: None,
            label: None,
            manufacturer_code: None,
            default_response: false,
            endpoint_names: None,
            homeassistant: None,
            endpoint_properties: None,
            endpoint_labels: None,
        }
    }

    /// The name of the `i`th endpoint of `endpoint_names`.
    fn name_at(&self, i: usize) -> &str {
        (self.endpoint_properties.as_ref())
            .and_then(|p| p.get(i))
            .unwrap_or(&self.name)
    }

    /// The distinct names, in order (one converter each, herdsman's `uniqueNames`).
    fn unique_names(&self) -> Vec<String> {
        let mut names: Vec<String> = vec![];
        for n in self.endpoint_properties.iter().flatten() {
            if !names.contains(n) {
                names.push(n.clone());
            }
        }
        if names.is_empty() {
            names.push(self.name.clone());
        }
        names
    }

    /// The index in `endpoint_names` of a `/set` to `key` on `endpoint` (the key's first
    /// endpoint without one; `None` for an endpoint that doesn't have the key).
    fn endpoint_index(&self, key: &str, endpoint: Option<&str>) -> Option<usize> {
        let names = self.endpoint_names.as_ref()?;
        (0..names.len())
            .filter(|i| self.name_at(*i) == key)
            .find(|i| endpoint.is_none_or(|e| names[*i] == e))
    }

    /// The extend with the endpoint names applied (or as it is without them).
    fn finish(&self, e: Expose, from_zigbee: Vec<FromZigbee>, to_zigbee: Vec<ToZigbee>) -> Extend {
        self.finish_each(|_| e.clone(), from_zigbee, to_zigbee)
    }

    /// [`finish`](Self::finish) with the expose of each endpoint: `expose(i)` for the `i`th of
    /// `endpoint_names` (`0` without them), before its endpoint is set.
    fn finish_each(
        &self,
        expose: impl Fn(usize) -> Expose,
        from_zigbee: Vec<FromZigbee>,
        to_zigbee: Vec<ToZigbee>,
    ) -> Extend {
        let Some(names) = self.endpoint_names.clone() else {
            return Extend {
                exposes: vec![expose(0)],
                from_zigbee,
                to_zigbee,
                configure: self.configure(),
                ..Default::default()
            };
        };
        let exposes = names
            .iter()
            .enumerate()
            .map(|(i, n)| {
                let mut e = expose(i);
                if let Some(Some(l)) = self.endpoint_labels.as_ref().and_then(|l| l.get(i)) {
                    e = e.with_label(l);
                }
                let e = e.with_endpoint(n);
                let e = match self.endpoint_descriptions.as_ref().and_then(|d| d.get(i)) {
                    Some(d) => e.with_description(d),
                    None => e,
                };
                match self.homeassistant_at(i) {
                    Some(h) => e.with_homeassistant(h.clone()),
                    None => e,
                }
            })
            .collect();
        let from_zigbee = from_zigbee
            .into_iter()
            .map(|f| {
                let Some(inner) = f.native().cloned() else {
                    return f;
                };
                let (names, args) = (names.clone(), self.clone());
                f.with_convert(move |msg, meta| {
                    let ep = meta.endpoint_name_of(msg)?;
                    let i = names.iter().position(|n| *n == ep)?;
                    let mut p = inner(msg, meta)?;
                    let v = p.remove(&args.name)?;
                    p.insert(format!("{}_{ep}", args.name_at(i)), v);
                    Some(p)
                })
            })
            .collect();
        Extend {
            exposes,
            from_zigbee,
            to_zigbee,
            configure: self.configure(),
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
        if self.endpoint_names.is_none()
            && let Some(h) = self.homeassistant_at(0)
        {
            e = e.with_homeassistant(h.clone());
        }
        e
    }

    /// The `homeassistant` of the `i`th endpoint: herdsman's `homeassistantArray.length === 1 ?
    /// [0] : [i]`, `if (homeassistant)`.
    fn homeassistant_at(&self, i: usize) -> Option<&Json> {
        let h = match self.homeassistant.as_ref()? {
            Json::Array(list) if list.len() == 1 => list.first(),
            Json::Array(list) => list.get(i),
            h => Some(h),
        };
        h.filter(|h| !h.is_null())
    }

    fn read(&self) -> Action {
        self.request(
            ZclAction::read(self.cluster.clone(), vec![self.attribute.clone()])
                .manufacturer(self.manufacturer_code),
        )
    }

    /// `request` with the `zigbeeCommandOptions` besides the manufacturer code.
    fn request(&self, request: ZclAction) -> Action {
        if !self.default_response {
            return Action::Zcl(request);
        }
        Action::WithOptions {
            options: ZclOptions {
                default_response: true,
                ..ZclOptions::default()
            },
            action: Box::new(request),
        }
    }

    fn write(&self, value: Json) -> Action {
        self.request(
            ZclAction::write(
                self.cluster.clone(),
                vec![(self.attribute.clone(), self.data_type, value)],
            )
            .manufacturer(self.manufacturer_code),
        )
    }

    /// `setupConfigureForReporting(cluster, attribute, {config, access, endpointNames})`
    fn configure(&self) -> Vec<Action> {
        super::configure_for_reporting(
            &self.cluster,
            &self.attribute,
            self.reporting,
            self.access,
            self.endpoint_names.as_deref(),
        )
        .into_iter()
        .collect()
    }

    /// The converters of the attribute, one per name: `set` when the access allows it, and the
    /// read.
    fn to_zigbee(
        &self,
        set: impl Fn(&str, &Json, &SetMeta) -> Result<SetResult> + Send + Sync + 'static,
    ) -> Vec<ToZigbee> {
        let set = Arc::new(set);
        self.unique_names()
            .iter()
            .map(|name| {
                let mut tz = ToZigbee::new([name]);
                if self.access & access::SET != 0 {
                    let set = set.clone();
                    tz = tz.on_set(move |k, v, s| set(k, v, s));
                }
                if self.access & access::GET != 0 {
                    tz = tz.get_actions(vec![self.read()]);
                }
                tz
            })
            .collect()
    }
}

/// `m.binary()`: `value_on` / `value_off` are `(state value, attribute value)`.
pub fn binary(a: AttributeArgs, value_on: (Json, Json), value_off: (Json, Json)) -> Extend {
    let e = a.decorate(Expose::binary(
        &a.name,
        a.access,
        value_on.0.clone(),
        value_off.0.clone(),
    ));
    let (name, attribute) = (a.name.clone(), a.key());
    let (on, off) = (value_on.clone(), value_off.clone());
    let from_zigbee = vec![fz(
        &a.cluster,
        REPORT,
        vec![],
        Arc::new(move |msg, meta| {
            let v = attribute.value(&msg.data, meta)?;
            let state = if js::strict_eq(v, &on.1) {
                on.0.clone()
            } else {
                off.0.clone()
            };
            Some(Payload::from_iter([(name.clone(), state)]))
        }),
    )];
    let w = a.clone();
    let to_zigbee = a.to_zigbee(move |key, value, _| {
        let payload = if js::strict_eq(value, &value_on.0) {
            value_on.1.clone()
        } else {
            value_off.1.clone()
        };
        Ok(SetResult {
            actions: vec![w.write(payload)],
            state: Payload::from_iter([(key.to_string(), value.clone())]),
        })
    });
    a.finish(e, from_zigbee, to_zigbee)
}

/// `m.enumLookup()`
pub fn enum_lookup(a: AttributeArgs, lookup_table: Vec<(String, Json)>) -> Extend {
    let values = lookup_table.iter().map(|(k, _)| json!(k)).collect();
    let e = a.decorate(Expose::enumeration(&a.name, a.access, values));
    let (name, attribute, table_fz) = (a.name.clone(), a.key(), lookup_table.clone());
    let from_zigbee = vec![fz(
        &a.cluster,
        REPORT,
        vec![],
        Arc::new(move |msg, meta| {
            let v = attribute.value(&msg.data, meta)?;
            match table_fz.iter().find(|(_, tv)| js::strict_eq(tv, v)) {
                Some((k, _)) => Some(Payload::from_iter([(name.clone(), json!(k))])),
                None => {
                    tracing::debug!("{name}: unexpected value {v}");
                    None
                }
            }
        }),
    )];
    let w = a.clone();
    let to_zigbee = a.to_zigbee(move |key, value, _| {
        let payload = get_from_lookup(value, &lookup_table)?.clone();
        Ok(SetResult {
            actions: vec![w.write(payload)],
            state: Payload::from_iter([(key.to_string(), value.clone())]),
        })
    });
    a.finish(e, from_zigbee, to_zigbee)
}

/// `m.text()`: a string attribute. herdsman's setter calls `validate(value)` (a script closure
/// `|value, meta|` that throws when the value is invalid), then writes the value; without a
/// `validate` the set fails, as in herdsman.
pub fn text(a: AttributeArgs, validate: Option<crate::ScriptClosure>) -> Extend {
    let e = a.decorate(Expose::text(&a.name, a.access));
    let (name, attribute) = (a.name.clone(), a.key());
    let from_zigbee = vec![fz(
        &a.cluster,
        REPORT,
        vec![],
        Arc::new(move |msg, meta| {
            let v = attribute.value(&msg.data, meta)?;
            Some(Payload::from_iter([(name.clone(), v.clone())]))
        }),
    )];
    let w = a.clone();
    let to_zigbee = a.to_zigbee(move |key, value, set| {
        let Some(validate) = &validate else {
            anyhow::bail!("validate is not a function");
        };
        validate.call_value(value, &set.meta)?;
        Ok(SetResult {
            actions: vec![w.write(value.clone())],
            state: Payload::from_iter([(key.to_string(), value.clone())]),
        })
    });
    a.finish(e, from_zigbee, to_zigbee)
}
