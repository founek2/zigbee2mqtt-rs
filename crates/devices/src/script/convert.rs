//! Conversions between Rhai values and JSON / native argument types.

use anyhow::{Result, anyhow};
use rhai::{Array, Dynamic, Map};
use serde_json::Value as Json;

use super::RhaiResult;

/// `endpoint_names: [..]` of an extend.
pub(crate) fn endpoint_names(m: &Map) -> Option<Vec<String>> {
    m.get("endpoint_names").map(strings)
}

/// `#{ l1: 1, l2: 2 }` (sorted by name) or `[["l1", 1], ["l2", 2]]` (in order).
pub(crate) fn endpoint_map(d: Option<&Dynamic>) -> RhaiResult<Vec<(String, u8)>> {
    let id = |v: &Dynamic| -> RhaiResult<u8> {
        v.as_int()
            .ok()
            .and_then(|i| u8::try_from(i).ok())
            .ok_or_else(|| "endpoint IDs must be numbers 0..255".into())
    };
    let Some(d) = d else {
        return err("missing 'endpoints'");
    };
    if let Some(map) = d.clone().try_cast::<Map>() {
        return map
            .iter()
            .map(|(k, v)| Ok((k.to_string(), id(v)?)))
            .collect();
    }
    d.clone()
        .into_array()
        .map_err(|_| "'endpoints' must be a map or an array of [name, id]")?
        .into_iter()
        .map(|i| {
            let a = i
                .into_array()
                .ok()
                .filter(|a| a.len() == 2)
                .ok_or("'endpoints' entries must be [name, id]")?;
            Ok((a[0].to_string(), id(&a[1])?))
        })
        .collect()
}

pub(crate) fn err<T>(msg: impl Into<String>) -> RhaiResult<T> {
    Err(msg.into().into())
}

/// A Rhai byte array (a Node `Buffer`) as bytes, as a `Uint8Array` stores them: the low byte of
/// each integer, anything else 0. For arrays a script edits with `buffer::*` methods.
pub(crate) fn wrapped_bytes(data: &Array) -> Vec<u8> {
    data.iter()
        .map(|b| b.as_int().map_or(0, |i| i.to_le_bytes()[0]))
        .collect()
}

/// A Rhai byte array as bytes, refusing any entry that isn't an integer 0..=255: for bytes a
/// script passes on to a frame or parser, where a wrapped value would hide its mistake.
pub(crate) fn strict_bytes(data: &Array, what: &str) -> RhaiResult<Vec<u8>> {
    data.iter()
        .map(|b| {
            b.as_int()
                .ok()
                .and_then(|b| u8::try_from(b).ok())
                .ok_or_else(|| format!("{what} bytes must be 0..255").into())
        })
        .collect()
}

pub(crate) fn to_json(d: &Dynamic) -> Json {
    normalize_numbers(rhai::serde::from_dynamic(d).unwrap_or(Json::Null))
}

/// JavaScript has a single number type: publish whole floats (`2300.0`) as integers.
fn normalize_numbers(j: Json) -> Json {
    match j {
        Json::Number(n) if n.is_f64() => crate::number_json(n.as_f64().unwrap_or_default()),
        Json::Array(a) => Json::Array(a.into_iter().map(normalize_numbers).collect()),
        Json::Object(o) => Json::Object(
            o.into_iter()
                .map(|(k, v)| (k, normalize_numbers(v)))
                .collect(),
        ),
        other => other,
    }
}

pub(crate) fn to_dyn(j: &Json) -> Dynamic {
    rhai::serde::to_dynamic(j).unwrap_or(Dynamic::UNIT)
}

pub(crate) fn strings(d: &Dynamic) -> Vec<String> {
    if d.is_string() {
        return vec![d.to_string()];
    }
    d.clone()
        .into_array()
        .unwrap_or_default()
        .iter()
        .map(ToString::to_string)
        .collect()
}

pub(crate) fn opt_u16(opts: &Map, key: &str) -> Option<u16> {
    opts.get(key)
        .and_then(|v| v.as_int().ok())
        .and_then(|v| u16::try_from(v).ok())
}

/// An optional integer argument of `function`: `None` when missing, an error when it isn't a
/// `T` (unlike [`opt_u16`], which ignores invalid values).
pub(crate) fn opt_int<T: TryFrom<i64>>(
    m: &Map,
    key: &str,
    function: &str,
) -> RhaiResult<Option<T>> {
    m.get(key)
        .map(|v| {
            v.as_int()
                .ok()
                .and_then(|i| T::try_from(i).ok())
                .ok_or_else(|| format!("{function}: invalid {key} '{v}'").into())
        })
        .transpose()
}

pub(crate) fn attr_name(d: &Dynamic) -> String {
    d.as_int().map_or_else(|_| d.to_string(), |i| i.to_string())
}

