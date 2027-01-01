//! Generic attribute extends: `binary`, `numeric`, `enum_lookup`, `text`, `action_enum_lookup`
//! and the measurements.

use rhai::{Dynamic, Engine, Map};

use super::args::{access_value, reporting_config};
use crate::Extend;
use crate::exposes::access;
use crate::extends::{self, ReportingConfig};
use crate::script::RhaiResult;
use crate::script::convert::{
    attr_name, flag, lookup_table, opt_f64, opt_u16, pair, strings, to_json,
};
use protocol::zcl;

/// herdsman's `Array.isArray(x) ? x : [x]`: a value for every endpoint, or a list of more than one
/// with the value of each endpoint of `endpoint_names` (`()` in it: none).
fn each(m: &Map, key: &str) -> (Option<Dynamic>, Option<Vec<Option<Dynamic>>>) {
    let given = |d: Dynamic| (!d.is_unit()).then_some(d);
    match m.get(key).map(|d| d.clone().into_array()) {
        Some(Ok(list)) if list.len() > 1 => (None, Some(list.into_iter().map(given).collect())),
        Some(Ok(list)) => (list.into_iter().next().and_then(given), None),
        _ => (m.get(key).cloned().and_then(given), None),
    }
}

pub(super) fn attribute_args(m: &Map, default_access: i64) -> RhaiResult<extends::AttributeArgs> {
    let s = |k: &str| {
        m.get(k)
            .map(ToString::to_string)
            .ok_or_else(|| format!("missing '{k}'"))
    };
    let reporting = match m.get("reporting") {
        Some(r) if r.is_map() => Some(reporting_config(
            Some(r),
            ReportingConfig {
                min: 0,
                max: 65000,
                change: Some(0.0),
            },
        )?),
        _ => None,
    };
    // `attribute: "name"`, an ID, or `#{ id: 0x2000, type: "uint8" }` (herdsman `{ID, type}`)
    let (attribute, data_type) = match m.get("attribute") {
        Some(a) if a.is_map() => {
            let a = a.clone().cast::<Map>();
            let id = opt_u16(&a, "id").ok_or("attribute: missing 'id'")?;
            let data_type = match a.get("type") {
                Some(t) if t.is_int() => u8::try_from(t.as_int().unwrap_or_default()).ok(),
                Some(t) => zcl::data_type_from_name(&t.to_string()),
                None => None,
            }
            .ok_or("attribute: missing or unknown 'type'")?;
            (id.to_string(), Some(data_type))
        }
        Some(a) => (attr_name(a), None),
        None => return Err("missing 'attribute'".into()),
    };
    let (name, names) = each(m, "name");
    let (label, labels) = each(m, "label");
    let endpoint_properties = names
        .map(|n| n.into_iter().map(|n| n.map(|n| n.to_string())).collect())
        .map(|n: Option<Vec<String>>| n.ok_or("a name of the list is missing"))
        .transpose()?;
    Ok(extends::AttributeArgs {
        name: match (name, &endpoint_properties) {
            (Some(n), _) => n.to_string(),
            (None, Some(names)) => names[0].clone(),
            (None, None) => s("name")?,
        },
        cluster: s("cluster")?,
        attribute,
        data_type,
        // `description: [..]`: one per endpoint
        description: match m.get("description").map(|d| d.clone().into_array()) {
            Some(Ok(list)) => list.first().map(ToString::to_string).unwrap_or_default(),
            _ => s("description")?,
        },
        endpoint_descriptions: m.get("description").filter(|d| d.is_array()).map(strings),
        access: access_value(m.get("access"), default_access)?,
        reporting,
        entity_category: m.get("entity_category").map(ToString::to_string),
        label: label.map(|l| l.to_string()),
        manufacturer_code: opt_u16(m, "manufacturer_code"),
        default_response: !flag(m, "disable_default_response", true),
        // m.numeric / m.enumLookup `endpointNames`, m.binary `endpointName` (one or several)
        endpoint_names: m
            .get("endpoint_names")
            .or_else(|| m.get("endpoint_name"))
            .map(strings),
        homeassistant: m.get("homeassistant").map(to_json),
        endpoint_properties,
        endpoint_labels: labels.map(|l| l.into_iter().map(|l| l.map(|l| l.to_string())).collect()),
    })
}

/// `binary(#{..})`, `numeric(#{..})`, `enum_lookup(#{..})` or `text(#{..})` (herdsman `m.binary` /
/// `m.numeric` / `m.enumLookup` / `m.text`); vendor extends with preset arguments use it too.
pub(crate) fn attribute_extend(kind: &str, m: &Map) -> RhaiResult<Extend> {
    let mut ext = attribute_extend_of(kind, m)?;
    // `tzConvertSet` / `tzConvertGet` replace the converter's (kept only where it has one)
    let set = script_closure(m, "tz_convert_set")?;
    let get = script_closure(m, "tz_convert_get")?;
    for tz in &mut ext.to_zigbee {
        if let (Some(f), true) = (&set, tz.set.is_some()) {
            let f = f.clone();
            *tz = std::mem::take(tz).on_set(move |key, value, s| f.call_set(key, value, s));
        }
        if let (Some(f), true) = (&get, tz.get.is_some()) {
            let f = f.clone();
            *tz = std::mem::take(tz).on_get(move |key, s| f.call_get(key, s));
        }
    }
    Ok(ext)
}

