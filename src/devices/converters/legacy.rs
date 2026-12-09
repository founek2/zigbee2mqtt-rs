//! Smaller legacy `fz.*` converters: `identify`, `ias_smoke_alarm_1`,
//! `command_move_to_color_temp`.

use std::sync::Arc;

use serde_json::json;

use super::{fz, msg_processed, num, with_action_group};
use crate::devices::{FromZigbee, MessageType, Payload, REPORT, command_types};
use protocol::js;

/// `fz.identify`: any genIdentify report is `action: identify` (postfixed).
pub fn fz_identify() -> FromZigbee {
    fz(
        "genIdentify",
        REPORT,
        vec![],
        Arc::new(|msg, meta| {
            Some(Payload::from_iter([(
                "action".into(),
                json!(meta.postfix("identify", msg)),
            )]))
        }),
    )
}

/// `fz.ias_smoke_alarm_1`: the zone status bits from the notification or a `zoneStatus` report.
pub fn fz_ias_smoke_alarm_1() -> FromZigbee {
    let mut types: Vec<MessageType> = command_types(["statusChangeNotification"]).to_vec();
    types.extend(REPORT);
    fz(
        "ssIasZone",
        types,
        vec![],
        Arc::new(|msg, _| {
            // `"zonestatus" in msg.data ? msg.data.zonestatus : msg.data.zoneStatus`
            let status = if msg.data.contains_key("zonestatus") {
                num(&msg.data, "zonestatus")
            } else {
                num(&msg.data, "zoneStatus")
            };
            let bits = status.map_or(0, js::to_uint32);
            let bit = |n: u32| json!(bits & (1 << n) != 0);
            Some(Payload::from_iter([
                ("smoke".into(), bit(0)),
                ("tamper".into(), bit(2)),
                ("battery_low".into(), bit(3)),
                ("supervision_reports".into(), bit(4)),
                ("restore_reports".into(), bit(5)),
                ("trouble".into(), bit(6)),
                ("ac_status".into(), bit(7)),
                ("test".into(), bit(8)),
                ("battery_defect".into(), bit(9)),
            ]))
        }),
    )
}

/// `fz.command_move_to_color_temp`: `color_temperature_move` with the color temperature and
/// transition time.
pub fn fz_command_move_to_color_temp() -> FromZigbee {
    fz(
        "lightingColorCtrl",
        command_types(["moveToColorTemp"]),
        vec![],
        Arc::new(|msg, meta| {
            if msg_processed(msg, meta) {
                return None;
            }
            let mut p = Payload::from_iter([(
                "action".into(),
                json!(meta.postfix("color_temperature_move", msg)),
            )]);
            // undefined values are left out of the published JSON
            for (key, field) in [
                ("action_color_temperature", "colortemp"),
                ("action_transition_time", "transtime"),
            ] {
                if let Some(v) = msg.data.get(field) {
                    p.insert(key.into(), v.clone());
                }
            }
            Some(with_action_group(msg, p))
        }),
    )
}
