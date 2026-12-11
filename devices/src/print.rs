//! The `bridge/devices` definition payload of a device (`print-definition`), to compare a script
//! with herdsman-converters (the migrate-converter skill's `rhaiport compare`).

use std::path::PathBuf;

use anyhow::Result;
use serde_json::json;

use crate::{Location, Registry, Source};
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

/// Prints `{"model_id": .., "definition": <payload with zigbee_model>}` per model ID, one per line;
/// an unmatched model ID prints `{"model_id": .., "error": ..}`. Returns whether all matched.
pub fn print_definitions(
    model_ids: &[String],
    options: &PrintOptions,
    out: &mut impl std::io::Write,
) -> Result<bool> {
    let registry = match &options.devices {
        Some(dir) => Registry::load_dirs(&[(Location::Dir(dir), Source::Native)], None)?,
        None => Registry::load_dirs(&[(Location::Bundled, Source::Native)], None)?,
    };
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
                payload["zigbee_model"] = json!(def.zigbee_model);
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

/// `print-definition --docs`: regenerates the device table of `docs/devices.md` below `docs_dir`
/// from the bundled definitions and `docs/verified.yaml`.
pub fn write_devices_docs(docs_dir: &std::path::Path) -> Result<()> {
    let registry = Registry::load_dirs_with_details(&[(Location::Bundled, Source::Native)], None)?;
    let md = super::docs::generate(docs_dir, &registry)?;
    std::fs::write(docs_dir.join("devices.md"), md)?;
    Ok(())
}
