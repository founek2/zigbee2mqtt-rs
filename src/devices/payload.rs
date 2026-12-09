//! Typed access to converter payloads: `p.set("battery_low", low)`, `msg.data.get_f64("x")`.
//!
//! Payload keys stay string literals, as in herdsman-converters, so a key greps to both sources.

use serde_json::Value as Json;

use crate::devices::Payload;
use protocol::types::OnOff;

/// Setting a payload property from anything convertible to JSON.
pub trait PayloadExt {
    /// `payload[key] = value`
    fn set(&mut self, key: &str, value: impl Into<Json>);
}

impl PayloadExt for Payload {
    fn set(&mut self, key: &str, value: impl Into<Json>) {
        self.insert(key.to_string(), value.into());
    }
}

/// Typed reads of a property of a JSON object (a payload, or a value that may be an object).
pub trait Fields {
    /// The property `key`, if there is one.
    fn field(&self, key: &str) -> Option<&Json>;

    /// The property `key` unless it is missing or `null` (JavaScript `value.key != null`).
    fn defined(&self, key: &str) -> Option<&Json> {
        self.field(key).filter(|v| !v.is_null())
    }

    fn get_f64(&self, key: &str) -> Option<f64> {
        self.field(key).and_then(Json::as_f64)
    }

    fn get_u64(&self, key: &str) -> Option<u64> {
        self.field(key).and_then(Json::as_u64)
    }

    fn get_i64(&self, key: &str) -> Option<i64> {
        self.field(key).and_then(Json::as_i64)
    }

    fn get_bool(&self, key: &str) -> Option<bool> {
        self.field(key).and_then(Json::as_bool)
    }

    fn get_str(&self, key: &str) -> Option<&str> {
        self.field(key).and_then(Json::as_str)
    }

    /// A `"ON"` / `"OFF"` property in any case (herdsman `value.toLowerCase()`).
    fn get_on_off(&self, key: &str) -> Option<OnOff> {
        self.get_str(key)?.parse().ok()
    }
}

impl Fields for Payload {
    fn field(&self, key: &str) -> Option<&Json> {
        self.get(key)
    }
}

impl Fields for Json {
    fn field(&self, key: &str) -> Option<&Json> {
        self.get(key)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn set_and_typed_reads() {
        let mut p = Payload::new();
        p.set("battery_low", true);
        p.set("battery", 87.5);
        p.set("state", "ON");
        p.set("missing", Option::<u8>::None);
        assert_eq!(
            Json::Object(p.clone()),
            json!({"battery_low": true, "battery": 87.5, "state": "ON", "missing": null})
        );
        assert_eq!(p.get_bool("battery_low"), Some(true));
        assert_eq!(p.get_f64("battery"), Some(87.5));
        assert_eq!(p.get_str("state"), Some("ON"));
        assert_eq!(p.get_u64("battery"), None);
        let v = Json::Object(p);
        assert_eq!(v.get_str("state"), Some("ON"));
        assert_eq!(json!(5).get_str("state"), None);
        assert_eq!(v.get_on_off("state"), Some(OnOff::On));
        assert_eq!(
            json!({"state": "off"}).get_on_off("state"),
            Some(OnOff::Off)
        );
        assert_eq!(json!({"state": "toggle"}).get_on_off("state"), None);
    }
}
