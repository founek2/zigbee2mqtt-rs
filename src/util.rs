//! Small helpers shared by all layers.

/// Current time as milliseconds since the Unix epoch (the unit zigbee2mqtt uses everywhere).
pub fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

/// JavaScript truthiness of a JSON value (`!!value`): `null`, `false`, `0`, `NaN` and `""` are
/// false, everything else (including empty arrays / objects) is true.
pub fn js_truthy(v: &serde_json::Value) -> bool {
    use serde_json::Value as Json;
    match v {
        Json::Null => false,
        Json::Bool(b) => *b,
        Json::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        Json::String(s) => !s.is_empty(),
        Json::Array(_) | Json::Object(_) => true,
    }
}

/// zigbee2mqtt `utils.capitalize`: the first character upper case.
pub fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or_else(String::new, |first| {
        first.to_uppercase().collect::<String>() + c.as_str()
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn truthiness_follows_javascript() {
        for v in [json!(null), json!(false), json!(0), json!(0.0), json!("")] {
            assert!(!js_truthy(&v), "{v}");
        }
        for v in [
            json!(true),
            json!(1),
            json!(-0.5),
            json!("0"),
            json!([]),
            json!({}),
        ] {
            assert!(js_truthy(&v), "{v}");
        }
    }

    #[test]
    fn capitalizes_the_first_character() {
        assert_eq!(
            capitalize("statusChangeNotification"),
            "StatusChangeNotification"
        );
        assert_eq!(capitalize("l1"), "L1");
        assert_eq!(capitalize(""), "");
    }
}
