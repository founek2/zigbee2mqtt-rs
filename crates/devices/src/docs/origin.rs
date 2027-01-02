//! `origin` in `docs/verified.yaml`: where a definition comes from, one source or a list of them
//! (`origin: zigbee2mqtt`, `origin: [zigbee2mqtt, zha]`, `origin: "Acme's external converter"`).

use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};

/// A source of a definition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Origin {
    /// Ported from zigbee-herdsman-converters
    Zigbee2mqtt,
    /// From a ZHA quirk (zha-quirks): the whole definition, or, with [`Origin::Zigbee2mqtt`], the
    /// device IDs ZHA lists beside zigbee2mqtt's
    Zha,
    /// Any other source, in words a user understands (an external converter, the device's
    /// messages)
    Other(String),
}

impl Origin {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Zigbee2mqtt => "zigbee2mqtt",
            Self::Zha => "zha",
            Self::Other(text) => text,
        }
    }
}

impl From<String> for Origin {
    fn from(text: String) -> Self {
        match text.as_str() {
            "zigbee2mqtt" => Self::Zigbee2mqtt,
            "zha" => Self::Zha,
            _ => Self::Other(text),
        }
    }
}

impl Serialize for Origin {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for Origin {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        String::deserialize(d).map(Self::from)
    }
}

/// `origin`: one source or a list, at least one, each once.
pub(super) fn one_or_many<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Origin>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum OneOrMany {
        One(Origin),
        Many(Vec<Origin>),
    }
    let origins = match OneOrMany::deserialize(d)? {
        OneOrMany::One(o) => vec![o],
        OneOrMany::Many(list) => list,
    };
    if origins.is_empty() {
        return Err(D::Error::custom("origin: an empty list"));
    }
    if let Some((i, o)) = (origins.iter().enumerate()).find(|(i, o)| origins[..*i].contains(o)) {
        return Err(D::Error::custom(format!(
            "origin: '{}' twice (at {i})",
            o.as_str()
        )));
    }
    Ok(origins)
}
