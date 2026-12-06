//! `ledvanceLight()` (lib/ledvance.ts, also OSRAM and Sylvania): `m.light` with the OSRAM
//! cluster and `ledvance_commands` (`set_transition`, `remember_state`).

use std::sync::Arc;

use anyhow::Result;
use serde_json::Value as Json;

use crate::devices::light::{LightArgs, light};
use crate::devices::utils::assert_number;
use crate::devices::{
    Action, CustomCluster, Extend, Payload, SetImpl, SetResult, ToZigbee, ZclAction, number_json,
};
use crate::protocol::zcl::dt;

/// `Zcl.ManufacturerCode.OSRAM_SYLVANIA`
const OSRAM: u16 = 0x110c;

/// `Number(x.toFixed(1))`
fn fixed1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

fn ledvance_set(key: &str, value: &Json) -> Result<Vec<Action>> {
    Ok(match key {
        "osram_set_transition" | "set_transition" => {
            if !crate::js::truthy(value) {
                return Ok(vec![]);
            }
            let v = assert_number(value, Some(key))?;
            // half seconds, in tenths; 1 (0.1 s) below a second
            let t = if v > 1.0 {
                fixed1((fixed1(v * 2.0)).round() / 2.0) * 10.0
            } else {
                1.0
            };
            vec![Action::Zcl(ZclAction::write(
                "genLevelCtrl",
                vec![
                    ("18".into(), Some(dt::UINT16), number_json(t)),
                    ("19".into(), Some(dt::UINT16), number_json(t)),
                ],
            ))]
        }
        // osram_remember_state / remember_state: save / reset the startup parameters
        _ => match value {
            Json::Bool(true) => vec![osram_command(0x01)],
            Json::Bool(false) => vec![osram_command(0x02)],
            _ => vec![],
        },
    })
}

/// A command of the OSRAM cluster (`saveStartupParams` 0x01, `resetStartupParams` 0x02).
fn osram_command(id: u8) -> Action {
    Action::Zcl(ZclAction::command("manuSpecificOsram", id, vec![]).manufacturer(Some(OSRAM)))
}

/// `ledvanceTz.ledvance_commands` (publishes no state)
pub fn tz_ledvance_commands() -> ToZigbee {
    ToZigbee {
        keys: [
            "set_transition",
            "remember_state",
            "osram_set_transition",
            "osram_remember_state",
        ]
        .map(String::from)
        .to_vec(),
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            Ok(SetResult {
                actions: ledvance_set(key, value)?,
                state: Payload::new(),
            })
        }))),
        ..Default::default()
    }
}

/// `ledvanceLight(args)`: `args` as passed to `m.light` (with the LEDVANCE defaults applied).
pub fn ledvance_light(args: &LightArgs) -> Extend {
    let mut ext = light(args);
    ext.custom_clusters.push(CustomCluster {
        id: 0xfc0f,
        name: "manuSpecificOsram".into(),
        attributes: vec![],
        manufacturer_code: None,
    });
    ext.to_zigbee.push(tz_ledvance_commands());
    ext
}
