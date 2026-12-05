//! Light `fromZigbee` converters (`brightness`, `color_colortemp`).

use std::sync::Arc;

use serde_json::{Map, Value as Json, json};

use super::color::{cached_color_temp_range, map_number_range};
use super::color_state::ColorState;
use crate::devices::REPORT;
use crate::devices::exposes::{Expose, presets};
use crate::devices::{FromZigbee, FzImpl, Meta, Payload, PayloadExt, number_json};

pub(crate) fn fz_native(
    cluster: &str,
    f: impl Fn(&crate::devices::ZclMessage, &Meta) -> Option<Payload> + Send + Sync + 'static,
    options: Vec<Expose>,
) -> FromZigbee {
    FromZigbee {
        cluster: cluster.into(),
        types: REPORT.to_vec(),
        options,
        convert: FzImpl::Native(Arc::new(f)),
    }
}

/// `fz.brightness`
pub(crate) fn fz_brightness() -> FromZigbee {
    fz_native(
        "genLevelCtrl",
        |msg, meta| {
            let v = msg.data.get("currentLevel")?;
            Some(Payload::from_iter([(
                meta.postfix("brightness", msg),
                v.clone(),
            )]))
        },
        vec![],
    )
}

/// `fz.color_colortemp`
#[expect(
    clippy::cast_possible_truncation,
    reason = "float to integer conversion of converter math, saturating like JavaScript numbers"
)]
pub(crate) fn fz_color_colortemp() -> FromZigbee {
    fz_native(
        "lightingColorCtrl",
        |msg, meta| {
            let d = &msg.data;
            let n = |k: &str| d.get(k).and_then(Json::as_f64);
            let mut result = Payload::new();
            if let Some(v) = d.get("colorTemperature") {
                result.set("color_temp", v.clone());
            }
            if let Some(v) = d.get("startUpColorTemperature") {
                result.set("color_temp_startup", v.clone());
            }
            if let Some(v) = d.get("colorMode") {
                let mode = match v.as_u64() {
                    Some(0) => json!("hs"),
                    Some(1) => json!("xy"),
                    Some(2) => json!("color_temp"),
                    _ => v.clone(),
                };
                result.set("color_mode", mode);
            }
            if [
                "currentX",
                "currentY",
                "currentSaturation",
                "currentHue",
                "enhancedCurrentHue",
            ]
            .iter()
            .any(|k| d.contains_key(*k))
            {
                let mut c = Map::new();
                if let Some(x) = n("currentX") {
                    c.set(
                        "x",
                        number_json(map_number_range(x, 0.0, 65535.0, 0.0, 1.0, 4)),
                    );
                }
                if let Some(y) = n("currentY") {
                    c.set(
                        "y",
                        number_json(map_number_range(y, 0.0, 65535.0, 0.0, 1.0, 4)),
                    );
                }
                if let Some(s) = n("currentSaturation") {
                    c.set(
                        "saturation",
                        number_json(map_number_range(s, 0.0, 254.0, 0.0, 100.0, 0)),
                    );
                }
                if let Some(h) = n("currentHue") {
                    c.set(
                        "hue",
                        number_json(map_number_range(h, 0.0, 254.0, 0.0, 360.0, 0)),
                    );
                }
                if let Some(h) = n("enhancedCurrentHue") {
                    c.set(
                        "hue",
                        number_json(map_number_range(h, 0.0, 65535.0, 0.0, 360.0, 1)),
                    );
                }
                result.set("color", Json::Object(c));
            }
            if let Some(o) = n("options") {
                result.set(
                    "color_options",
                    json!({"execute_if_off": (o as u64) & 1 > 0}),
                );
            }
            let synced = ColorState::of(&result).synced(
                meta.state,
                cached_color_temp_range(meta),
                meta.options,
            );
            result.extend(synced);
            Some(result)
        },
        vec![presets::color_sync()],
    )
}
