//! Cluster table (zigbee-herdsman's cluster definitions) and name resolution,
//! including the per definition custom clusters.

use std::sync::LazyLock;

use indexmap::IndexMap;
use serde_json::value::RawValue;
use serde_json::{Map, Value as Json};

use super::commands::Command;
use super::dt;

pub struct Attribute {
    pub id: u16,
    pub name: String,
    pub data_type: u8,
    /// Manufacturer specific attribute of a standard cluster
    pub manufacturer_code: Option<u16>,
}

pub struct Cluster {
    pub id: u16,
    pub name: String,
    pub attributes: Vec<Attribute>,
}

/// zigbee-herdsman's `Zcl.Clusters` and herdsman-converters' `ACTIONS` names (generated from
/// zigbee-herdsman / zigbee-herdsman-converters 26.125.0): the table zigbee2mqtt publishes as
/// `bridge/definitions`.
static HERDSMAN_JSON: &str = include_str!("herdsman_clusters.json");

/// The `clusters` and `actions` sections of [`HERDSMAN_JSON`] as slices of the embedded text:
/// `bridge/definitions` is spliced together from them, nothing of the (large) table is parsed
/// into a [`Json`] tree and kept.
#[derive(serde::Deserialize)]
pub struct HerdsmanRaw {
    #[serde(borrow)]
    pub clusters: &'static RawValue,
    #[serde(borrow)]
    pub actions: &'static RawValue,
}

pub static HERDSMAN: LazyLock<HerdsmanRaw> =
    LazyLock::new(|| serde_json::from_str(HERDSMAN_JSON).expect("herdsman_clusters.json"));

/// The attributes and commands of a cluster of herdsman's table as the table writes them, by
/// name: a custom cluster named like it extends it (herdsman's `addCustomCluster`), and
/// `bridge/definitions` publishes the two merged.
#[derive(serde::Deserialize)]
pub struct HerdsmanClusterRaw {
    #[serde(borrow, default)]
    pub attributes: IndexMap<&'static str, &'static RawValue>,
    #[serde(borrow, default)]
    pub commands: IndexMap<&'static str, &'static RawValue>,
    #[serde(borrow, default, rename = "commandsResponse")]
    pub commands_response: IndexMap<&'static str, &'static RawValue>,
}

static HERDSMAN_RAW_CLUSTERS: LazyLock<IndexMap<&'static str, HerdsmanClusterRaw>> =
    LazyLock::new(|| {
        serde_json::from_str(HERDSMAN.clusters.get()).expect("herdsman_clusters.json clusters")
    });

/// The cluster of herdsman's table named `name`, as the table writes it.
pub fn herdsman_cluster_raw(name: &str) -> Option<&'static HerdsmanClusterRaw> {
    HERDSMAN_RAW_CLUSTERS.get(name)
}

/// The fields of a herdsman cluster the codec needs (commands etc. are skipped).
#[derive(serde::Deserialize)]
struct RawCluster {
    #[serde(rename = "ID")]
    id: Option<u64>,
    attributes: Option<IndexMap<String, RawAttribute>>,
}

#[derive(serde::Deserialize)]
struct RawAttribute {
    #[serde(rename = "ID")]
    id: Option<u64>,
    #[serde(rename = "type")]
    data_type: Option<u64>,
    #[serde(rename = "manufacturerCode")]
    manufacturer_code: Option<u64>,
}

fn u16_of(v: Option<u64>) -> Option<u16> {
    v.and_then(|n| u16::try_from(n).ok())
}

fn parse_cluster(name: String, c: RawCluster) -> Option<Cluster> {
    let attributes = c
        .attributes?
        .into_iter()
        .filter_map(|(name, a)| {
            Some(Attribute {
                id: u16_of(a.id)?,
                name,
                data_type: a.data_type.and_then(|t| u8::try_from(t).ok())?,
                manufacturer_code: u16_of(a.manufacturer_code),
            })
        })
        .collect();
    Some(Cluster {
        id: u16_of(c.id)?,
        name,
        attributes,
    })
}

