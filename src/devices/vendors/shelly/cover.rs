//! `shellyModernExtend.shellyWindowCovering()`: `m.windowCovering` with lift and tilt, the tilt
//! exposed only when slat control is on (`cover_tilt_enabled` option or the device's meta).

use std::sync::Arc;

use serde_json::json;

use crate::database::DeviceRecord;
use crate::devices::exposes::{Expose, access};
use crate::devices::extends::{WindowCoveringArgs, window_covering as m_window_covering};
use crate::devices::{Extend, Payload};

/// herdsman's `checkOption(device, options, key, defaultValue)`: the option "true" / "false",
/// else the device's `meta[key]`, else the default.
fn check_option(
    device: Option<&DeviceRecord>,
    options: &Payload,
    key: &str,
    default: bool,
) -> bool {
    match options.get(key).and_then(|v| v.as_str()) {
        Some("true") => return true,
        Some("false") => return false,
        _ => {}
    }
    device
        .and_then(|d| d.meta.get(key))
        .map_or(default, protocol::js::truthy)
}

pub fn window_covering() -> Extend {
    let mut ext = m_window_covering(&WindowCoveringArgs {
        controls: vec!["lift".into(), "tilt".into()],
        configure_reporting: true,
        ..Default::default()
    });
    ext.exposes = vec![];
    ext.dynamic_exposes = vec![Arc::new(|device, options| {
        let mut cover = Expose::cover().with_cover_feature("position");
        if check_option(device, options, "cover_tilt_enabled", true) {
            cover = cover.with_cover_feature("tilt");
        }
        vec![cover]
    })];
    ext.options.push(
        Expose::enumeration(
            "cover_tilt_enabled",
            access::SET,
            vec![json!("auto"), json!("true"), json!("false")],
        )
        .with_description("Expose tilt/slat controls for covers with Shelly slat control enabled"),
    );
    ext
}
