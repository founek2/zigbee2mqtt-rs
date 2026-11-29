//! Cluster table (subset of zigbee-herdsman's cluster definitions) and name resolution,
//! including the per definition custom clusters.

use serde_json::{Map, Value as Json};

use super::dt;

pub struct Attribute {
    pub id: u16,
    pub name: &'static str,
    pub data_type: u8,
}

pub struct Cluster {
    pub id: u16,
    pub name: &'static str,
    pub attributes: &'static [Attribute],
}

macro_rules! attrs {
    ($(($id:expr, $name:expr, $t:expr)),* $(,)?) => {
        &[$(Attribute { id: $id, name: $name, data_type: $t }),*]
    };
}

pub static CLUSTERS: &[Cluster] = &[
    Cluster {
        id: 0x0000,
        name: "genBasic",
        attributes: attrs![
            (0x0000, "zclVersion", dt::UINT8),
            (0x0001, "appVersion", dt::UINT8),
            (0x0002, "stackVersion", dt::UINT8),
            (0x0003, "hwVersion", dt::UINT8),
            (0x0004, "manufacturerName", dt::CHAR_STR),
            (0x0005, "modelId", dt::CHAR_STR),
            (0x0006, "dateCode", dt::CHAR_STR),
            (0x0007, "powerSource", dt::ENUM8),
            (0x4000, "swBuildId", dt::CHAR_STR),
        ],
    },
    Cluster {
        id: 0x0001,
        name: "genPowerCfg",
        attributes: attrs![
            (0x0020, "batteryVoltage", dt::UINT8),
            (0x0021, "batteryPercentageRemaining", dt::UINT8),
            (0x003e, "batteryAlarmState", dt::BITMAP32),
        ],
    },
    Cluster {
        id: 0x0002,
        name: "genDeviceTempCfg",
        attributes: attrs![(0x0000, "currentTemperature", dt::INT16)],
    },
    Cluster {
        id: 0x0003,
        name: "genIdentify",
        attributes: attrs![(0x0000, "identifyTime", dt::UINT16)],
    },
    Cluster {
        id: 0x0004,
        name: "genGroups",
        attributes: &[],
    },
    Cluster {
        id: 0x0005,
        name: "genScenes",
        attributes: &[],
    },
    Cluster {
        id: 0x0006,
        name: "genOnOff",
        attributes: attrs![
            (0x0000, "onOff", dt::BOOL),
            (0x4003, "startUpOnOff", dt::ENUM8)
        ],
    },
    Cluster {
        id: 0x0007,
        name: "genOnOffSwitchCfg",
        attributes: attrs![
            (0x0000, "switchType", dt::ENUM8),
            (0x0010, "switchActions", dt::ENUM8)
        ],
    },
    Cluster {
        id: 0x0008,
        name: "genLevelCtrl",
        attributes: attrs![
            (0x0000, "currentLevel", dt::UINT8),
            (0x0001, "remainingTime", dt::UINT16),
            (0x000f, "options", dt::BITMAP8),
            (0x0010, "onOffTransitionTime", dt::UINT16),
            (0x0011, "onLevel", dt::UINT8),
            (0x0012, "onTransitionTime", dt::UINT16),
            (0x0013, "offTransitionTime", dt::UINT16),
            (0x4000, "startUpCurrentLevel", dt::UINT8),
        ],
    },
    Cluster {
        id: 0x000a,
        name: "genTime",
        attributes: &[],
    },
    Cluster {
        id: 0x000c,
        name: "genAnalogInput",
        attributes: attrs![(0x0055, "presentValue", dt::SINGLE)],
    },
    Cluster {
        id: 0x000d,
        name: "genAnalogOutput",
        attributes: &[],
    },
    Cluster {
        id: 0x0012,
        name: "genMultistateInput",
        attributes: &[],
    },
    Cluster {
        id: 0x0019,
        name: "genOta",
        attributes: &[],
    },
    Cluster {
        id: 0x0020,
        name: "genPollCtrl",
        attributes: &[],
    },
    Cluster {
        id: 0x0500,
        name: "ssIasZone",
        attributes: attrs![
            (0x0000, "zoneState", dt::ENUM8),
            (0x0001, "zoneType", dt::ENUM16),
            (0x0002, "zoneStatus", dt::BITMAP16),
            (0x0010, "iasCieAddr", dt::IEEE_ADDR),
            (0x0011, "zoneId", dt::UINT8),
            (0x0012, "numZoneSensitivityLevelsSupported", dt::UINT8),
            (0x0013, "currentZoneSensitivityLevel", dt::UINT8),
        ],
    },
    Cluster {
        id: 0x0702,
        name: "seMetering",
        attributes: attrs![
            (0x0000, "currentSummDelivered", dt::UINT48),
            (0x0001, "currentSummReceived", dt::UINT48),
            (0x0300, "unitOfMeasure", dt::ENUM8),
            (0x0301, "multiplier", dt::UINT24),
            (0x0302, "divisor", dt::UINT24),
            (0x0400, "instantaneousDemand", dt::INT24),
        ],
    },
    Cluster {
        id: 0x0102,
        name: "closuresWindowCovering",
        attributes: &[],
    },
    Cluster {
        id: 0x0300,
        name: "lightingColorCtrl",
        attributes: attrs![
            (0x0000, "currentHue", dt::UINT8),
            (0x0001, "currentSaturation", dt::UINT8),
            (0x0003, "currentX", dt::UINT16),
            (0x0004, "currentY", dt::UINT16),
            (0x0007, "colorTemperature", dt::UINT16),
            (0x0008, "colorMode", dt::ENUM8),
            (0x000f, "options", dt::BITMAP8),
            (0x4000, "enhancedCurrentHue", dt::UINT16),
            (0x4001, "enhancedColorMode", dt::ENUM8),
            (0x400a, "colorCapabilities", dt::BITMAP16),
            (0x400b, "colorTempPhysicalMin", dt::UINT16),
            (0x400c, "colorTempPhysicalMax", dt::UINT16),
            (0x4010, "startUpColorTemperature", dt::UINT16),
        ],
    },
    Cluster {
        id: 0x0400,
        name: "msIlluminanceMeasurement",
        attributes: attrs![
            (0x0000, "measuredValue", dt::UINT16),
            (0x0001, "minMeasuredValue", dt::UINT16),
            (0x0002, "maxMeasuredValue", dt::UINT16)
        ],
    },
    Cluster {
        id: 0x0402,
        name: "msTemperatureMeasurement",
        attributes: attrs![(0x0000, "measuredValue", dt::INT16)],
    },
    Cluster {
        id: 0x0405,
        name: "msRelativeHumidity",
        attributes: attrs![(0x0000, "measuredValue", dt::UINT16)],
    },
    Cluster {
        id: 0x0406,
        name: "msOccupancySensing",
        attributes: attrs![
            (0x0000, "occupancy", dt::BITMAP8),
            (0x0001, "occupancySensorType", dt::ENUM8),
            (0x0010, "pirOToUDelay", dt::UINT16),
            (0x0011, "pirUToODelay", dt::UINT16),
            (0x0012, "pirUToOThreshold", dt::UINT8),
            (0x0020, "ultrasonicOToUDelay", dt::UINT16),
            (0x0021, "ultrasonicUToODelay", dt::UINT16),
            (0x0022, "ultrasonicUToOThreshold", dt::UINT8)
        ],
    },
    Cluster {
        id: 0x040c,
        name: "msCarbonMonoxide",
        attributes: attrs![
            (0x0000, "measuredValue", dt::SINGLE),
            (0x0001, "minMeasuredValue", dt::SINGLE),
            (0x0002, "maxMeasuredValue", dt::SINGLE),
            (0x0003, "tolerance", dt::SINGLE)
        ],
    },
    Cluster {
        id: 0x0b05,
        name: "haDiagnostic",
        attributes: &[],
    },
    Cluster {
        id: 0x0b04,
        name: "haElectricalMeasurement",
        attributes: attrs![
            (0x0300, "acFrequency", dt::UINT16),
            (0x0400, "acFrequencyMultiplier", dt::UINT16),
            (0x0401, "acFrequencyDivisor", dt::UINT16),
            (0x0505, "rmsVoltage", dt::UINT16),
            (0x0508, "rmsCurrent", dt::UINT16),
            (0x050b, "activePower", dt::INT16),
            (0x050f, "apparentPower", dt::UINT16),
            (0x0510, "powerFactor", dt::INT8),
            (0x0600, "acVoltageMultiplier", dt::UINT16),
            (0x0601, "acVoltageDivisor", dt::UINT16),
            (0x0602, "acCurrentMultiplier", dt::UINT16),
            (0x0603, "acCurrentDivisor", dt::UINT16),
            (0x0604, "acPowerMultiplier", dt::UINT16),
            (0x0605, "acPowerDivisor", dt::UINT16),
        ],
    },
    Cluster {
        id: 0x1000,
        name: "touchlink",
        attributes: &[],
    },
    Cluster {
        id: 0xfcc0,
        name: "manuSpecificLumi",
        attributes: attrs![(0x0009, "mode", dt::UINT8)],
    },
    Cluster {
        id: 0xef00,
        name: "manuSpecificTuya",
        attributes: &[],
    },
];

