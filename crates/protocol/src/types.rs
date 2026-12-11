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

impl Ieee {
    /// The address only when `s` is written exactly as herdsman writes it (`0x` + 16 lowercase
    /// hex digits): names in requests and topics are compared as strings by zigbee2mqtt, so
    /// `0X00124B..` names no device.
    pub fn parse_exact(s: &str) -> Option<Self> {
        s.parse().ok().filter(|ieee: &Self| ieee.to_string() == s)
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

/// A device or a group: what cached state, timers and scenes belong to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum EntityId {
    Device(Ieee),
    Group(u16),
}

impl fmt::Display for EntityId {
    /// The IEEE address of a device, the ID of a group (the keys of zigbee2mqtt's `state.json`).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Device(ieee) => ieee.fmt(f),
            Self::Group(id) => id.fmt(f),
        }
    }
}

impl FromStr for EntityId {
    type Err = InvalidIeee;

    /// A group ID (decimal), else an IEEE address written as herdsman writes it.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Ok(id) = s.parse() {
            return Ok(Self::Group(id));
        }
        Ieee::parse_exact(s)
            .map(Self::Device)
            .ok_or_else(|| InvalidIeee(s.to_string()))
    }
}

impl From<Ieee> for EntityId {
    fn from(ieee: Ieee) -> Self {
        Self::Device(ieee)
    }
}

/// The logical type of a device (zigbee-herdsman `DeviceType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum DeviceType {
    Coordinator,
    Router,
    EndDevice,
    /// Not interviewed yet.
    #[default]
    Unknown,
    /// A Green Power device (commissioned, never interviewed).
    GreenPower,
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
            Self::GreenPower => "GreenPower",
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
#[error("invalid device type '{0}' (Coordinator, Router, EndDevice, Unknown or GreenPower)")]
pub struct InvalidDeviceType(String);

impl FromStr for DeviceType {
    type Err = InvalidDeviceType;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        [
            Self::Coordinator,
            Self::Router,
            Self::EndDevice,
            Self::Unknown,
            Self::GreenPower,
        ]
        .into_iter()
        .find(|t| t.as_str() == s)
        .ok_or_else(|| InvalidDeviceType(s.to_string()))
    }
}

/// The `state` of a switch or light in zigbee2mqtt payloads: `"ON"` / `"OFF"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnOff {
    On,
    Off,
}

impl OnOff {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::On => "ON",
            Self::Off => "OFF",
        }
    }

    pub fn is_on(self) -> bool {
        self == Self::On
    }
}

impl From<bool> for OnOff {
    fn from(on: bool) -> Self {
        if on { Self::On } else { Self::Off }
    }
}

/// Error for a string that is neither `on` nor `off`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid state '{0}'")]
pub struct InvalidOnOff(String);

/// Any case, like herdsman's `value.toLowerCase() === "on"`.
impl FromStr for OnOff {
    type Err = InvalidOnOff;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.eq_ignore_ascii_case("on") {
            Ok(Self::On)
        } else if s.eq_ignore_ascii_case("off") {
            Ok(Self::Off)
        } else {
            Err(InvalidOnOff(s.to_string()))
        }
    }
}

impl fmt::Display for OnOff {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for OnOff {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl From<OnOff> for serde_json::Value {
    fn from(state: OnOff) -> Self {
        Self::from(state.as_str())
    }
}

/// The `state` of a cover in zigbee2mqtt payloads: `"OPEN"` / `"CLOSE"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenClose {
    Open,
    Close,
}

impl OpenClose {
    /// `CLOSE` when `closed`, else `OPEN`.
    pub fn closed(closed: bool) -> Self {
        if closed { Self::Close } else { Self::Open }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Open => "OPEN",
            Self::Close => "CLOSE",
        }
    }
}

impl From<OpenClose> for serde_json::Value {
    fn from(state: OpenClose) -> Self {
        Self::from(state.as_str())
    }
}

/// zigbee2mqtt `DEFAULT_BIND_GROUP_ID`: the group number of `default_bind_group`, never a
/// configured group.
pub const DEFAULT_BIND_GROUP_ID: u16 = 901;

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
    fn exact_names_are_written_like_herdsman() {
        let ieee = Ieee(0x0012_4b00_2222_2222);
        assert_eq!(Ieee::parse_exact("0x00124b0022222222"), Some(ieee));
        for name in [
            "0X00124b0022222222",
            "0x00124B0022222222",
            "00124b0022222222",
            "0x1",
        ] {
            assert_eq!(Ieee::parse_exact(name), None, "{name}");
        }
    }

    #[test]
    fn entity_ids_are_state_json_keys() {
        let device = EntityId::Device(Ieee(0x0012_4b00_2222_2222));
        assert_eq!(device.to_string(), "0x00124b0022222222");
        assert_eq!("0x00124b0022222222".parse(), Ok(device));
        assert_eq!(EntityId::Group(5).to_string(), "5");
        assert_eq!("5".parse(), Ok(EntityId::Group(5)));
        assert!("0x1".parse::<EntityId>().is_err());
        assert!("plug".parse::<EntityId>().is_err());
    }

    #[test]
    fn device_types_like_herdsman() {
        assert_eq!(DeviceType::from_logical_type(1), DeviceType::Router);
        assert_eq!(DeviceType::from_logical_type(7), DeviceType::Unknown);
        assert_eq!("EndDevice".parse::<DeviceType>(), Ok(DeviceType::EndDevice));
        assert_eq!("GreenPower".parse(), Ok(DeviceType::GreenPower));
        assert!("Group".parse::<DeviceType>().is_err());
        assert_eq!(
            serde_json::to_string(&DeviceType::Coordinator).unwrap(),
            r#""Coordinator""#
        );
        assert_eq!(
            serde_json::from_str::<DeviceType>(r#""Router""#).unwrap(),
            DeviceType::Router
        );
    }

    #[test]
    fn on_off_is_case_insensitive_and_upper_case_out() {
        assert_eq!("on".parse(), Ok(OnOff::On));
        assert_eq!("Off".parse(), Ok(OnOff::Off));
        assert!("toggle".parse::<OnOff>().is_err());
        assert_eq!(OnOff::from(true).as_str(), "ON");
        assert_eq!(
            serde_json::json!({"state": OnOff::Off}),
            serde_json::json!({"state": "OFF"})
        );
        assert_eq!(serde_json::Value::from(OnOff::On), serde_json::json!("ON"));
    }
}
