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

/// The logical type of a device (zigbee-herdsman `DeviceType`, without Green Power devices).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum DeviceType {
    Coordinator,
    Router,
    EndDevice,
    /// Not interviewed yet.
    #[default]
    Unknown,
}

impl DeviceType {
    /// The ZDO node descriptor logical type (0 coordinator, 1 router, 2 end device).
    pub fn from_logical_type(logical_type: u8) -> Self {
        match logical_type {
            0 => Self::Coordinator,
            1 => Self::Router,
            2 => Self::EndDevice,
            _ => Self::Unknown,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Coordinator => "Coordinator",
            Self::Router => "Router",
            Self::EndDevice => "EndDevice",
            Self::Unknown => "Unknown",
        }
    }
}

impl fmt::Display for DeviceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Error for a string that is not a [`DeviceType`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid device type '{0}' (Coordinator, Router, EndDevice or Unknown)")]
pub struct InvalidDeviceType(String);

impl FromStr for DeviceType {
    type Err = InvalidDeviceType;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        [
            Self::Coordinator,
            Self::Router,
            Self::EndDevice,
            Self::Unknown,
        ]
        .into_iter()
        .find(|t| t.as_str() == s)
        .ok_or_else(|| InvalidDeviceType(s.to_string()))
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

    #[test]
    fn device_types_like_herdsman() {
        assert_eq!(DeviceType::from_logical_type(1), DeviceType::Router);
        assert_eq!(DeviceType::from_logical_type(7), DeviceType::Unknown);
        assert_eq!("EndDevice".parse::<DeviceType>(), Ok(DeviceType::EndDevice));
        assert!("GreenPower".parse::<DeviceType>().is_err());
        assert_eq!(
            serde_json::to_string(&DeviceType::Coordinator).unwrap(),
            r#""Coordinator""#
        );
        assert_eq!(
            serde_json::from_str::<DeviceType>(r#""Router""#).unwrap(),
            DeviceType::Router
        );
    }
}