/// An attribute added by herdsman-converters `deviceAddCustomCluster`.
#[derive(Clone, Debug, PartialEq)]
pub struct CustomAttribute {
    pub id: u16,
    pub name: String,
    pub data_type: u8,
    pub manufacturer_code: Option<u16>,
}

/// herdsman-converters `deviceAddCustomCluster`: a manufacturer cluster, or extra attributes of a
/// standard cluster (same name), known only to the devices of one definition.
#[derive(Clone, Debug, PartialEq)]
pub struct CustomCluster {
    pub id: u16,
    pub name: String,
    pub attributes: Vec<CustomAttribute>,
}

/// Cluster / attribute name resolution for one device: its custom clusters first, then the
/// standard table (like herdsman's `Zcl.Utils.getCluster(.., device.customClusters)`).
#[derive(Clone, Copy, Default)]
pub struct Clusters<'a> {
    pub custom: &'a [CustomCluster],
}

impl<'a> Clusters<'a> {
    pub fn new(custom: &'a [CustomCluster]) -> Self {
        Self { custom }
    }

    fn custom_by_id(&self, id: u16) -> impl Iterator<Item = &'a CustomCluster> {
        self.custom.iter().filter(move |c| c.id == id)
    }

    pub fn cluster_name(&self, id: u16) -> String {
        self.custom_by_id(id)
            .next()
            .map_or_else(|| cluster_name(id), |c| c.name.clone())
    }

    pub fn resolve_cluster(&self, name: &str) -> Option<u16> {
        self.custom
            .iter()
            .find(|c| c.name == name)
            .map(|c| c.id)
            .or_else(|| resolve_cluster(name))
    }

    /// Attribute name for a received attribute id, preferring an attribute with a matching
    /// manufacturer code.
    pub fn attribute_name(
        &self,
        cluster: u16,
        attr: u16,
        manufacturer_code: Option<u16>,
    ) -> String {
        let custom: Vec<&CustomAttribute> = self
            .custom_by_id(cluster)
            .flat_map(|c| &c.attributes)
            .filter(|a| a.id == attr)
            .collect();
        custom
            .iter()
            .find(|a| a.manufacturer_code == manufacturer_code)
            .or_else(|| custom.iter().find(|a| a.manufacturer_code.is_none()))
            .map_or_else(|| attribute_name(cluster, attr), |a| a.name.clone())
    }

    /// `(id, data type, manufacturer code)` of an attribute given by name or number.
    pub fn resolve_attribute(
        &self,
        cluster: u16,
        name: &str,
    ) -> Option<(u16, Option<u8>, Option<u16>)> {
        let custom = || self.custom_by_id(cluster).flat_map(|c| &c.attributes);
        if let Some(a) = custom().find(|a| a.name == name) {
            return Some((a.id, Some(a.data_type), a.manufacturer_code));
        }
        let (id, dt) = resolve_attribute(cluster, name)?;
        if dt.is_none()
            && let Some(a) = custom()
                .find(|a| a.id == id && a.manufacturer_code.is_none())
                .or_else(|| custom().find(|a| a.id == id))
        {
            return Some((id, Some(a.data_type), a.manufacturer_code));
        }
        Some((id, dt, None))
    }

    pub fn named_data(
        self,
        cluster: u16,
        manufacturer_code: Option<u16>,
        attrs: impl IntoIterator<Item = (u16, Json)>,
    ) -> Map<String, Json> {
        attrs
            .into_iter()
            .map(|(id, v)| (self.attribute_name(cluster, id, manufacturer_code), v))
            .collect()
    }
}