pub(crate) fn flag(m: &Map, k: &str, default: bool) -> bool {
    m.get(k).and_then(|v| v.as_bool().ok()).unwrap_or(default)
}

/// A script number (float or integer) as `f64`.
pub(crate) fn number(d: &Dynamic) -> Option<f64> {
    d.as_float()
        .ok()
        .or_else(|| d.as_int().ok().map(|i| i as f64))
}

pub(crate) fn opt_f64(m: &Map, k: &str) -> Option<f64> {
    m.get(k).and_then(number)
}

pub(crate) fn pair(m: &Map, k: &str) -> RhaiResult<(Json, Json)> {
    let a = m
        .get(k)
        .and_then(|v| v.clone().into_array().ok())
        .filter(|a| a.len() == 2)
        .ok_or_else(|| format!("'{k}' must be [state value, attribute value]"))?;
    Ok((to_json(&a[0]), to_json(&a[1])))
}

/// `lookup: #{ name: value }` (sorted by name) or `[[name, value], ...]` (in order).
pub(crate) fn lookup_table(d: Option<&Dynamic>) -> RhaiResult<Vec<(String, Json)>> {
    let Some(d) = d else {
        return err("missing 'lookup'");
    };
    if let Some(map) = d.clone().try_cast::<Map>() {
        return Ok(map
            .iter()
            .map(|(k, v)| (k.to_string(), to_json(v)))
            .collect());
    }
    let items = d
        .clone()
        .into_array()
        .map_err(|_| "'lookup' must be a map or an array of [name, value]")?;
    items
        .into_iter()
        .map(|i| {
            let a = i
                .into_array()
                .ok()
                .filter(|a| a.len() == 2)
                .ok_or("'lookup' entries must be [name, value]")?;
            Ok((a[0].to_string(), to_json(&a[1])))
        })
        .collect()
}

pub(crate) fn get_str(m: &Map, key: &str) -> Result<String> {
    m.get(key)
        .map(ToString::to_string)
        .ok_or_else(|| anyhow!("missing '{key}'"))
}

pub(crate) fn get_array(m: &Map, key: &str) -> Array {
    m.get(key)
        .and_then(|v| v.clone().into_array().ok())
        .unwrap_or_default()
}

pub(crate) fn cast_all<T: Clone + 'static>(items: Array, what: &str) -> Result<Vec<T>> {
    items
        .into_iter()
        .map(|d| {
            let t = d.type_name();
            d.try_cast::<T>()
                .ok_or_else(|| anyhow!("expected {what}, got {t}"))
        })
        .collect()
}

/// The actions of a script's list; a nested list adds its actions in its place
/// (`[zcl::bind(..), reporting::battery_voltage(..)]`, a helper giving several steps).
pub(crate) fn cast_actions(items: Array) -> Result<Vec<crate::Action>> {
    let mut out = Vec::with_capacity(items.len());
    flatten_actions(items, &mut out)?;
    Ok(out)
}

fn flatten_actions(items: Array, out: &mut Vec<crate::Action>) -> Result<()> {
    for item in items {
        if item.is_array() {
            let nested = item
                .into_array()
                .map_err(|t| anyhow!("expected an array, got {t}"))?;
            flatten_actions(nested, out)?;
        } else {
            let t = item.type_name();
            out.push(
                (item.try_cast::<crate::Action>())
                    .ok_or_else(|| anyhow!("expected Action, got {t}"))?,
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_action_lists_are_flattened() {
        let action = |ms: u64| Dynamic::from(crate::Action::Wait { ms });
        let nested: Array = vec![
            action(2),
            vec![action(3), Dynamic::from(Array::new())].into(),
        ];
        let items: Array = vec![action(1), nested.into(), action(4)];
        let waits: Vec<u64> = (cast_actions(items).unwrap().into_iter())
            .map(|a| match a {
                crate::Action::Wait { ms } => ms,
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(waits, [1, 2, 3, 4]);
        let wrong: Array = vec![action(1), vec![Dynamic::from(5_i64)].into()];
        assert_eq!(
            cast_actions(wrong).unwrap_err().to_string(),
            "expected Action, got i64"
        );
    }

    #[test]
    fn byte_arrays() {
        let data: Array = vec![1.into(), 256.into(), (-1).into(), "x".into()];
        assert_eq!(wrapped_bytes(&data), [1, 0, 255, 0]);
        let err = strict_bytes(&data, "payload").unwrap_err();
        assert_eq!(
            err.to_string(),
            "Runtime error: payload bytes must be 0..255"
        );
        assert_eq!(
            strict_bytes(&vec![0.into(), 255.into()], "payload").unwrap(),
            [0, 255]
        );
    }
}
