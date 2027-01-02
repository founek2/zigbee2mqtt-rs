//! The `bridge/devices` definition payload of a device (`zigbee2mqtt-rs print-definition`), to compare a script
//! with herdsman-converters (the migrate-converter skill's `rhaiport compare`).

use std::collections::BTreeMap;
use std::path::PathBuf;

use anyhow::Result;
use serde_json::{Value as Json, json};

use crate::{Definition, Location, MessageType, Registry, Source};
use model::database::DeviceRecord;
use protocol::types::DeviceType;

/// What the device looks like besides its model ID.
#[derive(Debug, Default)]
pub struct PrintOptions {
    /// `manufacturerName`, for fingerprints
    pub manufacturer: Option<String>,
    /// `applicationVersion`, for fingerprints
    pub app_version: Option<u64>,
    /// `softwareBuildID`, for fingerprints
    pub sw_build_id: Option<String>,
    /// The definition to use when no device matches (fingerprints with endpoints)
    pub model: Option<String>,
    /// Scripts below this directory instead of the definitions built into the binary
    pub devices: Option<PathBuf>,
    /// Exposes for herdsman's dummy device (`{isDummyDevice: true}`, as in `bridge/definitions`)
    pub dummy: bool,
}

/// The definitions `zigbee2mqtt-rs print-definition` matches against: the scripts below `devices`, or the bundled ones.
pub fn load_registry(devices: Option<&std::path::Path>) -> Result<Registry> {
    let location = devices.map_or(Location::Bundled, Location::Dir);
    Registry::load_dirs(&[(location, Source::Native)])
}

/// Prints `{"model_id": .., "definition": <payload with zigbee_model>}` per model ID, one per line;
/// an unmatched model ID prints `{"model_id": .., "error": ..}`. Returns whether all matched.
pub fn print_definitions(
    model_ids: &[String],
    options: &PrintOptions,
    out: &mut impl std::io::Write,
) -> Result<bool> {
    let registry = load_registry(options.devices.as_deref())?;
    print_with(&registry, model_ids, options, out)
}

/// [`print_definitions`] with a registry already loaded (`zigbee2mqtt-rs print-definition --batch`, one request
/// per line); `options.devices` is ignored.
pub fn print_with(
    registry: &Registry,
    model_ids: &[String],
    options: &PrintOptions,
    out: &mut impl std::io::Write,
) -> Result<bool> {
    let mut all = true;
    for model_id in model_ids {
        let dev = DeviceRecord {
            id: 2,
            device_type: DeviceType::Router,
            ieee_addr: protocol::types::Ieee(0x0015_8d00_0123_4567),
            nwk_addr: 0x1234,
            model_id: Some(model_id.clone()),
            manuf_name: options.manufacturer.clone(),
            app_version: options.app_version,
            sw_build_id: options.sw_build_id.clone(),
            ..Default::default()
        };
        // a definition matching only by fingerprint endpoints is found by its model
        let by_model = || {
            let model = options.model.as_deref()?;
            let i = registry.index().iter().position(|e| &*e.model == model)?;
            registry.definition(i)
        };
        let line = match registry.find_device(&dev).or_else(by_model) {
            Some(def) => {
                let mut payload = def.payload((!options.dummy).then_some(&dev));
                add_matching_and_converters(&mut payload, &def);
                json!({"model_id": model_id, "definition": payload})
            }
            None => {
                all = false;
                json!({"model_id": model_id, "error": "no definition matches the device"})
            }
        };
        writeln!(out, "{line}")?;
    }
    Ok(all)
}

/// The `[cluster, type]` pairs of a converter.
fn pairs<'a>(cluster: &'a str, types: &'a [MessageType]) -> impl Iterator<Item = Json> + 'a {
    types.iter().map(move |t| json!([cluster, t.to_string()]))
}

/// What `rhaiport compare` checks besides the `bridge/devices` payload: the definition's
/// `zigbee_model`, its white labels, its custom clusters (as `bridge/definitions` publishes them),
/// the `(cluster, type)` pairs of its fromZigbee converters and of its responders and the keys of its
/// toZigbee converters.
fn add_matching_and_converters(payload: &mut Json, def: &Definition) {
    payload["zigbee_model"] = json!(def.zigbee_model);
    let white_label = def
        .white_label
        .iter()
        .map(|w| json!({"model": w.model, "vendor": w.vendor, "description": w.description}));
    payload["white_label"] = white_label.collect();
    let clusters = def.custom_clusters.iter().map(|c| (&*c.name, c.payload()));
    payload["custom_clusters"] = json!(clusters.collect::<BTreeMap<_, _>>());
    let from_zigbee = def.from_zigbee.iter();
    payload["from_zigbee"] = from_zigbee
        .flat_map(|c| pairs(&c.cluster, &c.types))
        .collect();
    // herdsman's responders are fromZigbee converters, but a responder also does the work of
    // herdsman's configure / onEvent steps (a read's answer), which have none
    let responders = def.responders.iter();
    payload["responders"] = responders
        .flat_map(|r| pairs(&r.cluster, &r.types))
        .collect();
    let keys = def
        .to_zigbee
        .iter()
        .flat_map(|c| c.keys.iter().map(|k| Json::from(k.as_str())));
    payload["to_zigbee_keys"] = keys.collect();
}

