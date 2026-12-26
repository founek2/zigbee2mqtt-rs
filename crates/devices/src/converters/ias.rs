//! herdsman's legacy IAS zone converters (`fz.ias_*`): zone status bits as properties, the
//! enrollment state and the alarms cleared after a timeout.

use std::sync::Arc;

use serde_json::json;

use crate::converters::{clear_after, fz, num, option_number};
use crate::exposes::{Expose, presets};
use crate::{
    Extend, Fields, FromZigbee, MessageType, Payload, REPORT, RespondImpl, Responder, command_types,
};
use protocol::js;

/// Where a converter reads the zone status from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZoneStatusSource {
    /// `commandStatusChangeNotification`, `msg.data.zonestatus`
    StatusChange,
    /// `attributeReport`, `msg.data.zoneStatus`
    AttributeReport,
    /// both, `"zonestatus" in msg.data ? zonestatus : zoneStatus`; nothing without a status
    Either,
}

impl ZoneStatusSource {
    fn types(self) -> Vec<MessageType> {
        let change = MessageType::command("statusChangeNotification");
        match self {
            Self::StatusChange => vec![change],
            Self::AttributeReport => vec![MessageType::AttributeReport],
            Self::Either => vec![MessageType::AttributeReport, change],
        }
    }

    /// The zone status; JavaScript's `undefined & bit` is 0, so a missing one reads as 0 except
    /// for `Either`, which publishes nothing.
    fn status(self, data: &Payload) -> Option<f64> {
        match self {
            Self::StatusChange => Some(num(data, "zonestatus").unwrap_or(0.0)),
            Self::AttributeReport => Some(num(data, "zoneStatus").unwrap_or(0.0)),
            Self::Either => num(data, "zonestatus").or_else(|| num(data, "zoneStatus")),
        }
    }
}

