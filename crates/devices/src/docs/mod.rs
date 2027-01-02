//! The supported devices of the documentation site: one entry per bundled definition, with what
//! its page shows (names, white labels, how a device is matched, exposes, options, OTA, the
//! script) and the hand-curated columns of `docs/verified.yaml` (state, how the port was
//! verified, date). `zigbee2mqtt-rs print-definition --site <file>` writes them as `devices.json`, which the
//! site's device list and device pages are rendered from; a test checks that `verified.yaml`
//! covers every definition. [`Coverage`] counts how many of herdsman-converters' definitions are
//! ported, [`ZhaCoverage`] how many of the devices of ZHA's quirks a definition matches.

mod coverage;
mod origin;
mod zha_coverage;

use std::collections::{BTreeMap, HashMap};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::Registry;
use crate::definition::{Fingerprint, WhiteLabel};
use crate::exposes::Expose;
use crate::registry::{ScriptRef, bundled};

pub use coverage::Coverage;
pub use origin::Origin;
pub use zha_coverage::ZhaCoverage;

/// The hand-curated columns of one device.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Curated {
    /// When the port was added (`YYYY-MM-DD`).
    pub date: String,
    /// How the port was checked on hardware; `no` when omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verified: Option<String>,
    /// ✅ (complete) when omitted; 🟡 when something is left out (see the notes).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// Where the definition comes from: `zigbee2mqtt`, `zha`, another source in words, or a list
    /// (`[zigbee2mqtt, zha]`: zigbee2mqtt's definition with the device IDs ZHA adds).
    /// `coverage.js --check` (the migrate-converter skill) compares it with herdsman-converters.
    #[serde(deserialize_with = "origin::one_or_many")]
    pub origin: Vec<Origin>,
}

/// `docs/verified.yaml`: curated columns by model.
pub type CuratedColumns = BTreeMap<String, Curated>;

/// One device of the site (`devices.json`).
#[derive(Debug, Serialize)]
pub struct SiteDevice {
    /// The page name, zigbee2mqtt.io's (`/devices/<slug>`)
    pub slug: String,
    pub model: String,
    pub vendor: String,
    pub description: String,
    pub white_label: Vec<SiteWhiteLabel>,
    /// The modelIDs the definition matches
    pub zigbee_model: Vec<String>,
    /// The fingerprints the definition matches
    pub fingerprint: Vec<SiteFingerprint>,
    /// As in `bridge/definitions` (herdsman's dummy device)
    pub exposes: Vec<Expose>,
    pub options: Vec<Expose>,
    pub supports_ota: bool,
    /// The script, below `crates/devices/definitions/`
    pub script: String,
    /// ✅ or 🟡
    pub state: String,
    /// How the port was checked on hardware (`no`)
    pub verified: String,
    /// When the port was added
    pub date: String,
    /// Where the definition comes from (`zigbee2mqtt`, `zha`, or another source in words)
    pub origin: Vec<Origin>,
}

/// A white label of a [`SiteDevice`], with the names its page shows.
#[derive(Debug, Serialize)]
pub struct SiteWhiteLabel {
    pub vendor: String,
    pub model: String,
    pub description: String,
    /// The devices it is told apart by (none: it is the same device sold under another name)
    pub fingerprint: Vec<SiteFingerprint>,
}

/// What a page shows of a fingerprint: what a user finds on the device's About page.
#[derive(Debug, Serialize)]
pub struct SiteFingerprint {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manufacturer_name: Option<String>,
    /// `EndDevice`, `Router`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_type: Option<String>,
}

impl SiteFingerprint {
    fn all(fingerprints: &[Fingerprint]) -> Vec<Self> {
        fingerprints
            .iter()
            .map(|f| Self {
                model_id: f.model_id.as_deref().map(Into::into),
                manufacturer_name: f.manufacturer_name.as_deref().map(Into::into),
                device_type: f.device_type.map(|t| t.to_string()),
            })
            .collect()
    }
}

impl SiteWhiteLabel {
    fn of(w: &WhiteLabel, vendor: &str, description: &str) -> Self {
        Self {
            vendor: w.vendor.clone().unwrap_or_else(|| vendor.to_string()),
            model: w.model.clone(),
            description: w
                .description
                .clone()
                .unwrap_or_else(|| description.to_string()),
            fingerprint: SiteFingerprint::all(&w.fingerprint),
        }
    }
}

