//! zigbee2mqtt's `stringify` (`lib/util/stringify.ts`), with which zigbee2mqtt publishes almost
//! every payload: `JSON.stringify` with the keys of every object sorted.

use std::cmp::Ordering;

use serde_json::Value as Json;

use super::number_to_string;

/// The payload as zigbee2mqtt's `stringify` writes it: keys sorted as JavaScript compares
/// strings (by UTF-16 code unit, so `"10"` before `"2"`), numbers as `Number#toString` writes
/// them (`10`, not `10.0`), strings escaped as `JSON.stringify` escapes them.
pub fn stable_stringify(v: &Json) -> String {
    let mut out = String::new();
    write(&mut out, v);
    out
}

fn write(out: &mut String, v: &Json) {
    match v {
        Json::Null => out.push_str("null"),
        Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Json::Number(n) => match (n.as_i64(), n.as_u64()) {
            (Some(i), _) => out.push_str(&i.to_string()),
            (_, Some(u)) => out.push_str(&u.to_string()),
            _ => match n.as_f64().filter(|f| f.is_finite()) {
                Some(f) => out.push_str(&number_to_string(f)),
                None => out.push_str("null"),
            },
        },
        Json::String(s) => write_str(out, s),
        Json::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write(out, item);
            }
            out.push(']');
        }
        Json::Object(m) => {
            let mut entries: Vec<_> = m.iter().collect();
            entries.sort_by(|a, b| js_cmp(a.0, b.0));
            out.push('{');
            for (i, (key, value)) in entries.into_iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_str(out, key);
                out.push(':');
                write(out, value);
            }
            out.push('}');
        }
    }
}

/// `JSON.stringify` of a string; serde_json escapes the same characters (`"`, `\`, control
/// characters, with `\b \t \n \f \r` and lower case `\u00xx`).
fn write_str(out: &mut String, s: &str) {
    out.push_str(&Json::from(s).to_string());
}

/// JavaScript's `<` on strings: by UTF-16 code unit.
fn js_cmp(a: &str, b: &str) -> Ordering {
    a.encode_utf16().cmp(b.encode_utf16())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn sorts_keys_like_zigbee2mqtt() {
        let v = json!({"b": 1.0, "a": [1.5, "x\"", {"d": null, "c": true}]});
        assert_eq!(
            stable_stringify(&v),
            r#"{"a":[1.5,"x\"",{"c":true,"d":null}],"b":1}"#
        );
        assert_eq!(stable_stringify(&json!("ON")), r#""ON""#);
    }

    /// zigbee2mqtt's `stringify` on the same values (node, zigbee2mqtt 2.14.3).
    #[test]
    fn matches_zigbee2mqtt_output() {
        let v = json!({"2": "b", "10": "a", "1": [], "": {}, "B": 1, "a": 2, "é": 3, "\u{1F600}": 4, "\u{FF61}": 5});
        assert_eq!(
            stable_stringify(&v),
            r#"{"":{},"1":[],"10":"a","2":"b","B":1,"a":2,"é":3,"😀":4,"｡":5}"#
        );
        let v = json!({"t": "tab\tnl\nctl\u{1}q\"bs\\", "n": [0.1, -0.0, 1e21, 1.5e-7, 123456789012u64]});
        assert_eq!(
            stable_stringify(&v),
            r#"{"n":[0.1,0,1e+21,1.5e-7,123456789012],"t":"tab\tnl\nctl\u0001q\"bs\\"}"#
        );
    }
}
