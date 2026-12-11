//! Schneider Electric (herdsman-converters `devices/schneider_electric.ts`): the PowerTag power
//! sensors (Green Power).

use std::sync::Arc;

use serde_json::{Map, Value as Json};

use crate::converters::fz;
use crate::extends::new_green_power_command;
use crate::{
    Action, Extend, Fields, MessageType, Meta, Payload, PayloadExt, RespondImpl, Responder,
    ZclMessage, command_types, number_json,
};
use protocol::green_power::gpd_command;
use protocol::js;
use protocol::zcl::specific::GpdFrame;

/// The store key of an acknowledgement the converter leaves to the responder.
const ACK: &str = "powertag_ack";

/// `rxAfterTx` of a notification's options: the device listens for an answer.
const RX_AFTER_TX: u64 = 1 << 11;

/// `(attribute, property)` of haElectricalMeasurement divided by `acVoltageDivisor`
const VOLTAGES: [(&str, &str); 6] = [
    ("rmsVoltage", "voltage_phase_a"),
    ("rmsVoltagePhB", "voltage_phase_b"),
    ("rmsVoltagePhC", "voltage_phase_c"),
    ("19200", "voltage_phase_ab"),
    ("19456", "voltage_phase_bc"),
    ("19712", "voltage_phase_ca"),
];

/// `(attribute, property)` of haElectricalMeasurement divided by `acCurrentDivisor`
const CURRENTS: [(&str, &str); 3] = [
    ("rmsCurrent", "current_phase_a"),
    ("rmsCurrentPhB", "current_phase_b"),
    ("rmsCurrentPhC", "current_phase_c"),
];

/// `(attribute, property)` of haElectricalMeasurement in kW: `* 1000 / powerDivisor`
const POWERS: [(&str, &str); 5] = [
    ("totalActivePower", "power"),
    ("totalApparentPower", "power_apparent"),
    ("activePower", "power_phase_a"),
    ("activePowerPhB", "power_phase_b"),
    ("activePowerPhC", "power_phase_c"),
];

/// `(attribute, property)` of seMetering divided by `divisor`
const ENERGIES: [(&str, &str); 4] = [
    ("currentSummDelivered", "energy"),
    ("16652", "energy_phase_a"),
    ("16908", "energy_phase_b"),
    ("17164", "energy_phase_c"),
];

/// `fzLocal.schneider_powertag`: the attribute reports of a PowerTag, and the acknowledgement
/// it waits for when it set `rxAfterTx` (herdsman sends it before returning the state; here
/// the responder sends it after the state is published).
pub fn powertag() -> Extend {
    let types = command_types(["notification", "commissioningNotification"]);
    let convert = fz(
        "greenPower",
        types.clone(),
        vec![],
        Arc::new(|msg, meta| {
            if msg.msg_type != MessageType::command("notification") {
                return None;
            }
            let command_id = new_green_power_command(msg, meta)?;
            let mut state = Payload::new();
            if command_id == gpd_command::MANUFACTURER_ATTRIBUTE_REPORTING {
                // 0xa0 and 0xa3 aren't handled ("Should handle this cluster as well")
                attribute_report(msg.data.get("commandFrame"), &mut state);
            }
            if msg
                .data
                .get_u64("options")
                .is_some_and(|o| o & RX_AFTER_TX != 0)
            {
                (meta.store).with(meta.device.ieee_addr, ACK, |ack: &mut bool| *ack = true);
            }
            Some(state)
        }),
    );
    let responder = Responder {
        cluster: "greenPower".into(),
        types: types.to_vec(),
        respond: RespondImpl::Native(Arc::new(acknowledge)),
    };
    Extend {
        from_zigbee: vec![convert],
        responders: vec![responder],
        ..Extend::default()
    }
}

/// The state of a 0xa1 report of haElectricalMeasurement or seMetering.
fn attribute_report(frame: Option<&Json>, state: &mut Payload) {
    let Some(frame) = frame else {
        return;
    };
    let empty = Map::new();
    let attrs = frame
        .get("attributes")
        .and_then(Json::as_object)
        .unwrap_or(&empty);
    match frame.get_u64("clusterID") {
        Some(0x0b04) => {
            for (attribute, property) in VOLTAGES {
                scaled(state, attrs, attribute, property, 1.0, "acVoltageDivisor");
            }
            for (attribute, property) in CURRENTS {
                scaled(state, attrs, attribute, property, 1.0, "acCurrentDivisor");
            }
            for (attribute, property) in POWERS {
                scaled(state, attrs, attribute, property, 1000.0, "powerDivisor");
            }
            let frequency = ("acFrequency", "ac_frequency");
            scaled(
                state,
                attrs,
                frequency.0,
                frequency.1,
                1.0,
                "acFrequencyDivisor",
            );
        }
        Some(0x0702) => {
            for (attribute, property) in ENERGIES {
                scaled(state, attrs, attribute, property, 1.0, "divisor");
            }
            if let Some(factor) = attrs.get("powerFactor") {
                state.set("power_factor", factor.clone());
            }
        }
        _ => {}
    }
}

/// `property` = `attribute * factor / divisor` of the same report, when it has `attribute`
/// (JavaScript arithmetic: a missing divisor is NaN, published as `null`).
fn scaled(
    state: &mut Payload,
    attrs: &Map<String, Json>,
    attribute: &str,
    property: &str,
    factor: f64,
    divisor: &str,
) {
    let Some(value) = attrs.get(attribute) else {
        return;
    };
    let divisor = attrs.get(divisor).map_or(f64::NAN, js::number);
    let value = js::number(value);
    let value = if factor == 1.0 { value } else { value * factor };
    state.set(property, number_json(value / divisor));
}

/// The acknowledgement the converter left for this notification: "Schneider specific ACK to
/// make PowerTag happy", a greenPower `response` with GPD command 0xfe and one zero byte.
fn acknowledge(msg: &ZclMessage, meta: &Meta) -> Vec<Action> {
    let ieee = meta.device.ieee_addr;
    if !(meta.store).with(ieee, ACK, |ack: &mut bool| std::mem::take(ack)) {
        return vec![];
    }
    let Some(source_id) = msg
        .data
        .get_u64("srcID")
        .and_then(|s| u32::try_from(s).ok())
    else {
        return vec![];
    };
    // `gppNwkAddr ?? COORDINATOR_ADDRESS`
    let temp_master = (msg.data.get_u64("gppNwkAddr")).and_then(|n| u16::try_from(n).ok());
    vec![Action::GreenPowerResponse {
        temp_master: temp_master.unwrap_or(0),
        source_id,
        frame: GpdFrame::Other {
            command_id: 0xfe,
            buffer: vec![0],
        },
    }]
}
