//! How many of zigbee-herdsman-converters' definitions are ported, for the documentation site
//! and the README's badge: the bundled definitions counted against `docs/devices/herdsman.json`,
//! herdsman-converters' models by vendor file (`coverage.js --snapshot` of the migrate-converter
//! skill, which `ci/docs-data.sh` runs). `zigbee2mqtt-rs print-definition --coverage` writes the
//! result.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::Registry;

/// `docs/devices/herdsman.json`.
#[derive(Debug, Deserialize)]
pub struct Snapshot {
    /// The herdsman-converters version it was taken from
    pub version: String,
    pub files: BTreeMap<String, SnapshotFile>,
}

/// A vendor file of herdsman-converters (`dist/devices/<file>.js`).
#[derive(Debug, Deserialize)]
pub struct SnapshotFile {
    /// The vendor of its first definition
    pub vendor: String,
    /// The model of each definition
    pub models: Vec<String>,
}

/// What the site shows of the port (`coverage.json`).
#[derive(Debug, PartialEq, Serialize)]
pub struct Coverage {
    pub herdsman_version: String,
    /// herdsman-converters' definitions
    pub herdsman: usize,
    /// ... with a script (by model)
    pub ported: usize,
    pub missing: usize,
    /// `ported / herdsman` in percent, one decimal (never 100.0 while one is missing)
    pub percent: String,
    /// The bundled definitions, white labels with a script of their own and devices zigbee2mqtt
    /// doesn't have included
    pub definitions: usize,
    /// The brand folders of the bundled definitions
    pub brands: usize,
    /// herdsman's vendor files partly ported, and not ported at all
    pub files_partial: usize,
    pub files_untouched: usize,
    /// The vendor files with definitions left, the most left first
    pub gaps: Vec<Gap>,
}

/// A vendor file with definitions that aren't ported.
#[derive(Debug, PartialEq, Serialize)]
pub struct Gap {
    pub file: String,
    pub vendor: String,
    pub missing: usize,
}

impl Coverage {
    /// `snapshot` counted against the `models` of the bundled definitions, of `brands` brands.
    pub fn count(snapshot: &Snapshot, models: &HashSet<&str>, brands: usize) -> Self {
        let (mut herdsman, mut ported) = (0, 0);
        let (mut files_partial, mut files_untouched) = (0, 0);
        let mut gaps = vec![];
        for (file, f) in &snapshot.files {
            let done = (f.models.iter())
                .filter(|m| models.contains(m.as_str()))
                .count();
            let left = f.models.len() - done;
            herdsman += f.models.len();
            ported += done;
            if left > 0 {
                if done == 0 {
                    files_untouched += 1;
                } else {
                    files_partial += 1;
                }
                gaps.push(Gap {
                    file: file.clone(),
                    vendor: f.vendor.clone(),
                    missing: left,
                });
            }
        }
        gaps.sort_by(|a, b| b.missing.cmp(&a.missing).then_with(|| a.file.cmp(&b.file)));
        Self {
            herdsman_version: snapshot.version.clone(),
            herdsman,
            ported,
            missing: herdsman - ported,
            percent: percent(ported, herdsman),
            definitions: models.len(),
            brands,
            files_partial,
            files_untouched,
            gaps,
        }
    }

    /// The bundled definitions of `registry` counted against `docs/devices/herdsman.json` below
    /// `docs_dir`.
    pub fn of_registry(registry: &Registry, docs_dir: &std::path::Path) -> Result<Self> {
        let path = docs_dir.join("devices/herdsman.json");
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("reading {}", path.display()))?;
        let snapshot: Snapshot =
            serde_json::from_str(&text).with_context(|| format!("parsing {}", path.display()))?;
        let index = registry.index();
        let models: HashSet<&str> = index.iter().map(|e| &*e.model).collect();
        let brands: BTreeSet<String> = (index.iter())
            .filter_map(|e| {
                super::script_path(&e.script)
                    .split('/')
                    .next()
                    .map(Into::into)
            })
            .collect();
        Ok(Self::count(&snapshot, &models, brands.len()))
    }

    /// A shields.io endpoint badge (`https://img.shields.io/endpoint?url=..`).
    pub fn badge(&self) -> serde_json::Value {
        badge("zigbee2mqtt devices", &self.percent, "ported")
    }
}

/// A shields.io endpoint badge (`https://img.shields.io/endpoint?url=..`): `<percent>% <what>`.
pub(super) fn badge(label: &str, percent: &str, what: &str) -> serde_json::Value {
    let share: f64 = percent.parse().unwrap_or(0.0);
    let color = match share {
        s if s >= 95.0 => "brightgreen",
        s if s >= 80.0 => "green",
        s if s >= 60.0 => "yellow",
        _ => "orange",
    };
    serde_json::json!({
        "schemaVersion": 1,
        "label": label,
        "message": format!("{percent}% {what}"),
        "color": color,
    })
}

/// `part / all` in percent with one decimal, rounded, but 99.9 rather than 100.0 for less than all.
pub(super) fn percent(part: usize, all: usize) -> String {
    if all == 0 {
        return "0.0".into();
    }
    let tenths = (part * 1000 + all / 2) / all;
    let tenths = if part < all { tenths.min(999) } else { tenths };
    format!("{}.{}", tenths / 10, tenths % 10)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot() -> Snapshot {
        let file = |vendor: &str, models: &[&str]| SnapshotFile {
            vendor: vendor.into(),
            models: models.iter().map(|m| (*m).into()).collect(),
        };
        Snapshot {
            version: "26.139.0".into(),
            files: BTreeMap::from([
                ("ikea".into(), file("IKEA", &["A", "B"])),
                ("sunricher".into(), file("Sunricher", &["C", "D", "E"])),
                ("tuya".into(), file("Tuya", &["F", "G"])),
                ("ubisys".into(), file("Ubisys", &["H"])),
            ]),
        }
    }

    /// A model counts once per herdsman definition; our own definitions and white labels with a
    /// script add to the definitions, not to the ported ones.
    #[test]
    fn counts_the_definitions_ported_by_model() {
        let models = HashSet::from(["A", "B", "C", "F", "Own", "White label"]);
        let c = Coverage::count(&snapshot(), &models, 3);
        let gap = |file: &str, vendor: &str, missing| Gap {
            file: file.into(),
            vendor: vendor.into(),
            missing,
        };
        assert_eq!(
            c,
            Coverage {
                herdsman_version: "26.139.0".into(),
                herdsman: 8,
                ported: 4,
                missing: 4,
                percent: "50.0".into(),
                definitions: 6,
                brands: 3,
                files_partial: 2,
                files_untouched: 1,
                gaps: vec![
                    gap("sunricher", "Sunricher", 2),
                    gap("tuya", "Tuya", 1),
                    gap("ubisys", "Ubisys", 1)
                ],
            }
        );
        assert_eq!(
            c.badge(),
            serde_json::json!({"schemaVersion": 1, "label": "zigbee2mqtt devices",
                "message": "50.0% ported", "color": "orange"})
        );
    }

    #[test]
    fn percent_is_rounded_but_never_all_while_one_is_missing() {
        assert_eq!(percent(4718, 4739), "99.6");
        assert_eq!(percent(4738, 4739), "99.9");
        assert_eq!(percent(4739, 4739), "100.0");
        assert_eq!(percent(1, 3), "33.3");
        assert_eq!(percent(0, 0), "0.0");
    }
}