fn attribute_extend_of(kind: &str, m: &Map) -> RhaiResult<Extend> {
    match kind {
        "binary" => Ok(extends::binary(
            attribute_args(m, access::ALL)?,
            pair(m, "value_on")?,
            pair(m, "value_off")?,
        )),
        "numeric" => {
            let attribute = attribute_args(m, access::ALL)?;
            let scale = match m.get("scale") {
                Some(s) if s.is_fnptr() => {
                    if attribute.access & access::SET != 0 {
                        return Err("numeric: a scale function needs a read-only numeric".into());
                    }
                    scale_fn(m, "numeric")?
                }
                // `scale: (value, direction) => ..`
                Some(s) if s.is_map() => {
                    let sides = s.read_lock::<Map>().map(|s| s.clone()).unwrap_or_default();
                    match (
                        script_closure(&sides, "from")?,
                        script_closure(&sides, "to")?,
                    ) {
                        (Some(from), Some(to)) => Some(extends::Scale::Scripts { from, to }),
                        _ => return Err("numeric: a scale map needs 'from' and 'to'".into()),
                    }
                }
                _ => opt_f64(m, "scale").map(extends::Scale::Factor),
            };
            let mut n = extends::NumericArgs {
                scale,
                per_endpoint: numeric_values(m)?,
                ..Default::default()
            };
            if n.per_endpoint.is_none() {
                let v = values_at(m, 0);
                (n.unit, n.value_min, n.value_max, n.value_step, n.precision) =
                    (v.unit, v.value_min, v.value_max, v.value_step, v.precision);
            }
            let mut ext = extends::numeric(attribute, n);
            // `fzConvert` replaces the converter
            if let Some(fz) = native_fz(m, "numeric")? {
                ext.from_zigbee = vec![fz];
            }
            Ok(ext)
        }
        "text" => Ok(extends::text(
            attribute_args(m, access::ALL)?,
            script_closure(m, "validate")?,
        )),
        _ => Ok(extends::enum_lookup(
            attribute_args(m, access::ALL)?,
            lookup_table(m.get("lookup"))?,
        )),
    }
}

const NUMERIC_VALUES: [&str; 5] = ["unit", "value_min", "value_max", "value_step", "precision"];

/// The numeric values of the `i`th endpoint (`i` of a list, or the value given for all).
fn values_at(m: &Map, i: usize) -> extends::NumericValues {
    let at = |k: &str| match each(m, k) {
        (_, Some(list)) => list.get(i).cloned().flatten(),
        (v, None) => v,
    };
    extends::NumericValues {
        // `if (unit) expose.withUnit(unit)`: an empty unit is left out
        unit: at("unit").map(|u| u.to_string()).filter(|u| !u.is_empty()),
        value_min: at("value_min").as_ref().map(to_json),
        value_max: at("value_max").as_ref().map(to_json),
        value_step: at("value_step").as_ref().map(to_json),
        precision: at("precision")
            .and_then(|v| v.as_int().ok())
            .map(|p| p.clamp(0, 10) as u32),
    }
}

/// `unit: [..]`, `value_min: [..]`, ..: the values of each endpoint, when one of them is a list.
fn numeric_values(m: &Map) -> RhaiResult<Option<Vec<extends::NumericValues>>> {
    let Some(len) = NUMERIC_VALUES
        .iter()
        .filter_map(|k| each(m, k).1.map(|l| l.len()))
        .max()
    else {
        return Ok(None);
    };
    if m.get("endpoint_names").map(strings).map(|n| n.len()) != Some(len) {
        return Err("numeric: a list of values needs endpoint_names of the same length".into());
    }
    Ok(Some((0..len).map(|i| values_at(m, i)).collect()))
}

