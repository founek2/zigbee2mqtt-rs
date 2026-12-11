//! Generic attribute extends: `binary`, `numeric`, `enum_lookup`, `text`, `action_enum_lookup`
//! and the measurements.

use rhai::{Engine, Map};

use super::args::{access_value, reporting_config};
use crate::Extend;
use crate::exposes::access;
use crate::extends::{self, ReportingConfig};
use crate::script::RhaiResult;
use crate::script::convert::{
    attr_name, flag, lookup_table, opt_f64, opt_u16, pair, strings, to_json,
};
use protocol::zcl;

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
    Ok(extends::AttributeArgs {
        name: s("name")?,
        cluster: s("cluster")?,
        attribute,
        data_type,
        description: s("description")?,
        access: access_value(m.get("access"), default_access)?,
        reporting,
        entity_category: m.get("entity_category").map(ToString::to_string),
        label: m.get("label").map(ToString::to_string),
        manufacturer_code: opt_u16(m, "manufacturer_code"),
        disable_default_response: flag(m, "disable_default_response", false),
        // m.numeric / m.enumLookup `endpointNames`, m.binary `endpointName` (one or several)
        endpoint_names: m
            .get("endpoint_names")
            .or_else(|| m.get("endpoint_name"))
            .map(strings),
        homeassistant: m.get("homeassistant").map(to_json),
    })
}

/// `binary(#{..})`, `numeric(#{..})`, `enum_lookup(#{..})` or `text(#{..})` (herdsman `m.binary` /
/// `m.numeric` / `m.enumLookup` / `m.text`); vendor extends with preset arguments use it too.
pub(crate) fn attribute_extend(kind: &str, m: &Map) -> RhaiResult<Extend> {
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
                _ => opt_f64(m, "scale").map(extends::Scale::Factor),
            };
            let num = |k: &str| m.get(k).map(to_json);
            let n = extends::NumericArgs {
                // `if (unit) expose.withUnit(unit)`: an empty unit is left out
                unit: m
                    .get("unit")
                    .map(ToString::to_string)
                    .filter(|u| !u.is_empty()),
                value_min: num("value_min"),
                value_max: num("value_max"),
                value_step: num("value_step"),
                scale,
                precision: m
                    .get("precision")
                    .and_then(|v| v.as_int().ok())
                    .map(|p| p.clamp(0, 10) as u32),
            };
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
            e.value_min = Some(to_json(v));
        }
        if let Some(v) = m.get("value_max") {
            e.value_max = Some(to_json(v));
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
