//! Smaller legacy `fz.*` converters: `identify`, `ias_smoke_alarm_1`,
//! `command_move_to_color_temp`, the measurements and genBasic attributes without a modern
//! extend in their definitions.

use std::sync::Arc;

use serde_json::json;

use super::{fz, msg_processed, num, read, with_action_group, write};
use crate::exposes::presets;
use crate::extends::invert_cover;
use crate::utils::assert_number;
use crate::{
    FromZigbee, MessageType, Payload, PayloadExt, REPORT, SetResult, ToZigbee, command_types,
    number_json, precision_round,
};
use protocol::js;
use protocol::types::OnOff;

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
            Some(with_action_group(msg, meta, p))
        }),
    )
}

/// `fz.co2`: `measuredValue` (a fraction) in ppm, `Math.floor(v * 1000000)`.
pub fn fz_co2() -> FromZigbee {
    fz(
        "msCO2",
        REPORT,
        vec![],
        Arc::new(|msg, _| {
            let v = num(&msg.data, "measuredValue").unwrap_or(f64::NAN);
            Some(Payload::from_iter([(
                "co2".into(),
                number_json((v * 1_000_000.0).floor()),
            )]))
        }),
    )
}

/// `fz.power_source`: genBasic `powerSource` by name, plus R7051's `ac_connected` (three phase
/// mains) and ZNCLBL01LM's `charging` (DC source).
pub fn fz_power_source() -> FromZigbee {
    const NAMES: [&str; 7] = [
        "unknown",
        "mains_single_phase",
        "mains_three_phase",
        "battery",
        "dc_source",
        "emergency_mains_constantly_powered",
        "emergency_mains_and_transfer_switch",
    ];
    fz(
        "genBasic",
        REPORT,
        vec![],
        Arc::new(|msg, meta| {
            let mut payload = Payload::new();
            let Some(value) = msg.data.get("powerSource") else {
                return Some(payload);
            };
            // `lookup[value]`: `undefined` (left out) for other values
            let name = value
                .as_u64()
                .and_then(|v| usize::try_from(v).ok())
                .and_then(|v| NAMES.get(v));
            if let Some(name) = name {
                payload.set("power_source", json!(name));
            }
            match meta.model {
                "R7051" => payload.set("ac_connected", json!(value.as_f64() == Some(2.0))),
                "ZNCLBL01LM" => payload.set("charging", json!(value.as_f64() == Some(4.0))),
                _ => {}
            }
            Some(payload)
        }),
    )
}

/// `fz.soil_moisture`: `measuredValue / 100`.
pub fn fz_soil_moisture() -> FromZigbee {
    fz(
        "msSoilMoisture",
        REPORT,
        vec![],
        Arc::new(|msg, _| {
            let v = num(&msg.data, "measuredValue").unwrap_or(f64::NAN);
            Some(Payload::from_iter([(
                "soil_moisture".into(),
                number_json(v / 100.0),
            )]))
        }),
    )
}

/// `fz.meter_identification`: the read `softwareRevision`, `availablePower` and
/// `powerThreshold` in snake case, each only when truthy.
pub fn fz_meter_identification() -> FromZigbee {
    fz(
        "seMeterIdentification",
        [MessageType::ReadResponse],
        vec![],
        Arc::new(|msg, _| {
            let attributes = [
                ("softwareRevision", "software_revision"),
                ("availablePower", "available_power"),
                ("powerThreshold", "power_threshold"),
            ];
            let found = attributes.into_iter().filter_map(|(attribute, key)| {
                let v = msg.data.get(attribute).filter(|v| js::truthy(v))?;
                Some((key.to_string(), v.clone()))
            });
            Some(found.collect())
        }),
    )
}

/// `fz.occupancy_timeout`: `pirOToUDelay` as `occupancy_timeout`.
pub fn fz_occupancy_timeout() -> FromZigbee {
    fz(
        "msOccupancySensing",
        REPORT,
        vec![],
        Arc::new(|msg, _| {
            let v = msg.data.get("pirOToUDelay")?;
            Some(Payload::from_iter([(
                "occupancy_timeout".into(),
                v.clone(),
            )]))
        }),
    )
}

/// `tz.occupancy_timeout`: `pirOToUDelay`.
pub fn tz_occupancy_timeout() -> ToZigbee {
    ToZigbee::new(["occupancy_timeout"])
        .on_set(|key, value, _| {
            assert_number(value, None)?;
            Ok(SetResult {
                actions: vec![write("msOccupancySensing", "pirOToUDelay", value.clone())],
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        })
        .get_actions(vec![read("msOccupancySensing", &["pirOToUDelay"])])
}

/// `fz.hw_version`: genBasic `hwVersion` as `hw_version` (an empty payload without it).
pub fn fz_hw_version() -> FromZigbee {
    fz(
        "genBasic",
        REPORT,
        vec![],
        Arc::new(|msg, _| {
            let mut p = Payload::new();
            if let Some(v) = msg.data.get("hwVersion") {
                p.set("hw_version", v.clone());
            }
            Some(p)
        }),
    )
}

/// `fz.command_on_state` (`on`: true) / `fz.command_off_state`: the command as the (postfixed)
/// `state`.
pub fn fz_command_state(on: bool) -> FromZigbee {
    let command = if on { "on" } else { "off" };
    fz(
        "genOnOff",
        command_types([command]),
        vec![],
        Arc::new(move |msg, meta| {
            if msg_processed(msg, meta) {
                return None;
            }
            Some(Payload::from_iter([(
                meta.postfix("state", msg),
                json!(OnOff::from(on)),
            )]))
        }),
    )
}

/// `fz.curtain_position_analog_output`: genAnalogOutput `presentValue` as `position` (rounded
/// to 2 decimals), `100 - position` with the `invert_cover` option.
pub fn fz_curtain_position_analog_output() -> FromZigbee {
    fz(
        "genAnalogOutput",
        REPORT,
        vec![presets::invert_cover()],
        Arc::new(|msg, meta| {
            let v = num(&msg.data, "presentValue").unwrap_or(f64::NAN);
            let position = precision_round(v, 2);
            let position = if invert_cover(meta) {
                100.0 - position
            } else {
                position
            };
            Some(Payload::from_iter([(
                "position".into(),
                number_json(position),
            )]))
        }),
    )
}

/// `fz.on_off_force_multiendpoint`: `state_<endpoint>` whether or not the definition is
/// `multiEndpoint` (the endpoint's name, `undefined` when the definition's names miss it, else
/// its ID), with `action: on_<endpoint>` / `off_<endpoint>` for the `state_action` option.
pub fn fz_on_off_force_multiendpoint() -> FromZigbee {
    fz(
        "genOnOff",
        REPORT,
        vec![presets::state_action()],
        Arc::new(|msg, meta| {
            let on_off = num(&msg.data, "onOff")?;
            let endpoint = if meta.endpoints.is_defined() {
                meta.endpoint_name_of(msg)
                    .unwrap_or_else(|| "undefined".into())
            } else {
                msg.endpoint.to_string()
            };
            let state = OnOff::from(on_off == 1.0);
            let mut p = Payload::from_iter([(format!("state_{endpoint}"), json!(state))]);
            if meta.options.get("state_action").is_some_and(js::truthy) {
                let action = format!("{}_{endpoint}", state.as_str().to_lowercase());
                p.set("action", json!(action));
            }
            Some(p)
        }),
    )
}
