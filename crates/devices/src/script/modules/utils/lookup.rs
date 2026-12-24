//! herdsman's lookups: `utils.getFromLookup`, `utils.getFromLookupByValue`, `utils.getKey`,
//! `utils.validateValue`.

use rhai::{Array, Dynamic, Engine, Map};

use crate::script::RhaiResult;
use crate::script::convert::to_json;
use crate::utils;
use protocol::js;
use serde_json::Value as Json;

/// A lookup of a script: `#{ off: 0, on: 1 }` or `[["on", 1], ["off", 0]]` (herdsman's order).
/// A map's keys come in JavaScript's order of an object's keys: the integers ascending, then the
/// others, which a Rhai map sorts (give pairs to keep herdsman's order of those).
fn lookup_pairs(lookup: &Dynamic) -> RhaiResult<Vec<(String, Dynamic)>> {
    if let Some(map) = lookup.clone().try_cast::<Map>() {
        let pairs = map.into_iter().map(|(k, v)| (k.to_string(), v)).collect();
        return Ok(js::in_key_order(pairs, |(k, _)| k.as_str()));
    }
    lookup
        .clone()
        .into_array()
        .map_err(|_| "get_from_lookup: the lookup must be a map or an array of [key, value]")?
        .into_iter()
        .map(|pair| match pair.into_array() {
            Ok(mut a) if a.len() == 2 => {
                let value = a.pop().unwrap_or_default();
                Ok((a[0].to_string(), value))
            }
            _ => Err("get_from_lookup: lookup entries must be [key, value]".into()),
        })
        .collect()
}

fn lookup_json_pairs(lookup: &Dynamic) -> RhaiResult<Vec<(String, Json)>> {
    let pairs = lookup_pairs(lookup)?.into_iter();
    Ok(pairs.map(|(k, v)| (k, to_json(&v))).collect())
}

/// `utils.getKey(lookup, value, fallback, convertTo)`: the first key whose value is `===`
/// `value` (as [`utils::get_from_lookup_by_value`], `getFromLookupByValue` with a default),
/// else `fallback`; `as_number` is `convertTo` `Number`.
fn get_key(
    lookup: &Dynamic,
    value: &Dynamic,
    fallback: Dynamic,
    as_number: bool,
) -> RhaiResult<Dynamic> {
    // `for (const key in undefined)` finds nothing
    let pairs = if lookup.is_unit() {
        vec![]
    } else {
        lookup_json_pairs(lookup)?
    };
    Ok(
        match utils::get_from_lookup_by_value(&to_json(value), &pairs) {
            Some(key) if as_number => {
                super::js_values::number_dyn(js::number(&Json::String(key.clone())))
            }
            Some(key) => key.clone().into(),
            None => fallback,
        },
    )
}

pub(super) fn register(engine: &mut Engine) {
    // utils.getFromLookup(value, lookup): the value of the key (as given, lower or upper case)
    engine.register_fn(
        "get_from_lookup",
        |value: Dynamic, lookup: Dynamic| -> RhaiResult<Dynamic> {
            let pairs = lookup_pairs(&lookup)?;
            utils::get_from_lookup(&to_json(&value), &pairs)
                .cloned()
                .map_err(|e| e.to_string().into())
        },
    );
    // .. with a default for a string or number that isn't in the lookup
    engine.register_fn(
        "get_from_lookup",
        |value: Dynamic, lookup: Dynamic, default: Dynamic| -> RhaiResult<Dynamic> {
            let pairs = lookup_pairs(&lookup)?;
            let value = to_json(&value);
            match utils::get_from_lookup(&value, &pairs) {
                Ok(found) => Ok(found.clone()),
                Err(_) if value.is_string() || value.is_number() => Ok(default),
                Err(e) => Err(e.to_string().into()),
            }
        },
    );
    // utils.getFromLookupByValue(value, lookup, defaultValue): the key of the value
    engine.register_fn(
        "get_from_lookup_by_value",
        |value: Dynamic, lookup: Dynamic| -> RhaiResult<Dynamic> {
            let pairs = lookup_json_pairs(&lookup)?;
            let value = to_json(&value);
            match utils::get_from_lookup_by_value(&value, &pairs) {
                Some(key) => Ok(key.into()),
                None => Err(utils::value_lookup_error(&value, &pairs).to_string().into()),
            }
        },
    );
    engine.register_fn(
        "get_from_lookup_by_value",
        |value: Dynamic, lookup: Dynamic, default: Dynamic| -> RhaiResult<Dynamic> {
            let pairs = lookup_json_pairs(&lookup)?;
            let key = utils::get_from_lookup_by_value(&to_json(&value), &pairs);
            Ok(key.map_or(default, Into::into))
        },
    );
    // utils.validateValue(value, allowed)
    engine.register_fn(
        "validate_value",
        |value: Dynamic, allowed: Array| -> RhaiResult<()> {
            let allowed: Vec<String> = allowed.iter().map(ToString::to_string).collect();
            let allowed: Vec<&str> = allowed.iter().map(String::as_str).collect();
            utils::validate_value(&to_json(&value), &allowed).map_err(|e| e.to_string().into())
        },
    );
    // utils.getKey(lookup, value), with a fallback, and `Number` as convertTo:
    // `get_key(lookup, value, fallback, "number")`
    engine.register_fn("get_key", |lookup: Dynamic, value: Dynamic| {
        get_key(&lookup, &value, Dynamic::UNIT, false)
    });
    engine.register_fn(
        "get_key",
        |lookup: Dynamic, value: Dynamic, fallback: Dynamic| {
            get_key(&lookup, &value, fallback, false)
        },
    );
    engine.register_fn(
        "get_key",
        |lookup: Dynamic,
         value: Dynamic,
         fallback: Dynamic,
         convert: &str|
         -> RhaiResult<Dynamic> {
            if convert != "number" {
                return Err(format!(
                    "get_key: the key converts only to a \"number\", not \"{convert}\""
                )
                .into());
            }
            get_key(&lookup, &value, fallback, true)
        },
    );
}
