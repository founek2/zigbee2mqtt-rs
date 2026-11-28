//! Domain types shared by the protocol, adapter and application layers.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A 64-bit IEEE (EUI-64) address, written as zigbee-herdsman does: `0x` + 16 lowercase hex digits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Ieee(pub u64);

impl fmt::Display for Ieee {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "0x{:016x}", self.0)
    }
}

/// Error for a string that is not an IEEE address.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid IEEE address '{0}'")]
pub struct InvalidIeee(String);

impl FromStr for Ieee {
    type Err = InvalidIeee;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let hex = s.strip_prefix("0x").unwrap_or(s);
        if hex.is_empty() || hex.len() > 16 {
            return Err(InvalidIeee(s.to_string()));
        }
        u64::from_str_radix(hex, 16)
            .map(Self)
            .map_err(|_| InvalidIeee(s.to_string()))
    }
}

impl From<u64> for Ieee {
    fn from(v: u64) -> Self {
        Self(v)
    }
}

impl Serialize for Ieee {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Ieee {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        s.parse().map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_and_parses_like_herdsman() {
        let ieee = Ieee(0x0012_4b00_2222_2222);
        assert_eq!(ieee.to_string(), "0x00124b0022222222");
        assert_eq!("0x00124b0022222222".parse::<Ieee>(), Ok(ieee));
        assert_eq!("00124b0022222222".parse::<Ieee>(), Ok(ieee));
        assert!("0x".parse::<Ieee>().is_err());
        assert!("plug".parse::<Ieee>().is_err());
        assert!("0x00124b00222222221".parse::<Ieee>().is_err());
        assert_eq!(
            serde_json::to_string(&ieee).unwrap(),
            r#""0x00124b0022222222""#
        );
    }
}
