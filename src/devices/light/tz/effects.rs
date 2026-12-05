//! `effect` (identify effects).

use anyhow::bail;
use serde_json::{Value as Json, json};

use super::color::hue_saturation_move;
use super::set_only;
use crate::devices::converters::cluster_command;
use crate::devices::utils;
use crate::devices::utils::assert_string;
use crate::devices::utils::get_from_lookup;
use crate::devices::{Payload, SetResult, ToZigbee};
use crate::protocol::zcl::specific::gen_identify;

/// `tz.effect`
pub(crate) fn tz_effect() -> ToZigbee {
    set_only(&["effect", "alert", "flash"], vec![], |key, value, meta| {
        if key != "effect" {
            bail!("'{key}' is deprecated and not supported");
        }
        let v = assert_string(value, Some(key))?.to_lowercase();
        let actions = match v.as_str() {
            "colorloop" => {
                let t = meta
                    .message
                    .get("transition")
                    .filter(|v| !v.is_null())
                    .map_or(Ok(15.0), |t| utils::number(t, Some("transition")))?;
                let speed = (255.0 / t).round().clamp(1.0, 255.0);
                hue_saturation_move("hue_move", &json!(speed))?
            }
            "stop_colorloop" => hue_saturation_move("hue_move", &json!("stop"))?,
            _ => {
                let table: Vec<(String, Json)> = [
                    ("blink", 0),
                    ("breathe", 1),
                    ("okay", 2),
                    ("channel_change", 11),
                    ("finish_effect", 254),
                    ("stop_effect", 255),
                ]
                .iter()
                .map(|(k, v)| ((*k).to_string(), json!(v)))
                .collect();
                let id = get_from_lookup(&json!(v), &table)?
                    .as_u64()
                    .and_then(|i| u8::try_from(i).ok())
                    .unwrap_or(0);
                vec![cluster_command(gen_identify::TriggerEffect {
                    effectid: id,
                    effectvariant: 0,
                })]
            }
        };
        Ok(SetResult {
            actions,
            state: Payload::new(),
        })
    })
}