pub fn cluster_by_id(id: u16) -> Option<&'static Cluster> {
    CLUSTERS.iter().find(|c| c.id == id)
}

pub fn cluster_by_name(name: &str) -> Option<&'static Cluster> {
    CLUSTERS.iter().find(|c| c.name == name)
}

/// Cluster name as herdsman reports it, falling back to the numeric id.
pub fn cluster_name(id: u16) -> String {
    cluster_by_id(id).map_or_else(|| id.to_string(), |c| c.name.to_string())
}

/// Resolve a cluster given either by name or as a number.
pub fn resolve_cluster(name: &str) -> Option<u16> {
    cluster_by_name(name)
        .map(|c| c.id)
        .or_else(|| parse_number(name))
}

pub fn attribute_name(cluster: u16, attr: u16) -> String {
    cluster_by_id(cluster)
        .and_then(|c| c.attributes.iter().find(|a| a.id == attr))
        .map_or_else(|| attr.to_string(), |a| a.name.to_string())
}

/// Resolve an attribute given either by name or as a number, with its data type if known.
pub fn resolve_attribute(cluster: u16, name: &str) -> Option<(u16, Option<u8>)> {
    if let Some(a) =
        cluster_by_id(cluster).and_then(|c| c.attributes.iter().find(|a| a.name == name))
    {
        return Some((a.id, Some(a.data_type)));
    }
    let id = parse_number(name)?;
    let data_type = cluster_by_id(cluster)
        .and_then(|c| c.attributes.iter().find(|a| a.id == id))
        .map(|a| a.data_type);
    Some((id, data_type))
}

fn parse_number(s: &str) -> Option<u16> {
    match s.strip_prefix("0x") {
        Some(hex) => u16::from_str_radix(hex, 16).ok(),
        None => s.parse().ok(),
    }
}
