//! Reading YAML as zigbee2mqtt's js-yaml does: keys of a mapping are strings (JavaScript object
//! keys), and an integer beyond 64 bits is a number (a float), not an error.

use std::fmt;

use serde::Deserialize;
use serde::de::{self, EnumAccess, MapAccess, SeqAccess, VariantAccess, Visitor};
use serde_yaml::value::{Tag, TaggedValue};
use serde_yaml::{Mapping, Value};

/// The document of `text`.
pub(super) fn parse(text: &str) -> Result<Value, serde_yaml::Error> {
    serde_yaml::from_str::<JsYaml>(text).map(|v| v.0)
}

/// A value read through [`JsVisitor`].
struct JsYaml(Value);

impl<'de> Deserialize<'de> for JsYaml {
    fn deserialize<D: de::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_any(JsVisitor).map(JsYaml)
    }
}

/// The key as JavaScript writes it (`1` → `"1"`, `1.5` → `"1.5"`, `true` → `"true"`).
fn key_of(key: Value) -> Value {
    let text = match &key {
        Value::Null => "null".to_owned(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => match (n.as_i64(), n.as_u64(), n.as_f64()) {
            (Some(i), _, _) => i.to_string(),
            (_, Some(u), _) => u.to_string(),
            (_, _, Some(f)) => protocol::js::number_to_string(f),
            _ => return key,
        },
        Value::String(_) | Value::Sequence(_) | Value::Mapping(_) | Value::Tagged(_) => {
            return key;
        }
    };
    Value::String(text)
}

struct JsVisitor;

impl<'de> Visitor<'de> for JsVisitor {
    type Value = Value;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("any YAML value")
    }

    fn visit_bool<E>(self, b: bool) -> Result<Value, E> {
        Ok(Value::Bool(b))
    }

    fn visit_i64<E>(self, i: i64) -> Result<Value, E> {
        Ok(Value::Number(i.into()))
    }

    fn visit_u64<E>(self, u: u64) -> Result<Value, E> {
        Ok(Value::Number(u.into()))
    }

    #[expect(
        clippy::cast_precision_loss,
        reason = "js-yaml reads an integer beyond 64 bits as a JavaScript number"
    )]
    fn visit_i128<E>(self, i: i128) -> Result<Value, E> {
        Ok(Value::Number((i as f64).into()))
    }

    #[expect(
        clippy::cast_precision_loss,
        reason = "js-yaml reads an integer beyond 64 bits as a JavaScript number"
    )]
    fn visit_u128<E>(self, u: u128) -> Result<Value, E> {
        Ok(Value::Number((u as f64).into()))
    }

    fn visit_f64<E>(self, f: f64) -> Result<Value, E> {
        Ok(Value::Number(f.into()))
    }

    fn visit_str<E>(self, s: &str) -> Result<Value, E> {
        Ok(Value::String(s.to_owned()))
    }

    fn visit_string<E>(self, s: String) -> Result<Value, E> {
        Ok(Value::String(s))
    }

    fn visit_unit<E>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_none<E>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_some<D: de::Deserializer<'de>>(self, d: D) -> Result<Value, D::Error> {
        JsYaml::deserialize(d).map(|v| v.0)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Value, A::Error> {
        let mut items = Vec::new();
        while let Some(JsYaml(item)) = seq.next_element()? {
            items.push(item);
        }
        Ok(Value::Sequence(items))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Value, A::Error> {
        let mut mapping = Mapping::new();
        while let Some((JsYaml(key), JsYaml(value))) = map.next_entry()? {
            let key = key_of(key);
            if mapping.contains_key(&key) {
                // js-yaml: `duplicated mapping key`, also for `1` and `'1'`
                let name = key.as_str().unwrap_or("?");
                return Err(de::Error::custom(format!(
                    "duplicated mapping key '{name}'"
                )));
            }
            mapping.insert(key, value);
        }
        Ok(Value::Mapping(mapping))
    }

    fn visit_enum<A: EnumAccess<'de>>(self, data: A) -> Result<Value, A::Error> {
        let (tag, contents) = data.variant::<String>()?;
        let JsYaml(value) = contents.newtype_variant()?;
        Ok(Value::Tagged(Box::new(TaggedValue {
            tag: Tag::new(tag),
            value,
        })))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_strings_as_in_javascript() {
        let v = parse("groups:\n  1:\n    friendly_name: a\n  0x10: {}\n  1.5: {}\n  true: {}\n")
            .unwrap();
        let groups = v["groups"].as_mapping().unwrap();
        let keys: Vec<&str> = groups.keys().map(|k| k.as_str().unwrap()).collect();
        assert_eq!(keys, ["1", "16", "1.5", "true"]);
        assert_eq!(v["groups"]["1"]["friendly_name"], Value::from("a"));
    }

    #[test]
    fn integers_beyond_64_bits_are_numbers() {
        let v = parse("a: 123456789012345678901234567890\nb: -99999999999999999999\n").unwrap();
        assert_eq!(v["a"].as_f64(), Some(1.234_567_890_123_456_8e29));
        assert_eq!(v["b"].as_f64(), Some(-1e20));
    }

    #[test]
    fn a_key_given_twice_is_refused() {
        let e = parse("groups:\n  1: {}\n  '1': {}\n").unwrap_err();
        assert!(e.to_string().contains("duplicated mapping key '1'"), "{e}");
    }

    #[test]
    fn tags_are_kept() {
        let v = parse("a: !custom 5\n").unwrap();
        let Value::Tagged(t) = &v["a"] else {
            panic!("{v:?}")
        };
        assert_eq!(t.tag, Tag::new("custom"));
        assert_eq!(t.value, Value::from(5));
    }
}
