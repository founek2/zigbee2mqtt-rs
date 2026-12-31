//! `map_options` (zigbee2mqtt settings): the colors of the graphviz network map.

use serde::{Deserialize, Serialize};
use zigbee2mqtt_rs_derive::{EnvOverride, FileOnly, RequiresRestart, SettingsDoc};

use protocol::types::DeviceType;

#[derive(
    Debug,
    Clone,
    Default,
    PartialEq,
    Deserialize,
    Serialize,
    EnvOverride,
    RequiresRestart,
    FileOnly,
    SettingsDoc,
)]
#[serde(default)]
pub struct MapOptions {
    /// The graphviz rendering of the map.
    pub graphviz: GraphvizOptions,
}

#[derive(
    Debug,
    Clone,
    Default,
    PartialEq,
    Deserialize,
    Serialize,
    EnvOverride,
    RequiresRestart,
    FileOnly,
    SettingsDoc,
)]
#[serde(default)]
pub struct GraphvizOptions {
    /// The colors of the nodes and links (CSS colors, `#rrggbb`).
    pub colors: GraphvizColors,
}

#[derive(
    Debug,
    Clone,
    Default,
    PartialEq,
    Deserialize,
    Serialize,
    EnvOverride,
    RequiresRestart,
    FileOnly,
    SettingsDoc,
)]
#[serde(default)]
pub struct GraphvizColors {
    /// The fill of a node.
    pub fill: FillColors,
    /// The text of a node.
    pub font: FontColors,
    /// A link between two nodes.
    pub line: LineColors,
}

/// `map_options.graphviz.colors.fill`
#[derive(
    Debug,
    Clone,
    PartialEq,
    Deserialize,
    Serialize,
    EnvOverride,
    RequiresRestart,
    FileOnly,
    SettingsDoc,
)]
#[serde(default)]
pub struct FillColors {
    /// End devices.
    pub enddevice: String,
    /// The coordinator.
    pub coordinator: String,
    /// Routers.
    pub router: String,
}

impl Default for FillColors {
    fn default() -> Self {
        Self {
            enddevice: "#fff8ce".into(),
            coordinator: "#e04e5d".into(),
            router: "#4ea3e0".into(),
        }
    }
}

/// `map_options.graphviz.colors.font`
#[derive(
    Debug,
    Clone,
    PartialEq,
    Deserialize,
    Serialize,
    EnvOverride,
    RequiresRestart,
    FileOnly,
    SettingsDoc,
)]
#[serde(default)]
pub struct FontColors {
    /// The coordinator.
    pub coordinator: String,
    /// Routers.
    pub router: String,
    /// End devices.
    pub enddevice: String,
}

impl Default for FontColors {
    fn default() -> Self {
        Self {
            coordinator: "#ffffff".into(),
            router: "#ffffff".into(),
            enddevice: "#000000".into(),
        }
    }
}

/// `map_options.graphviz.colors.line`
#[derive(
    Debug,
    Clone,
    PartialEq,
    Deserialize,
    Serialize,
    EnvOverride,
    RequiresRestart,
    FileOnly,
    SettingsDoc,
)]
#[serde(default)]
pub struct LineColors {
    /// A link in use for routing.
    pub active: String,
    /// Any other link.
    pub inactive: String,
}

impl Default for LineColors {
    fn default() -> Self {
        Self {
            active: "#009900".into(),
            inactive: "#994444".into(),
        }
    }
}

impl GraphvizColors {
    /// The fill and font color of a node (anything but a coordinator or router is drawn as an
    /// end device, like zigbee2mqtt).
    pub fn node(&self, device_type: DeviceType) -> (&str, &str) {
        match device_type {
            DeviceType::Coordinator => (&self.fill.coordinator, &self.font.coordinator),
            DeviceType::Router => (&self.fill.router, &self.font.router),
            DeviceType::EndDevice | DeviceType::Unknown | DeviceType::GreenPower => {
                (&self.fill.enddevice, &self.font.enddevice)
            }
        }
    }
}
