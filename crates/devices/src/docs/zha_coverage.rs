//! How many of the devices ZHA's quirks (zha-quirks) apply to a bundled definition matches, for
//! the documentation site and the README's badge: counted against `docs/devices/zha.json`, the
//! (manufacturer, model) pairs by quirk file (`dump_registry.py --snapshot` of the zha-quirks
//! skill, which `ci/docs-data.sh` runs). `zigbee2mqtt-rs print-definition --zha-coverage` writes
//! the result.
//!
//! ZHA supports devices without a quirk too, from their clusters alone, as zigbee2mqtt-rs's
//! generated definitions do; only the ones with a quirk are counted.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use anyhow::{Context, Result};
use model::database::DeviceRecord;
use protocol::types::DeviceType;
use serde::{Deserialize, Serialize};

use super::coverage::{badge, percent};
use crate::Registry;

/// `docs/devices/zha.json`.
#[derive(Debug, Deserialize)]
pub struct ZhaSnapshot {
    /// The zha-quirks version it was taken from
    pub version: String,
    /// By quirk file (`zhaquirks/<vendor>/<file>.py`), the devices its quirks apply to
    pub files: BTreeMap<String, Vec<ZhaDevice>>,
}

/// A device a quirk applies to.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
pub struct ZhaDevice {
    /// None: any manufacturer
    pub manufacturer: Option<String>,
    pub model: String,
}

/// What the site shows of ZHA's devices (`zha-coverage.json`).
#[derive(Debug, PartialEq, Serialize)]
pub struct ZhaCoverage {
    pub zha_quirks_version: String,
    /// The (manufacturer, model) pairs of ZHA's quirks, each counted once
    pub zha: usize,
    /// ... that a bundled definition matches
    pub supported: usize,
    pub missing: usize,
    /// `supported / zha` in percent, one decimal (never 100.0 while one is missing)
    pub percent: String,
    /// The vendor folders of zha-quirks with devices left, the most left first
    pub gaps: Vec<ZhaGap>,
}

/// A vendor folder of zha-quirks (`zhaquirks/<vendor>/`) with devices no definition matches.
#[derive(Debug, PartialEq, Serialize)]
pub struct ZhaGap {
    pub vendor: String,
    pub missing: usize,
}

impl ZhaCoverage {
    /// The devices of `snapshot`, each counted once, `supported` by a definition or not.
    pub fn count(snapshot: &ZhaSnapshot, supported: impl Fn(&ZhaDevice) -> bool) -> Self {
        let mut devices: BTreeMap<&ZhaDevice, &str> = BTreeMap::new();
        for (file, list) in &snapshot.files {
            let vendor = file.split('/').nth(1).unwrap_or(file);
            for d in list {
                devices.entry(d).or_insert(vendor);
            }
        }
        let mut left: BTreeMap<&str, usize> = BTreeMap::new();
        for (d, vendor) in &devices {
            if !supported(d) {
                *left.entry(vendor).or_default() += 1;
            }
        }
        let missing: usize = left.values().sum();
        let mut gaps: Vec<ZhaGap> = (left.into_iter())
            .map(|(vendor, missing)| ZhaGap {
                vendor: vendor.into(),
                missing,
            })
            .collect();
        gaps.sort_by(|a, b| {
            b.missing
                .cmp(&a.missing)
                .then_with(|| a.vendor.cmp(&b.vendor))
        });
        Self {
            zha_quirks_version: snapshot.version.clone(),
            zha: devices.len(),
            supported: devices.len() - missing,
            missing,
            percent: percent(devices.len() - missing, devices.len()),
            gaps,
        }
    }

    /// The bundled definitions of `registry` counted against `docs/devices/zha.json` below
    /// `docs_dir`.
    pub fn of_registry(registry: &Registry, docs_dir: &std::path::Path) -> Result<Self> {
        let path = docs_dir.join("devices/zha.json");
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("reading {}", path.display()))?;
        let snapshot: ZhaSnapshot =
            serde_json::from_str(&text).with_context(|| format!("parsing {}", path.display()))?;
        let padded = Padded::of(registry);
        Ok(Self::count(&snapshot, |d| matches(registry, &padded, d)))
    }

    /// A shields.io endpoint badge (`https://img.shields.io/endpoint?url=..`).
    pub fn badge(&self) -> serde_json::Value {
        badge("ZHA devices", &self.percent, "supported")
    }
}

/// The modelIDs and manufacturer names the definitions list padded with NULs
/// (`"GbxAXL2\u{0}"`), by what comes before the first NUL: zigpy drops the NULs, the definitions
/// keep them (as herdsman's).
#[derive(Default)]
struct Padded<'a> {
    model_ids: HashMap<&'a str, BTreeSet<&'a str>>,
    manufacturers: HashMap<&'a str, BTreeSet<&'a str>>,
}

