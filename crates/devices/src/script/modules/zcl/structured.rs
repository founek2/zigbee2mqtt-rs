//! `zcl::write_structured`: herdsman's `endpoint.writeStructured(cluster, records, options)`.

use rhai::{Array, Dynamic, FuncRegistration, Map, Module};

use super::options::{FRAME, Options, REQUEST, WRITE_UNDIV};
use super::requests::record_type;
use crate::script::RhaiResult;
use crate::script::convert::{attr_name, to_json};
use crate::{Action, StructuredRecord, ZclAction};
use protocol::zcl::{Indicator, Selector};

/// A record `#{ attribute, selector: #{ indexes: [..], indicator: "whole" | "add" | "remove" },
/// type, value }` (herdsman's `{attrId, selector, dataType, elementData}`); without a selector
/// the whole attribute is written, `selector: ()` (herdsman's `null`) writes none, and without
/// a type (herdsman's `undefined`) the value is written as it is.
fn record(entry: &Dynamic) -> RhaiResult<StructuredRecord> {
    const KEYS: [&str; 4] = ["attribute", "selector", "type", "value"];
    let map = entry
        .read_lock::<Map>()
        .ok_or("zcl::write_structured: each record is a map")?;
    if let Some(k) = map.keys().find(|k| !KEYS.contains(&k.as_str())) {
        return Err(format!(
            "zcl::write_structured: unknown record key '{k}' (expected one of {})",
            KEYS.join(", ")
        )
        .into());
    }
    let field = |k: &str| {
        map.get(k)
            .ok_or_else(|| format!("zcl::write_structured: a record without '{k}'"))
    };
    let data_type = map.get("type").map(record_type).transpose()?.flatten();
    let selector = match map.get("selector") {
        None => Some(Selector::default()),
        Some(s) if s.is_unit() => None,
        Some(s) => Some(selector(s)?),
    };
    Ok(StructuredRecord {
        attribute: attr_name(field("attribute")?),
        selector,
        data_type,
        value: to_json(field("value")?),
    })
}

fn selector(d: &Dynamic) -> RhaiResult<Selector> {
    let map = (d.read_lock::<Map>())
        .ok_or("zcl::write_structured: selector is a map of indexes and indicator")?;
    let indicator = match map.get("indicator").map(ToString::to_string).as_deref() {
        None | Some("whole") => Indicator::Whole,
        Some("add") => Indicator::Add,
        Some("remove") => Indicator::Remove,
        Some(other) => {
            return Err(format!("selector indicator '{other}': whole, add or remove").into());
        }
    };
    let indexes = match map.get("indexes") {
        None => vec![],
        Some(indexes) => (indexes.clone().into_array())
            .map_err(|_| "selector indexes must be an array")?
            .iter()
            .map(|i| {
                (i.as_int().ok())
                    .and_then(|i| u16::try_from(i).ok())
                    .ok_or("selector indexes must be 0..65535")
            })
            .collect::<Result<_, _>>()?,
    };
    Ok(Selector { indicator, indexes })
}

fn write_structured(cluster: &str, records: &Array, opts: &Map) -> RhaiResult<Action> {
    let o = Options::new(
        "write_structured",
        opts,
        &[
            REQUEST,
            FRAME,
            WRITE_UNDIV,
            &["disable_response", "disable_default_response"],
        ],
    )?;
    let records = records.iter().map(record).collect::<RhaiResult<_>>()?;
    let action = ZclAction::WriteStructured {
        endpoint: None,
        cluster: cluster.into(),
        records,
        manufacturer_code: None,
        disable_response: false,
    };
    o.wrap(
        action
            .endpoint(o.endpoint()?)
            .manufacturer(o.manufacturer_code()?)
            .disable_response(o.flag("disable_response")?),
    )
}

pub(super) fn register(m: &mut Module) {
    FuncRegistration::new("write_structured")
        .set_into_module(m, |c: &str, r: Array| write_structured(c, &r, &Map::new()));
    FuncRegistration::new("write_structured")
        .set_into_module(m, |c: &str, r: Array, o: Map| write_structured(c, &r, &o));
}
