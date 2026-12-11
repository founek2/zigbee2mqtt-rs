//! herdsman's datapoint extends (`tuya.modernExtend.dpEnumLookup`, `dpBinary`, `dpNumeric`,
//! `dpLight`, `combineActions`): one expose and the converters of one datapoint each
//! (`getHandlersForDP`), unlike the datapoint table of [`super::datapoints`]:
//!
//! * each extend has a `fromZigbee` of its own, for its datapoint only (no "not defined" log, no
//!   check for an already processed message);
//! * its `toZigbee` handles the key `name` (`endpoints: [endpoint]`), refuses groups, sends with
//!   the datapoint type the extend declares and sequence number 1, and returns the requested
//!   value as the state of `name`.
//!
//! The presets (`dpOnOff`, `dpBattery`, `dpTemperature`, ...) are these with herdsman's
//! arguments filled in, as rhaiport writes them.

use std::sync::Arc;

use anyhow::{Result, bail};
use serde_json::Value as Json;

use super::datapoints::{SendCommand, Skip, data_value, send_datapoint_with};
use super::{CLUSTER, dp_type};
use crate::converters::fz;
use crate::exposes::{Expose, access};
use crate::light::map_number_range;
use crate::number::number_json;
use crate::utils::{get_from_lookup, get_from_lookup_by_value};
use crate::{Extend, FromZigbee, Payload, SetMeta, SetResult, ToZigbee, command_types};
use protocol::js;

/// The `{from, to}` of a datapoint extend.
#[derive(Clone, Debug)]
pub enum DpConvert {
    /// `valueConverterBasic.raw()` (`dpNumeric` without `scale`)
    Raw,
    /// `valueConverterBasic.divideBy(n)` (`dpNumeric` with `scale: n`)
    DivideBy(f64),
    /// `valueConverterBasic.scale(min1, max1, min2, max2)` (`dpNumeric` with `scale: [..]`)
    Scale([f64; 4]),
    /// `dpEnumLookup`: the state's names and the datapoint's values, in herdsman's order
    Lookup(Vec<(String, Json)>),
    /// `dpBinary`: `valueOn` / `valueOff`, each `[state value, datapoint value]`
    Binary {
        on: Box<[Json; 2]>,
        off: Box<[Json; 2]>,
    },
}

impl DpConvert {
    /// `converter.from(getDataValue(dpValue))`
    fn from(&self, v: &Json) -> Result<Json> {
        Ok(match self {
            Self::Raw => v.clone(),
            Self::DivideBy(n) => number_json(js::number(v) / n),
            Self::Scale([a, b, c, d]) => {
                number_json(map_number_range(js::number(v), *c, *d, *a, *b, 0))
            }
            // `utils.getFromLookupByValue(value, lookup)`
            Self::Lookup(table) => match get_from_lookup_by_value(v, table) {
                Some(k) => Json::String(k.clone()),
                None => {
                    let values: Vec<String> = table.iter().map(|(_, v)| js::string(v)).collect();
                    bail!(
                        "Expected one of: {}, got: '{}'",
                        values.join(", "),
                        js::string(v)
                    )
                }
            },
            Self::Binary { on, off } => {
                if js::strict_eq(v, &on[1]) {
                    on[0].clone()
                } else {
                    off[0].clone()
                }
            }
        })
    }

    /// `converter.to(value, meta)`
    fn to(&self, v: &Json) -> Result<Json> {
        Ok(match self {
            Self::Raw => v.clone(),
            Self::DivideBy(n) => number_json(js::number(v) * n),
            Self::Scale([a, b, c, d]) => {
                number_json(map_number_range(js::number(v), *a, *b, *c, *d, 0))
            }
            // `utils.getFromLookup(value, lookup)`
            Self::Lookup(table) => get_from_lookup(v, table)?.clone(),
            Self::Binary { on, off } => {
                if js::strict_eq(v, &on[0]) {
                    on[1].clone()
                } else {
                    off[1].clone()
                }
            }
        })
    }
}

/// The arguments `getHandlersForDP(name, dp, type, converter, readOnly, skip, endpoint)` takes,
/// plus `meta.tuyaSendCommand`.
#[derive(Clone, Debug)]
pub struct DpHandler {
    pub name: String,
    pub dp: u8,
    /// `dataTypes.*`, the type the datapoint is sent with
    pub datatype: u8,
    pub convert: DpConvert,
    pub read_only: bool,
    pub skip: Option<Skip>,
    pub endpoint: Option<String>,
    pub send_command: SendCommand,
}

impl DpHandler {
    /// The state key: `name`, or `name_<endpoint>`.
    fn key_name(&self) -> String {
        match &self.endpoint {
            Some(ep) => format!("{}_{ep}", self.name),
            None => self.name.clone(),
        }
    }