/// The cluster table: zigbee-herdsman's clusters plus `manuSpecificLumi` (a herdsman-converters
/// custom cluster used by the Lumi converters).
pub static CLUSTERS: LazyLock<Vec<Cluster>> = LazyLock::new(|| {
    // typed and in file order (the first of two clusters / attributes sharing an ID wins)
    let raw: IndexMap<String, RawCluster> =
        serde_json::from_str(HERDSMAN.clusters.get()).expect("herdsman_clusters.json clusters");
    let mut clusters: Vec<Cluster> = raw
        .into_iter()
        .filter_map(|(n, c)| parse_cluster(n, c))
        .collect();
    clusters.push(Cluster {
        id: 0xfcc0,
        name: "manuSpecificLumi".into(),
        attributes: vec![Attribute {
            id: 0x0009,
            name: "mode".into(),
            data_type: dt::UINT8,
            manufacturer_code: None,
        }],
    });
    clusters
});

/// An attribute added by herdsman-converters `deviceAddCustomCluster`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CustomAttribute {
    pub id: u16,
    pub name: String,
    pub data_type: u8,
    pub manufacturer_code: Option<u16>,
    /// herdsman's `write`: the attribute may be written (shown in `bridge/definitions`)
    pub write: bool,
    /// herdsman's `min` / `max` of the value (shown in `bridge/definitions`)
    pub min: Option<i64>,
    pub max: Option<i64>,
}

impl CustomAttribute {
    /// A read only attribute without a manufacturer code or bounds.
    pub fn new(id: u16, name: &str, data_type: u8) -> Self {
        Self {
            id,
            name: name.into(),
            data_type,
            ..Self::default()
        }
    }

    /// herdsman's `write: true`, with its `max` when given.
    #[must_use]
    pub fn writable(mut self, max: Option<i64>) -> Self {
        self.write = true;
        self.max = max;
        self
    }
}

/// herdsman-converters `deviceAddCustomCluster`: a manufacturer cluster, or extra attributes of a
/// standard cluster (same name), known only to the devices of one definition.
#[derive(Clone, Debug, PartialEq)]
pub struct CustomCluster {
    pub id: u16,
    pub name: String,
    pub attributes: Vec<CustomAttribute>,
    /// The cluster's `manufacturerCode`: the default of requests to it whose attributes carry
    /// none (and of its commands).
    pub manufacturer_code: Option<u16>,
    /// Client to server commands (herdsman `commands`); a cluster named like one of herdsman's
    /// table adds them to the table's.
    pub commands: Vec<Command>,
    /// Server to client commands (herdsman `commandsResponse`).
    pub commands_response: Vec<Command>,
}