/// A property set from one zone status bit (`(zoneStatus & (1 << bit)) > 0`), negated when
/// `invert`.
pub type ZoneBit = (&'static str, u8, bool);

const TAMPER: ZoneBit = ("tamper", 2, false);
const BATTERY_LOW: ZoneBit = ("battery_low", 3, false);

/// herdsman's table-like `fz.ias_*` converters, by name.
pub const LEGACY_IAS: [(&str, ZoneStatusSource, &[ZoneBit]); 8] = {
    use ZoneStatusSource::{AttributeReport, Either, StatusChange};
    [
        ("ias_no_alarm", Either, &[TAMPER, BATTERY_LOW]),
        (
            "ias_siren",
            StatusChange,
            &[
                ("alarm", 0, false),
                TAMPER,
                BATTERY_LOW,
                ("supervision_reports", 4, false),
                ("restore_reports", 5, false),
                ("ac_status", 7, false),
                ("test", 8, false),
            ],
        ),
        (
            "ias_gas_alarm_2",
            StatusChange,
            &[("gas", 1, false), TAMPER, BATTERY_LOW],
        ),
        (
            "ias_occupancy_alarm_2",
            StatusChange,
            &[("occupancy", 1, false), TAMPER, BATTERY_LOW],
        ),
        (
            "ias_occupancy_only_alarm_2",
            StatusChange,
            &[("occupancy", 1, false)],
        ),
        (
            "ias_sos_alarm_2",
            StatusChange,
            &[("sos", 1, false), TAMPER, BATTERY_LOW],
        ),
        (
            "ias_alarm_only_alarm_1",
            AttributeReport,
            &[("alarm", 0, false)],
        ),
        (
            "ias_carbon_monoxide_alarm_1_gas_alarm_2",
            StatusChange,
            &[
                ("carbon_monoxide", 0, false),
                ("gas", 1, false),
                TAMPER,
                BATTERY_LOW,
                ("trouble", 6, false),
                ("ac_connected", 7, true),
                ("test", 8, false),
                ("battery_defect", 9, false),
            ],
        ),
    ]
};

/// The properties of `bits` from a zone status, named by `name`.
fn zone_bits(status: f64, bits: &[ZoneBit], name: impl Fn(&str) -> String) -> Payload {
    // JavaScript bitwise operators on a 16 bit zone status
    let status = js::to_uint32(status);
    bits.iter()
        .map(|&(property, bit, invert)| (name(property), json!((status & 1 << bit != 0) != invert)))
        .collect()
}

/// A converter publishing `bits` of the zone status from `source`.
pub fn fz_ias_zone(source: ZoneStatusSource, bits: &'static [ZoneBit]) -> FromZigbee {
    fz(
        "ssIasZone",
        source.types(),
        vec![],
        Arc::new(move |msg, _| Some(zone_bits(source.status(&msg.data)?, bits, str::to_string))),
    )
}

/// alarm 1 as `property` (inverted for contact), tamper and battery low.
fn alarm_1_bits(property: &'static str, invert: bool) -> [ZoneBit; 3] {
    [(property, 0, invert), TAMPER, BATTERY_LOW]
}

/// The legacy `fz.ias_<type>_alarm_1` converters (`commandStatusChangeNotification`): alarm 1
/// as `property` (inverted for contact), tamper and battery low; `postfix` adds the endpoint name
/// like `ias_contact_alarm_1`.
pub fn fz_ias_alarm_1(property: &'static str, invert: bool, postfix: bool) -> FromZigbee {
    let source = ZoneStatusSource::StatusChange;
    fz(
        "ssIasZone",
        source.types(),
        vec![],
        Arc::new(move |msg, meta| {
            let status = source.status(&msg.data)?;
            let name = |n: &str| {
                if postfix {
                    meta.postfix(n, msg)
                } else {
                    n.to_string()
                }
            };
            Some(zone_bits(status, &alarm_1_bits(property, invert), name))
        }),
    )
}

/// `fz.ias_<type>_alarm_1_report`: the same from `zoneStatus` attribute reports (herdsman's
/// water leak one takes only `attributeReport`, the contact and occupancy ones `readResponse` too).
pub fn fz_ias_alarm_1_report(property: &'static str, invert: bool) -> FromZigbee {
    let types = if property == "water_leak" {
        vec![MessageType::AttributeReport]
    } else {
        REPORT.to_vec()
    };
    fz(
        "ssIasZone",
        types,
        vec![],
        Arc::new(move |msg, _| {
            let status = num(&msg.data, "zoneStatus")?;
            let bits = alarm_1_bits(property, invert);
            Some(zone_bits(status, &bits, str::to_string))
        }),
    )
}

/// `fz.ias_enroll`: `{enrolled, ias_cie_address, zone_id}` from read / reported attributes.
pub fn fz_ias_enroll() -> FromZigbee {
    fz(
        "ssIasZone",
        REPORT,
        vec![],
        Arc::new(|msg, _| {
            // `zoneState !== 0`: a missing state counts as enrolled
            let enrolled = msg.data.get_f64("zoneState") != Some(0.0);
            let mut payload = Payload::from_iter([("enrolled".into(), json!(enrolled))]);
            // an attribute the message lacks is `undefined`, which zigbee2mqtt doesn't publish
            for (key, attribute) in [("ias_cie_address", "iasCieAddr"), ("zone_id", "zoneId")] {
                if let Some(value) = msg.data.get(attribute) {
                    payload.insert(key.into(), value.clone());
                }
            }
            Some(payload)
        }),
    )
}

/// `fz.ias_<property>_alarm_1_with_timeout`: `fz.ias_<property>_alarm_1` plus
/// `{<property>: false}` after the `<property>_timeout` option (`timeout`, default 90 s) from
/// every status change.
fn ias_alarm_1_with_timeout(property: &'static str, timeout: Expose) -> Extend {
    let mut from_zigbee = fz_ias_alarm_1(property, false, false);
    from_zigbee.options = vec![timeout];
    let responder = Responder {
        cluster: "ssIasZone".into(),
        types: ZoneStatusSource::StatusChange.types(),
        respond: RespondImpl::Native(Arc::new(move |msg, meta| {
            let timeout = option_number(meta, &format!("{property}_timeout")).unwrap_or(90.0);
            clear_after(property, msg.endpoint, timeout)
        })),
    };
    Extend {
        from_zigbee: vec![from_zigbee],
        responders: vec![responder],
        ..Default::default()
    }
}

/// `fz.ias_occupancy_alarm_1_with_timeout`
pub fn ias_occupancy_alarm_1_with_timeout() -> Extend {
    ias_alarm_1_with_timeout("occupancy", presets::occupancy_timeout())
}

/// `fz.ias_vibration_alarm_1_with_timeout`
pub fn ias_vibration_alarm_1_with_timeout() -> Extend {
    ias_alarm_1_with_timeout("vibration", presets::vibration_timeout())
}

/// `fz.ias_ace_occupancy_with_timeout`: a keypad's `getPanelStatus` command as a detected
/// occupancy (`fz.occupancy_with_timeout` with `occupancy: 1`).
pub fn ias_ace_occupancy_with_timeout() -> Extend {
    let types = command_types(["getPanelStatus"]).to_vec();
    let from_zigbee = fz(
        "ssIasAce",
        types.clone(),
        vec![presets::occupancy_timeout()],
        Arc::new(|_, _| Some(Payload::from_iter([("occupancy".into(), json!(true))]))),
    );
    let responder = Responder {
        cluster: "ssIasAce".into(),
        types,
        respond: RespondImpl::Native(Arc::new(|msg, meta| {
            let timeout = option_number(meta, "occupancy_timeout").unwrap_or(90.0);
            super::occupancy_timers(meta, msg.endpoint, timeout)
        })),
    };
    Extend {
        from_zigbee: vec![from_zigbee],
        responders: vec![responder],
        ..Default::default()
    }
}
