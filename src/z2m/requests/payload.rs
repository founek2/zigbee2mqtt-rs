//! Typed request payloads: [`parse`] turns a request payload into a `#[derive(Deserialize)]`
//! struct, with zigbee2mqtt's lenient field types.

use std::str::FromStr;

use serde::de::{DeserializeOwned, Error as _};
use serde::{Deserialize, Deserializer};
use serde_json::Value as Json;

use super::Result;
use crate::z2m::error::ApiError;

/// The payload as `T`; anything that doesn't fit is zigbee2mqtt's `Invalid payload`.
pub(super) fn parse<T: DeserializeOwned>(payload: &Json) -> Result<T> {
    T::deserialize(payload).map_err(|e| {
        tracing::debug!("invalid request payload {payload}: {e}");
        ApiError::InvalidPayload
    })
}

/// [`parse`] for requests whose payload may also be just the value of `key` (a name or ID):
/// `"plug"` is read as `{key: "plug"}`.
pub(super) fn parse_or<T: DeserializeOwned>(payload: &Json, key: &str) -> Result<T> {
    match payload {
        Json::String(_) | Json::Number(_) => parse(&Json::Object(
            [(key.to_string(), payload.clone())].into_iter().collect(),
        )),
        _ => parse(payload),
    }
}

/// A field given as a string or a number (`"5"` or `5`), parsed as `T`.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Loose<T>(pub T);

impl<'de, T: FromStr> Deserialize<'de> for Loose<T> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let text = match Json::deserialize(d)? {
            Json::String(s) => s,
            Json::Number(n) => n.to_string(),
            other => {
                return Err(D::Error::custom(format!(
                    "expected a string or number, got {other}"
                )));
            }
        };
        text.parse()
            .map(Loose)
            .map_err(|_| D::Error::custom(format!("invalid value '{text}'")))
    }
}

impl Loose<String> {
    pub(super) fn as_str(&self) -> &str {
        &self.0
    }
}

/// For `#[serde(default, deserialize_with = "lenient")]`: a value of the wrong type is the
/// default, as zigbee2mqtt ignores it (`"force": "yes"` is not forcing).
pub(super) fn lenient<'de, D: Deserializer<'de>, T: DeserializeOwned + Default>(
    d: D,
) -> Result<T, D::Error> {
    Ok(T::deserialize(Json::deserialize(d)?).unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[derive(Deserialize)]
    struct Request {
        id: Loose<String>,
        #[serde(default, deserialize_with = "lenient")]
        force: bool,
        #[serde(default, deserialize_with = "lenient")]
        manufacturer_code: Option<u16>,
    }

    #[test]
    fn fields_are_lenient_like_zigbee2mqtt() {
        let r: Request =
            parse(&json!({"id": 5, "force": "yes", "manufacturer_code": 70000})).unwrap();
        assert_eq!(r.id.as_str(), "5");
        assert!(!r.force);
        assert_eq!(r.manufacturer_code, None);
        let r: Request = parse_or(&json!("plug"), "id").unwrap();
        assert_eq!(r.id.as_str(), "plug");
        let e = parse::<Request>(&json!({"force": true})).err().unwrap();
        assert_eq!(e.to_string(), "Invalid payload");
    }
}