    /// `getHandlersForDP`: the `fromZigbee` and (unless read only) the `toZigbee`.
    pub fn converters(self) -> (FromZigbee, Option<ToZigbee>) {
        let this = Arc::new(self);
        let fz_this = this.clone();
        let from_zigbee = fz(
            CLUSTER,
            command_types([
                "dataResponse",
                "dataReport",
                "activeStatusReport",
                "activeStatusReportAlt",
            ]),
            vec![],
            Arc::new(move |msg, meta| {
                let dp_value = msg
                    .data
                    .get("dpValues")?
                    .as_array()?
                    .iter()
                    .find(|d| d["dp"].as_u64() == Some(u64::from(fz_this.dp)))?;
                match fz_this.convert.from(&data_value(dp_value)) {
                    Ok(v) => Some(Payload::from_iter([(fz_this.key_name(), v)])),
                    Err(e) => {
                        tracing::error!(
                            "{}: datapoint {}: {e:#}",
                            meta.device.ieee_addr,
                            fz_this.dp
                        );
                        None
                    }
                }
            }),
        );
        if this.read_only {
            return (from_zigbee, None);
        }
        let endpoints = this.endpoint.clone().map(|ep| vec![ep]);
        let to_zigbee = ToZigbee::new([this.name.clone()])
            .with_endpoints(endpoints)
            .on_set(move |key, _, set| this.set(key, set));
        (from_zigbee, Some(to_zigbee))
    }

    /// The `convertSet` of `getHandlersForDP`: a set converter is called once, so it handles
    /// every key of the message that is its own.
    fn set(&self, key: &str, set: &SetMeta) -> Result<SetResult> {
        set.not_for_groups()?;
        let key_name = self.key_name();
        let mut result = SetResult::default();
        for (attr, value) in set.message {
            let converted_key = match set.endpoint_name {
                Some(ep)
                    if set.meta.endpoints.multi_endpoint
                        && !attr.starts_with(&format!("{key}_")) =>
                {
                    format!("{attr}_{ep}")
                }
                _ => attr.clone(),
            };
            if converted_key != key_name || self.skip.is_some_and(|s| s.applies(set)) {
                continue;
            }
            let converted = self.convert.to(value)?;
            // `undefined`: the conversion was done inside the converter
            if !converted.is_null() {
                result.actions.push(self.send(&converted)?);
            }
            result.state.insert(key.to_string(), value.clone());
        }
        Ok(result)
    }

    /// `sendDataPointBool` / `Value` / `StringBuffer` / `Raw` / `Enum` / `Bitmap` with `seq = 1`.
    fn send(&self, value: &Json) -> Result<crate::Action> {
        let value = match self.datatype {
            // `Buffer.from([value ? 1 : 0])`
            dp_type::BOOL => Json::Bool(js::truthy(value)),
            dp_type::RAW | dp_type::VALUE | dp_type::STRING | dp_type::ENUM => value.clone(),
            // `Buffer.from([bitmap])`
            dp_type::BITMAP => Json::Array(vec![value.clone()]),
            _ => bail!("Don't know how to send type '{}'", js::type_of(value)),
        };
        send_datapoint_with(self.dp, self.datatype, &value, self.send_command, Some(1))
    }
}

/// The extend of one datapoint: its expose (with the endpoint) and its converters.
fn dp_extend(handler: DpHandler, expose: Expose) -> Extend {
    let expose = match &handler.endpoint {
        Some(ep) => expose.with_endpoint(ep),
        None => expose,
    };
    let (from_zigbee, to_zigbee) = handler.converters();
    Extend {
        exposes: vec![expose],
        from_zigbee: vec![from_zigbee],
        to_zigbee: to_zigbee.into_iter().collect(),
        ..Default::default()
    }
}

fn state_access(read_only: bool) -> i64 {
    if read_only {
        access::STATE
    } else {
        access::STATE_SET
    }
}

/// `tuya.modernExtend.dpEnumLookup`: an enum of the lookup's names (or `expose`).
pub fn dp_enum_lookup(
    handler: DpHandler,
    description: Option<&str>,
    expose: Option<Expose>,
) -> Extend {
    let expose = expose.unwrap_or_else(|| {
        let DpConvert::Lookup(table) = &handler.convert else {
            unreachable!("dp_enum_lookup takes a lookup")
        };
        let names = table.iter().map(|(k, _)| Json::String(k.clone())).collect();
        with_description(
            Expose::enumeration(&handler.name, state_access(handler.read_only), names),
            description,
        )
    });
    dp_extend(handler, expose)
}

/// `tuya.modernExtend.dpBinary`: a binary of the state values (or `expose`).
pub fn dp_binary(handler: DpHandler, description: Option<&str>, expose: Option<Expose>) -> Extend {
    let expose = expose.unwrap_or_else(|| {
        let DpConvert::Binary { on, off } = &handler.convert else {
            unreachable!("dp_binary takes valueOn / valueOff")
        };
        let access = state_access(handler.read_only);
        with_description(
            Expose::binary(&handler.name, access, on[0].clone(), off[0].clone()),
            description,
        )
    });
    dp_extend(handler, expose)
}

/// The expose attributes `dpNumeric` sets.
#[derive(Clone, Debug, Default)]
pub struct NumericExpose {
    pub description: Option<String>,
    pub unit: Option<String>,
    pub value_min: Option<Json>,
    pub value_max: Option<Json>,
    pub value_step: Option<Json>,
}