impl<'a> Padded<'a> {
    fn of(registry: &'a Registry) -> Self {
        fn add<'a>(map: &mut HashMap<&'a str, BTreeSet<&'a str>>, id: &'a str) {
            if let Some((unpadded, _)) = id.split_once('\0') {
                map.entry(unpadded).or_default().insert(id);
            }
        }
        let mut padded = Self::default();
        for e in registry.index() {
            let fingerprints =
                (e.fingerprint.iter()).chain(e.white_label.iter().flat_map(|w| w.iter()));
            for z in e.zigbee_model.iter() {
                add(&mut padded.model_ids, z);
            }
            for f in fingerprints {
                if let Some(m) = f.model_id.as_deref() {
                    add(&mut padded.model_ids, m);
                }
                if let Some(m) = f.manufacturer_name.as_deref() {
                    add(&mut padded.manufacturers, m);
                }
            }
        }
        padded
    }

    /// `id` as the device may report it: as zigpy shows it, or with the padding a definition lists.
    fn forms(
        map: &'a HashMap<&'a str, BTreeSet<&'a str>>,
        id: &'a str,
    ) -> impl Iterator<Item = &'a str> {
        std::iter::once(id).chain(map.get(id).into_iter().flatten().copied())
    }
}

/// Whether a definition matches the device, as it reports its modelID and manufacturer name
/// (with the padding a definition lists) and as a router or an end device (fingerprints of a
/// `type`).
fn matches(registry: &Registry, padded: &Padded<'_>, d: &ZhaDevice) -> bool {
    let manufacturers: Vec<Option<&str>> = match d.manufacturer.as_deref() {
        Some(m) => Padded::forms(&padded.manufacturers, m).map(Some).collect(),
        None => vec![None],
    };
    let types = [
        DeviceType::Unknown,
        DeviceType::Router,
        DeviceType::EndDevice,
    ];
    Padded::forms(&padded.model_ids, &d.model).any(|model_id| {
        manufacturers.iter().any(|manufacturer| {
            types.into_iter().any(|device_type| {
                let dev = DeviceRecord {
                    model_id: Some(model_id.into()),
                    manuf_name: manufacturer.map(Into::into),
                    device_type,
                    ..Default::default()
                };
                registry.find_index(&dev).is_some()
            })
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device(manufacturer: Option<&str>, model: &str) -> ZhaDevice {
        ZhaDevice {
            manufacturer: manufacturer.map(Into::into),
            model: model.into(),
        }
    }

    /// A device two quirk files list counts once, under the vendor folder that lists it first.
    #[test]
    fn counts_each_device_once_by_vendor_folder() {
        let snapshot = ZhaSnapshot {
            version: "2.6.0".into(),
            files: BTreeMap::from([
                (
                    "zhaquirks/ikea/blinds.py".into(),
                    vec![device(Some("IKEA"), "A")],
                ),
                (
                    "zhaquirks/tuya/ts0601_trv.py".into(),
                    vec![device(Some("_TZE200_x"), "TS0601"), device(None, "B")],
                ),
                (
                    "zhaquirks/tuya/ts0601_zz.py".into(),
                    vec![device(Some("_TZE200_x"), "TS0601"), device(None, "C")],
                ),
            ]),
        };
        let c = ZhaCoverage::count(&snapshot, |d| d.model == "A");
        assert_eq!(
            c,
            ZhaCoverage {
                zha_quirks_version: "2.6.0".into(),
                zha: 4,
                supported: 1,
                missing: 3,
                percent: "25.0".into(),
                gaps: vec![ZhaGap {
                    vendor: "tuya".into(),
                    missing: 3
                }],
            }
        );
        assert_eq!(
            c.badge(),
            serde_json::json!({"schemaVersion": 1, "label": "ZHA devices",
                "message": "25.0% supported", "color": "orange"})
        );
    }

    /// Devices zigpy reports without the NUL padding a definition lists (modelID, manufacturer), and one whose
    /// fingerprint needs a router, are matched; an unknown one isn't.
    #[test]
    fn matches_like_the_device_would() {
        let registry = Registry::bundled_for_tests();
        let padded = Padded::of(&registry);
        let found = |mf: &str, model: &str| matches(&registry, &padded, &device(Some(mf), model));
        // Saswell SEA801-Zigbee: `#{ model_id: "GbxAXL2\u0000", manufacturer_name: "_TYST11_KGbxAXL2" }`
        assert!(found("_TYST11_KGbxAXL2", "GbxAXL2"));
        // Tuya TS0601 of a manufacturer no definition lists
        assert!(!found("_TZE200_zzzzzzzz", "TS0601"));
        // Legrand 064882: `zigbee_model: [" Cable outlet\u0000\u0000..."]`
        assert!(found(" Legrand", " Cable outlet"));
        // Legrand 067797: modelID and manufacturer name padded
        assert!(found(" Legrand", " Dimmer switch with neutral"));
        // HZC Electric D077-ZG: `#{ type: "Router", manufacturer_name: "Shyugj", .. }`
        assert!(found("Shyugj", "Dimmer-Switch-ZB3.0"));
        assert!(found("IKEA of Sweden", "TRADFRI bulb E27 WS opal 980lm"));
    }
}