/// `action_enum_lookup(#{ action_lookup, cluster, attribute, endpoint_names, button_lookup,
/// extra_actions, commands, parse })` (herdsman `m.actionEnumLookup`); lookups as `[name, value]`
/// pairs keep their order, `parse: |msg, attribute| ..` returns the value to look up.
pub(crate) fn action_enum_lookup(m: &Map) -> RhaiResult<Extend> {
    let attribute = match m.get("attribute") {
        Some(a) if a.is_map() => {
            let a = a.clone().cast::<Map>();
            opt_u16(&a, "id")
                .ok_or("action_enum_lookup: attribute.id missing")?
                .to_string()
        }
        Some(a) => attr_name(a),
        None => return Err("action_enum_lookup: missing 'attribute'".into()),
    };
    Ok(extends::action_enum_lookup(extends::ActionLookupArgs {
        lookup: lookup_table(m.get("action_lookup"))?,
        cluster: m
            .get("cluster")
            .map(ToString::to_string)
            .ok_or("action_enum_lookup: missing 'cluster'")?,
        attribute,
        endpoint_names: m.get("endpoint_names").map(strings),
        button_lookup: match m.get("button_lookup") {
            Some(b) => Some(lookup_table(Some(b))?),
            None => None,
        },
        extra_actions: m.get("extra_actions").map(strings).unwrap_or_default(),
        commands: m
            .get("commands")
            .map(strings)
            .unwrap_or_default()
            .iter()
            .map(|c| c.parse::<crate::MessageType>())
            .collect::<Result<_, _>>()
            .map_err(|e| e.to_string())?,
        parse: match m.get("parse") {
            Some(f) if f.is_fnptr() => Some(super::super::load::closure(f.clone().cast())?),
            Some(_) => return Err("action_enum_lookup: parse must be a closure".into()),
            None => None,
        },
    }))
}

/// `valueMin` / `valueMax` of a measurement extend (`m.temperature`, `m.pressure`, ...): set on
/// its numeric expose.
pub(super) fn with_value_range(mut ext: Extend, m: &Map) -> Extend {
    if let Some(e) = ext.exposes.first_mut() {
        if let Some(v) = m.get("value_min") {
            e.value_min = Some(Box::new(to_json(v)));
        }
        if let Some(v) = m.get("value_max") {
            e.value_max = Some(Box::new(to_json(v)));
        }
    }
    ext
}

/// A scale function of a read-only numeric (`scale(value, "from")`): `"raw"` for `(v) => v`, or
/// a closure `|v, meta| ..` returning the published value.
pub(super) fn scale_fn(m: &Map, extend: &str) -> RhaiResult<Option<extends::Scale>> {
    match m.get("scale") {
        None => Ok(None),
        Some(s) if s.is_fnptr() => Ok(script_closure(m, "scale")?.map(extends::Scale::Script)),
        Some(s) if s.is_string() && s.to_string() == "raw" => Ok(Some(extends::Scale::From(|v| v))),
        Some(s) => Err(format!("{extend}: unknown scale '{s}'").into()),
    }
}

/// An optional closure argument (`validate: |value, meta| ..`).
fn script_closure(m: &Map, key: &str) -> RhaiResult<Option<crate::ScriptClosure>> {
    m.get(key)
        .map(|f| {
            let ptr = f
                .clone()
                .try_cast::<rhai::FnPtr>()
                .ok_or_else(|| format!("'{key}' must be a function"))?;
            Ok(crate::script::load::closure(ptr)?)
        })
        .transpose()
}

/// A native `from_zigbee` replacing an extend's converter (herdsman `fzConvert`).
fn native_fz(m: &Map, extend: &str) -> RhaiResult<Option<crate::FromZigbee>> {
    m.get("from_zigbee")
        .map(|f| {
            f.clone()
                .try_cast::<crate::FromZigbee>()
                .ok_or_else(|| format!("{extend}: from_zigbee must be a native converter").into())
        })
        .transpose()
}

/// Generic attribute extends: binary, numeric, enum lookup and measurements.
pub(super) fn register_attributes(engine: &mut Engine) {
    for kind in ["binary", "numeric", "enum_lookup", "text"] {
        engine.register_fn(kind, move |m: Map| attribute_extend(kind, &m));
    }
    engine.register_fn("action_enum_lookup", |m: Map| action_enum_lookup(&m));
    for (name, f) in [
        (
            "temperature",
            extends::temperature as fn(Option<ReportingConfig>) -> Extend,
        ),
        ("humidity", extends::humidity),
    ] {
        engine.register_fn(name, move || f(Some(extends::MEASUREMENT_REPORTING)));
        engine.register_fn(name, move |m: Map| -> RhaiResult<Extend> {
            let reporting = match m.get("reporting") {
                Some(r) if r.is_map() => {
                    Some(reporting_config(Some(r), extends::MEASUREMENT_REPORTING)?)
                }
                Some(r) if r.as_bool() == Ok(false) => None,
                _ => Some(extends::MEASUREMENT_REPORTING),
            };
            Ok(with_value_range(f(reporting), &m))
        });
    }
    register_pressure(engine);
}

pub(super) fn register_pressure(engine: &mut Engine) {
    engine.register_fn("pressure", || {
        extends::pressure(Some(extends::PRESSURE_REPORTING), None)
    });
    engine.register_fn("pressure", |m: Map| -> RhaiResult<Extend> {
        let reporting = match m.get("reporting") {
            Some(r) if r.is_map() => Some(reporting_config(Some(r), extends::PRESSURE_REPORTING)?),
            Some(r) if r.as_bool() == Ok(false) => None,
            _ => Some(extends::PRESSURE_REPORTING),
        };
        let fz = native_fz(&m, "pressure")?;
        Ok(with_value_range(extends::pressure(reporting, fz), &m))
    });
}