impl CustomCluster {
    /// A cluster whose attributes `(id, name, data type)` all carry `manufacturer_code`.
    pub fn new(
        id: u16,
        name: &str,
        attributes: &[(u16, &str, u8)],
        manufacturer_code: Option<u16>,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            attributes: attributes
                .iter()
                .map(|(id, name, data_type)| CustomAttribute {
                    manufacturer_code,
                    ..CustomAttribute::new(*id, name, *data_type)
                })
                .collect(),
            manufacturer_code: None,
            commands: vec![],
            commands_response: vec![],
        }
    }

    /// herdsman's `commands` and `commandsResponse`, as herdsman-converters writes them
    /// (`{name: {name, ID, parameters, response?}}`).
    ///
    /// # Panics
    /// When they aren't in herdsman's shape: they are copied from herdsman-converters' source.
    #[must_use]
    pub fn with_commands(mut self, commands: Json, commands_response: Json) -> Self {
        self.commands = Command::parse_all(commands).expect("herdsman's commands");
        self.commands_response =
            Command::parse_all(commands_response).expect("herdsman's commandsResponse");
        self
    }

    /// The cluster's own `manufacturerCode`.
    #[must_use]
    pub fn manufacturer(mut self, code: u16) -> Self {
        self.manufacturer_code = Some(code);
        self
    }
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

    /// herdsman `getCluster(id, manufacturerCode, customClusters)` among the custom clusters:
    /// the first with the ID, unless a later one has the frame's manufacturer code or none.
    pub(super) fn custom_for_id(
        &self,
        id: u16,
        manufacturer_code: Option<u16>,
    ) -> Option<&'a CustomCluster> {
        let mut first = None;
        for c in self.custom_by_id(id) {
            if (manufacturer_code.is_some() && c.manufacturer_code == manufacturer_code)
                || c.manufacturer_code.is_none()
            {
                return Some(c);
            }
            first.get_or_insert(c);
        }
        first
    }

    /// The manufacturer code of a request to cluster `id`: `code` (given, or that of a
    /// manufacturer specific attribute), else the custom cluster's `manufacturerCode` (that of
    /// its last definition, like herdsman's `addCustomCluster`, which replaces the earlier one).
    pub fn request_manufacturer(&self, id: u16, code: Option<u16>) -> Option<u16> {
        code.or_else(|| {
            self.custom_by_id(id)
                .last()
                .and_then(|c| c.manufacturer_code)
        })
    }

    pub fn cluster_name(&self, id: u16) -> String {
        self.custom_for_id(id, None)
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
        self.find_attribute_name(cluster, attr, manufacturer_code)
            .unwrap_or_else(|| attr.to_string())
    }

    /// The name of a known attribute (herdsman `getClusterAttribute` with the device's custom
    /// clusters); `None` for an attribute neither knows.
    pub fn find_attribute_name(
        &self,
        cluster: u16,
        attr: u16,
        manufacturer_code: Option<u16>,
    ) -> Option<String> {
        let custom: Vec<&CustomAttribute> = self
            .custom_by_id(cluster)
            .flat_map(|c| &c.attributes)
            .filter(|a| a.id == attr)
            .collect();
        custom
            .iter()
            .find(|a| a.manufacturer_code == manufacturer_code)
            .or_else(|| custom.iter().find(|a| a.manufacturer_code.is_none()))
            .map(|a| a.name.clone())
            .or_else(|| find_attribute_name_for(cluster, attr, manufacturer_code))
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
        let (id, dt, mfr) = resolve_attribute_mfr(cluster, name)?;
        if dt.is_none()
            && let Some(a) = custom()
                .find(|a| a.id == id && a.manufacturer_code.is_none())
                .or_else(|| custom().find(|a| a.id == id))
        {
            return Some((id, Some(a.data_type), a.manufacturer_code));
        }
        Some((id, dt, mfr))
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

/// The cluster with `id` (herdsman's first, when two share an ID).
pub fn cluster_by_id(id: u16) -> Option<&'static Cluster> {
    CLUSTERS.iter().find(|c| c.id == id)
}

pub fn cluster_by_name(name: &str) -> Option<&'static Cluster> {
    CLUSTERS.iter().find(|c| c.name == name)
}

/// Cluster name as herdsman reports it, falling back to the numeric id.
pub fn cluster_name(id: u16) -> String {
    cluster_by_id(id).map_or_else(|| id.to_string(), |c| c.name.clone())
}

/// Resolve a cluster given either by name or as a number.
pub fn resolve_cluster(name: &str) -> Option<u16> {
    cluster_by_name(name)
        .map(|c| c.id)
        .or_else(|| parse_number(name))
}

pub fn attribute_name(cluster: u16, attr: u16) -> String {
    attribute_name_for(cluster, attr, None)
}

/// herdsman `getClusterAttribute` by ID: the attribute of the frame's manufacturer, else the
/// standard one (manufacturer specific attributes need their manufacturer code).
pub fn attribute_name_for(cluster: u16, attr: u16, manufacturer_code: Option<u16>) -> String {
    find_attribute_name_for(cluster, attr, manufacturer_code).unwrap_or_else(|| attr.to_string())
}