/// zigbee2mqtt.io's page name of a model: characters other than letters, digits, `-`, `_` and `.`
/// become `_` (`AU-A1GSZ9B/27` → `AU-A1GSZ9B_27`).
pub fn page_name(model: &str) -> String {
    model
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// The path of a bundled script below `crates/devices/definitions/`.
fn script_path(script: &ScriptRef) -> String {
    match script {
        ScriptRef::Bundled(i) => bundled::BUNDLED
            .get(*i as usize)
            .map_or_else(String::new, |(path, _)| (*path).to_string()),
        ScriptRef::File(path) => path.to_string(),
    }
}

/// Every model of `registry` needs its curated columns, and every curated entry a model.
pub fn check_curated(registry: &Registry, curated: &CuratedColumns) -> Result<()> {
    let models: Vec<&str> = registry.index().iter().map(|e| &*e.model).collect();
    let missing: Vec<&str> = models
        .iter()
        .copied()
        .filter(|m| !curated.contains_key(*m))
        .collect();
    if !missing.is_empty() {
        bail!(
            "docs/verified.yaml has no entry (date of the port) for: {}",
            missing.join(", ")
        );
    }
    let stale: Vec<&str> = curated
        .keys()
        .filter(|m| !models.contains(&m.as_str()))
        .map(String::as_str)
        .collect();
    if !stale.is_empty() {
        bail!(
            "docs/verified.yaml lists models without a definition: {}",
            stale.join(", ")
        );
    }
    Ok(())
}

/// The devices of the site, sorted by vendor, then model (ignoring case). Compiles every
/// definition of `registry`.
pub fn site_devices(registry: &Registry, curated: &CuratedColumns) -> Result<Vec<SiteDevice>> {
    check_curated(registry, curated)?;
    let mut devices = Vec::with_capacity(registry.index().len());
    let mut slugs: HashMap<String, String> = HashMap::new();
    for (i, entry) in registry.index().iter().enumerate() {
        let def = registry
            .definition(i)
            .with_context(|| format!("{}: the definition doesn't load", entry.model))?;
        let slug = page_name(&def.model);
        if let Some(other) = slugs.insert(slug.clone(), def.model.clone()) {
            bail!("'{}' and '{other}' get the same page {slug}", def.model);
        }
        let c = curated.get(&def.model).cloned().unwrap_or_default();
        let payload = def.payload_with(None, &crate::Payload::new());
        devices.push(SiteDevice {
            slug,
            model: def.model.clone(),
            vendor: def.vendor.clone(),
            description: def.description.clone(),
            white_label: (def.white_label.iter())
                .map(|w| SiteWhiteLabel::of(w, &def.vendor, &def.description))
                .collect(),
            zigbee_model: def.zigbee_model.clone(),
            fingerprint: SiteFingerprint::all(&def.fingerprint),
            exposes: payload.exposes,
            options: def.options.clone(),
            supports_ota: payload.supports_ota,
            script: script_path(&entry.script),
            state: c.state.unwrap_or_else(|| "✅".into()),
            verified: c.verified.unwrap_or_else(|| "no".into()),
            date: c.date,
            origin: c.origin,
        });
    }
    devices.sort_by_cached_key(|d| (d.vendor.to_lowercase(), d.model.to_lowercase()));
    Ok(devices)
}

/// `docs/verified.yaml` below `docs_dir`.
pub fn read_curated(docs_dir: &std::path::Path) -> Result<CuratedColumns> {
    serde_yaml::from_str(
        &std::fs::read_to_string(docs_dir.join("verified.yaml"))
            .context("reading docs/verified.yaml")?,
    )
    .context("parsing docs/verified.yaml")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_names_follow_zigbee2mqtt_io() {
        assert_eq!(page_name("AU-A1GSZ9B/27"), "AU-A1GSZ9B_27");
        assert_eq!(page_name("Duck Pool Thermometer"), "Duck_Pool_Thermometer");
        assert_eq!(page_name("U86Z13A16-ZJH(HA)"), "U86Z13A16-ZJH_HA_");
        assert_eq!(
            page_name("Extended Color WS Strip V1.0"),
            "Extended_Color_WS_Strip_V1.0"
        );
    }

    #[test]
    fn origin_is_one_source_or_a_list() {
        let parse = serde_yaml::from_str::<CuratedColumns>;
        let curated = parse(concat!(
            "\"A\": {date: 2026-12-20, origin: \"its maker's external converter\"}\n",
            "\"B\": {date: 2026-12-20, origin: zigbee2mqtt}\n",
            "\"C\": {date: 2026-12-20, origin: [zigbee2mqtt, zha]}\n",
        ))
        .unwrap();
        let other = Origin::Other("its maker's external converter".into());
        assert_eq!(curated["A"].origin, [other]);
        assert_eq!(curated["B"].origin, [Origin::Zigbee2mqtt]);
        assert_eq!(curated["C"].origin, [Origin::Zigbee2mqtt, Origin::Zha]);
        let json = serde_json::to_value(&curated["C"].origin).unwrap();
        assert_eq!(json, serde_json::json!(["zigbee2mqtt", "zha"]));
        // every entry says where it comes from, a typo doesn't pass
        for (yaml, error) in [
            ("\"A\": {date: 2026-12-20}\n", "missing field `origin`"),
            ("\"A\": {date: 2026-12-20, origin: []}\n", "an empty list"),
            (
                "\"A\": {date: 2026-12-20, origin: [zha, zha]}\n",
                "'zha' twice",
            ),
            (
                "\"A\": {date: 2026-12-20, origin: zha, orgin: x}\n",
                "orgin",
            ),
        ] {
            let e = parse(yaml).unwrap_err().to_string();
            assert!(e.contains(error), "{yaml}: {e}");
        }
    }

    #[test]
    fn verified_yaml_covers_every_definition() {
        let docs = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
        let curated = read_curated(&docs).unwrap();
        check_curated(&Registry::bundled_for_tests(), &curated).unwrap();
    }
}
