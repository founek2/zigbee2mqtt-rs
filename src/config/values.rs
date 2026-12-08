//! Settings whose value is one of a few names (zigbee2mqtt's schema `enum`s), named exactly as in
//! the schema.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// ajv's message for a value outside the schema's `enum` (zigbee2mqtt answers
/// `advanced/last_seen must be equal to one of the allowed values`).
pub(super) const NOT_ALLOWED: &str = "must be equal to one of the allowed values";

/// A name that isn't one of the schema's.
#[derive(Debug)]
pub struct NotAllowed;

impl std::fmt::Display for NotAllowed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(NOT_ALLOWED)
    }
}

impl std::error::Error for NotAllowed {}

/// `as_str`, `FromStr` and serde for an enum setting: `Variant => "name"`, `| "alias"` for older
/// names that are still read.
macro_rules! names {
    ($t:ty { $($variant:ident => $name:literal $(| $alias:literal)*),+ $(,)? }) => {
        impl $t {
            pub fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $name,)+
                }
            }
        }

        impl std::str::FromStr for $t {
            type Err = NotAllowed;

            fn from_str(text: &str) -> Result<Self, NotAllowed> {
                match text {
                    $($name $(| $alias)* => Ok(Self::$variant),)+
                    _ => Err(NotAllowed),
                }
            }
        }

        impl Serialize for $t {
            fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                s.serialize_str(self.as_str())
            }
        }

        impl<'de> Deserialize<'de> for $t {
            fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                String::deserialize(d)?.parse().map_err(serde::de::Error::custom)
            }
        }
    };
}

/// `advanced.log_level`, ordered from the least to the most verbose.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    Error,
    Warning,
    #[default]
    Info,
    Debug,
}

names!(LogLevel {
    Error => "error",
    // `warn` is zigbee2mqtt 1's name (its settings migration renames it)
    Warning => "warning" | "warn",
    Info => "info",
    Debug => "debug",
});

/// `advanced.last_seen`: whether and how state messages carry the device's `last_seen`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LastSeen {
    #[default]
    Disable,
    /// UTC, `2026-12-08T10:00:00.000Z`
    Iso8601,
    /// local time with its offset, `2026-12-08T11:00:00.000+01:00`
    Iso8601Local,
    /// milliseconds since 1970
    Epoch,
}

names!(LastSeen {
    Disable => "disable",
    Iso8601 => "ISO_8601",
    Iso8601Local => "ISO_8601_local",
    Epoch => "epoch",
});

/// `advanced.output`: how the state of a device is published.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Output {
    /// `<name>` with the JSON state
    #[default]
    Json,
    /// `<name>/<attribute>` per attribute
    Attribute,
    AttributeAndJson,
}

names!(Output {
    Json => "json",
    Attribute => "attribute",
    AttributeAndJson => "attribute_and_json",
});

impl Output {
    pub fn json(self) -> bool {
        matches!(self, Self::Json | Self::AttributeAndJson)
    }

    pub fn attributes(self) -> bool {
        matches!(self, Self::Attribute | Self::AttributeAndJson)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// The names of zigbee2mqtt 2.14.3's settings schema (`advanced.log_level`, `last_seen`,
    /// `output`).
    #[test]
    fn names_are_the_schema_s() {
        let names = |v: &[serde_json::Value]| v.to_vec();
        assert_eq!(
            names(&[
                json!(LogLevel::Error),
                json!(LogLevel::Warning),
                json!(LogLevel::Info),
                json!(LogLevel::Debug)
            ]),
            [
                json!("error"),
                json!("warning"),
                json!("info"),
                json!("debug")
            ]
        );
        assert_eq!(
            names(&[
                json!(LastSeen::Disable),
                json!(LastSeen::Iso8601),
                json!(LastSeen::Iso8601Local),
                json!(LastSeen::Epoch)
            ]),
            [
                json!("disable"),
                json!("ISO_8601"),
                json!("ISO_8601_local"),
                json!("epoch")
            ]
        );
        assert_eq!(json!(Output::AttributeAndJson), json!("attribute_and_json"));
        let warn: LogLevel = serde_json::from_value(json!("warn")).unwrap();
        assert_eq!(warn, LogLevel::Warning);
        let err = serde_json::from_value::<LastSeen>(json!("iso_8601")).unwrap_err();
        assert_eq!(err.to_string(), NOT_ALLOWED);
    }
}
