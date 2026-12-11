//! The TS0216 siren converters (`tuya.fz.ts0216_siren`, `tuya.tz.ts0216_alarm`,
//! `ts0216_duration`, `ts0216_volume`): ssIasWd `maxDuration`, the volume in attribute 0x0002
//! and the alarm in 0xF000.

use std::sync::Arc;

use serde_json::{Value as Json, json};

use crate::converters::{cluster_command, fz, read, write};
use crate::light::map_number_range;
use crate::number::number_json;
use crate::utils::assert_number;
use crate::{Action, FromZigbee, Payload, PayloadExt, REPORT, SetResult, ToZigbee, ZclAction};
use protocol::zcl::dt;
use protocol::zcl::specific::ss_ias_wd::StartWarning;

const CLUSTER: &str = "ssIasWd";
/// A siren whose volume runs from 33 (1 %) to 100 instead of 100 (0 %) to 10
const LOUD: &str = "_TYZB01_sbpc1zrb";

/// `tuya.fz.ts0216_siren`
pub fn fz_ts0216_siren() -> FromZigbee {
    fz(
        CLUSTER,
        REPORT,
        vec![],
        Arc::new(|msg, meta| {
            let mut result = Payload::new();
            if let Some(d) = msg.data.get("maxDuration") {
                result.set("duration", d.clone());
            }
            let volume = msg.data.get("2");
            if let Some(v) = volume.and_then(Json::as_f64) {
                result.set(
                    "volume",
                    number_json(map_number_range(v, 100.0, 10.0, 0.0, 100.0, 0)),
                );
            }
            if meta.device.manuf_name.as_deref() == Some(LOUD)
                && let Some(v) = volume.and_then(Json::as_f64)
            {
                let volume = if v == 0.0 {
                    0.0
                } else {
                    map_number_range(v, 100.0, 33.0, 1.0, 100.0, 0)
                };
                result.set("volume", number_json(volume));
            }
            if let Some(a) = msg.data.get("61440") {
                result.set("alarm", json!(a.as_f64() != Some(0.0)));
            }
            Some(result)
        }),
    )
}

/// `tuya.tz.ts0216_alarm`: `startWarning` with an emergency at high level, or a stop.
pub fn tz_ts0216_alarm() -> ToZigbee {
    ToZigbee::new(["alarm"]).on_set(|_, value, _| {
        let info = if protocol::js::truthy(value) {
            (2 << 4) + (1 << 2)
        } else {
            0
        };
        Ok(cluster_command(StartWarning {
            startwarninginfo: info,
            warningduration: 0,
            strobedutycycle: 0,
            strobelevel: 3,
        })
        .into())
    })
}

/// `tuya.tz.ts0216_duration`: `maxDuration`, without a state.
pub fn tz_ts0216_duration() -> ToZigbee {
    ToZigbee::new(["duration"])
        .on_set(|_, value, _| Ok(write(CLUSTER, "maxDuration", value.clone()).into()))
        .on_get(|_, _| Ok(vec![read(CLUSTER, &["maxDuration"])]))
}

/// `tuya.tz.ts0216_volume`: attribute 0x0002 (uint8), without a state.
pub fn tz_ts0216_volume() -> ToZigbee {
    ToZigbee::new(["volume"])
        .on_set(|_, value, set| {
            let v = assert_number(value, None)?;
            let volume = if set.meta.device.manuf_name.as_deref() == Some(LOUD) {
                if v == 0.0 {
                    0.0
                } else {
                    map_number_range(v, 1.0, 100.0, 100.0, 33.0, 0)
                }
            } else {
                map_number_range(v, 0.0, 100.0, 100.0, 10.0, 0)
            };
            let write = ZclAction::write(
                CLUSTER,
                vec![("2".into(), Some(dt::UINT8), number_json(volume))],
            );
            Ok(SetResult::from(Action::Zcl(write)))
        })
        .on_get(|_, _| Ok(vec![read(CLUSTER, &["2"])]))
}