/// `zigbee2mqtt-rs print-definition --site <file>`: the supported devices of the documentation site
/// (`devices.json`), from the bundled definitions and `docs/verified.yaml` below `docs_dir`.
pub fn write_site_devices(docs_dir: &std::path::Path, out: &std::path::Path) -> Result<usize> {
    let registry = Registry::load_dirs(&[(Location::Bundled, Source::Native)])?;
    let curated = super::docs::read_curated(docs_dir)?;
    let devices = super::docs::site_devices(&registry, &curated)?;
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(out, serde_json::to_vec(&devices)?)?;
    Ok(devices.len())
}

pub use super::docs::{Coverage, ZhaCoverage};

/// `zigbee2mqtt-rs print-definition --coverage <file> [--badge <file>]`: how many of
/// herdsman-converters' definitions the bundled ones port (`coverage.json` of the documentation
/// site), from `docs/devices/herdsman.json` below `docs_dir`, and the README's badge.
pub fn write_site_coverage(
    docs_dir: &std::path::Path,
    out: &std::path::Path,
    badge: Option<&std::path::Path>,
) -> Result<Coverage> {
    let registry = Registry::load_dirs(&[(Location::Bundled, Source::Native)])?;
    let coverage = Coverage::of_registry(&registry, docs_dir)?;
    write_coverage(out, &coverage, badge.map(|b| (b, coverage.badge())))?;
    Ok(coverage)
}

/// `zigbee2mqtt-rs print-definition --zha-coverage <file> [--badge <file>]`: how many of the
/// devices of ZHA's quirks the bundled definitions match (`zha-coverage.json` of the
/// documentation site), from `docs/devices/zha.json` below `docs_dir`, and the README's badge.
pub fn write_zha_coverage(
    docs_dir: &std::path::Path,
    out: &std::path::Path,
    badge: Option<&std::path::Path>,
) -> Result<ZhaCoverage> {
    let registry = Registry::load_dirs(&[(Location::Bundled, Source::Native)])?;
    let coverage = ZhaCoverage::of_registry(&registry, docs_dir)?;
    write_coverage(out, &coverage, badge.map(|b| (b, coverage.badge())))?;
    Ok(coverage)
}

/// `coverage` to `out` (pretty), and the badge to its file.
fn write_coverage(
    out: &std::path::Path,
    coverage: &impl serde::Serialize,
    badge: Option<(&std::path::Path, Json)>,
) -> Result<()> {
    let write = |path: &std::path::Path, json: Vec<u8>| -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        Ok(std::fs::write(path, json)?)
    };
    write(out, serde_json::to_vec_pretty(coverage)?)?;
    if let Some((path, badge)) = badge {
        write(path, serde_json::to_vec(&badge)?)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What `rhaiport compare` reads besides the `bridge/devices` payload, for IKEA's NYMANE
    /// pendant (herdsman-converters `ikea.m.addCustomClusterManuSpecificIkeaUnknown`, `m.light`).
    #[test]
    fn prints_matching_custom_clusters_and_converters() {
        let registry = load_registry(None).unwrap();
        let mut out = vec![];
        let ids = ["NYMANE PENDANT".to_string()];
        assert!(print_with(&registry, &ids, &PrintOptions::default(), &mut out).unwrap());
        let line: Json = serde_json::from_slice(&out).unwrap();
        let def = &line["definition"];
        assert_eq!(def["zigbee_model"], json!(["NYMANE PENDANT"]));
        assert_eq!(def["white_label"], json!([]));
        assert_eq!(
            def["custom_clusters"],
            json!({"manuSpecificIkeaUnknown": {
                "name": "manuSpecificIkeaUnknown", "ID": 0xfc7c, "manufacturerCode": 0x117c,
                "attributes": {}, "commands": {}, "commandsResponse": {},
            }})
        );
        let from_zigbee = def["from_zigbee"].as_array().unwrap();
        assert!(from_zigbee.contains(&json!(["genOnOff", "attributeReport"])));
        assert!(from_zigbee.contains(&json!(["lightingColorCtrl", "readResponse"])));
        let keys = def["to_zigbee_keys"].as_array().unwrap();
        assert!(keys.contains(&json!("state")) && keys.contains(&json!("color_temp")));
    }
}