/// [`attribute_name_for`] of a known attribute; `None` for one the table doesn't have.
fn find_attribute_name_for(
    cluster: u16,
    attr: u16,
    manufacturer_code: Option<u16>,
) -> Option<String> {
    let candidates = || {
        cluster_by_id(cluster)
            .into_iter()
            .flat_map(|c| c.attributes.iter().filter(move |a| a.id == attr))
    };
    candidates()
        .find(|a| manufacturer_code.is_some() && a.manufacturer_code == manufacturer_code)
        .or_else(|| candidates().find(|a| a.manufacturer_code.is_none()))
        .map(|a| a.name.clone())
}

/// Resolve an attribute given either by name or as a number, with its data type if known.
/// Resolve an attribute given by name or number: `(id, data type if known, manufacturer code of a
/// manufacturer specific attribute)`.
pub fn resolve_attribute_mfr(cluster: u16, name: &str) -> Option<(u16, Option<u8>, Option<u16>)> {
    if let Some(a) =
        cluster_by_id(cluster).and_then(|c| c.attributes.iter().find(|a| a.name == name))
    {
        return Some((a.id, Some(a.data_type), a.manufacturer_code));
    }
    let id = parse_number(name)?;
    let data_type = cluster_by_id(cluster)
        .and_then(|c| {
            let standard = c
                .attributes
                .iter()
                .filter(|a| a.manufacturer_code.is_none());
            standard.clone().find(|a| a.id == id)
        })
        .map(|a| a.data_type);
    Some((id, data_type, None))
}

fn parse_number(s: &str) -> Option<u16> {
    match s.strip_prefix("0x") {
        Some(hex) => u16::from_str_radix(hex, 16).ok(),
        None => s.parse().ok(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn herdsman_clusters_resolve() {
        // clusters the hand written subset lacked
        for (id, name) in [
            (0x040d, "msCO2"),
            (0x0403, "msPressureMeasurement"),
            (0x0202, "hvacFanCtrl"),
            (0x0204, "hvacUserInterfaceCfg"),
            (0x0408, "msSoilMoisture"),
            (0xfcc0, "manuSpecificLumi"),
        ] {
            assert_eq!(cluster_name(id), name);
            assert_eq!(resolve_cluster(name), Some(id));
        }
        assert_eq!(attribute_name(0x0403, 0x0010), "scaledValue");
        assert_eq!(
            resolve_attribute_mfr(0x0202, "fanMode"),
            Some((0x0000, Some(dt::ENUM8), None))
        );
        // the first of attributes sharing an ID, as herdsman
        assert_eq!(attribute_name(0x0702, 786), "alternativeUnitOfMeasure");
        assert_eq!(cluster_name(0x7777), "30583");
    }

    /// The typed table holds every cluster / attribute of the JSON in file order (the table was
    /// read from a parsed `Json` tree before).
    #[test]
    fn typed_table_matches_json() {
        let table: Json = serde_json::from_str(HERDSMAN_JSON).expect("table");
        let u16_at = |v: &Json| v.as_u64().and_then(|n| u16::try_from(n).ok());
        type Attr = (u16, String, u8, Option<u16>);
        let expected: Vec<(u16, String, Vec<Attr>)> = table["clusters"]
            .as_object()
            .expect("clusters")
            .iter()
            .filter_map(|(n, c)| {
                let attrs = c["attributes"].as_object()?.iter().filter_map(|(an, a)| {
                    Some((
                        u16_at(&a["ID"])?,
                        an.clone(),
                        u8::try_from(a["type"].as_u64()?).ok()?,
                        u16_at(&a["manufacturerCode"]),
                    ))
                });
                Some((u16_at(&c["ID"])?, n.clone(), attrs.collect()))
            })
            .collect();
        let actual: Vec<_> = CLUSTERS[..CLUSTERS.len() - 1]
            .iter()
            .map(|c| {
                let attrs = c
                    .attributes
                    .iter()
                    .map(|a| (a.id, a.name.clone(), a.data_type, a.manufacturer_code));
                (c.id, c.name.clone(), attrs.collect::<Vec<_>>())
            })
            .collect();
        assert!(expected.len() > 100);
        assert!(actual == expected, "cluster table differs");
    }
}