/// `tuya.modernExtend.dpNumeric`: a numeric (or `expose`), then the unit and limits on it.
pub fn dp_numeric(handler: DpHandler, n: &NumericExpose, expose: Option<Expose>) -> Extend {
    let mut expose = expose.unwrap_or_else(|| {
        let access = state_access(handler.read_only);
        with_description(
            Expose::numeric(&handler.name, access),
            n.description.as_deref(),
        )
    });
    if let Some(endpoint) = &handler.endpoint {
        expose = expose.with_endpoint(endpoint);
    }
    if let Some(unit) = &n.unit {
        expose = expose.with_unit(unit);
    }
    if let Some(v) = &n.value_min {
        expose = expose.with_value_min(v.clone());
    }
    if let Some(v) = &n.value_max {
        expose = expose.with_value_max(v.clone());
    }
    if let Some(v) = &n.value_step {
        expose = expose.with_value_step(v.clone());
    }
    let (from_zigbee, to_zigbee) = handler.converters();
    Extend {
        exposes: vec![expose],
        from_zigbee: vec![from_zigbee],
        to_zigbee: to_zigbee.into_iter().collect(),
        ..Default::default()
    }
}

/// `withDescription(description)`, which herdsman calls with `undefined` too.
fn with_description(expose: Expose, description: Option<&str>) -> Expose {
    Expose {
        description: description.map(String::from),
        ..expose
    }
}

/// A datapoint of `dpLight`: `{dp, type, scale}`.
#[derive(Clone, Debug)]
pub struct LightDp {
    pub dp: u8,
    pub datatype: u8,
    pub scale: DpConvert,
}

/// The arguments of `tuya.modernExtend.dpLight`.
#[derive(Clone, Debug)]
pub struct DpLight {
    /// `state`: `{dp, type, valueOn, valueOff, skip}`
    pub state: DpHandler,
    pub brightness: LightDp,
    pub min: Option<LightDp>,
    pub max: Option<LightDp>,
    /// `colorTemp`: the range and its datapoint
    pub color_temp: Option<([i64; 2], LightDp)>,
    pub endpoint: Option<String>,
    pub send_command: SendCommand,
}

/// `tuya.modernExtend.dpLight`: a light with brightness (and limits, color temperature), the
/// state a `dpBinary` and the numbers `dpNumeric`s.
pub fn dp_light(args: DpLight) -> Extend {
    let mut expose = Expose::light()
        .with_brightness()
        .set_access("state", access::STATE_SET)
        .set_access("brightness", access::STATE_SET);
    if args.min.is_some() {
        expose = expose
            .with_brightness_limit("min")
            .set_access("min_brightness", access::STATE_SET);
    }
    if args.max.is_some() {
        expose = expose
            .with_brightness_limit("max")
            .set_access("max_brightness", access::STATE_SET);
    }
    if let Some((range, _)) = &args.color_temp {
        expose = expose
            .with_color_temp(*range)
            .set_access("color_temp", access::STATE_SET);
    }
    if let Some(ep) = &args.endpoint {
        expose = expose.with_endpoint(ep);
    }
    let numeric = |name: &str, d: LightDp| DpHandler {
        name: name.to_string(),
        dp: d.dp,
        datatype: d.datatype,
        convert: d.scale,
        read_only: false,
        skip: None,
        endpoint: args.endpoint.clone(),
        send_command: args.send_command,
    };
    let mut handlers = vec![
        DpHandler {
            name: "state".into(),
            endpoint: args.endpoint.clone(),
            send_command: args.send_command,
            ..args.state.clone()
        },
        numeric("brightness", args.brightness.clone()),
    ];
    handlers.extend(args.min.clone().map(|d| numeric("min_brightness", d)));
    handlers.extend(args.max.clone().map(|d| numeric("max_brightness", d)));
    handlers.extend(
        args.color_temp
            .clone()
            .map(|(_, d)| numeric("color_temp", d)),
    );
    let mut ext = Extend {
        exposes: vec![expose],
        ..Default::default()
    };
    for h in handlers {
        let (from_zigbee, to_zigbee) = h.converters();
        ext.from_zigbee.push(from_zigbee);
        ext.to_zigbee.extend(to_zigbee);
    }
    ext
}

/// `tuya.modernExtend.combineActions(actions)`: one `action` enum of the actions' values (the
/// last one's description) and their `fromZigbee`s; their `toZigbee`s are dropped.
pub fn combine_actions(actions: Vec<Extend>) -> Extend {
    let mut values = vec![];
    let mut description = None;
    let mut from_zigbee = vec![];
    for a in actions {
        if let Some(first) = a.exposes.into_iter().next() {
            values.extend(first.values.unwrap_or_default());
            description = first.description;
        }
        from_zigbee.extend(a.from_zigbee);
    }
    let expose = Expose {
        description,
        ..Expose::enumeration("action", access::STATE, values)
    };
    Extend {
        exposes: vec![expose],
        from_zigbee,
        ..Default::default()
    }
}
