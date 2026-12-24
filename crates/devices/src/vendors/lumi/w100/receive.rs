//! What the W100 reports: `w100_specific` and `w100_temperature`.

use std::sync::Arc;

use anyhow::{Result, bail};
use serde_json::{Value as Json, json};

use super::super::helpers::{set_meta, write_frame};
use super::events::restore;
use super::frames::{HUB_MAC, PMTSD_MARKER, Pmtsd, tlv_enum, write_thermostat};
use super::{
    FAN_VALUES, Kept, MODE_VALUES, STORE, allowed_fan_modes, allowed_modes, fallback, ha_mode,
    known_state, number_json,
};
use crate::converters::{fz, num};
use crate::utils::date_now;
use crate::{
    Action, Extend, Fields, FromZigbee, MessageType, Meta, Payload, PayloadExt, REPORT,
    RespondImpl, Responder, ZclMessage,
};
use protocol::js;
use protocol::zcl::dt;

/// Keys of the PMTSD protocol and the bogus 'state' of older versions, never updated with
/// 0x0174 (`w100StaleKeys`).
const STALE_KEYS: [&str; 7] = [
    "PW",
    "MW",
    "TW",
    "SW",
    "DW",
    "PMTSD_from_W100_Data",
    "state",
];

/// The bytes of an octet string attribute.
fn bytes(msg: &ZclMessage, attribute: &str) -> Option<Vec<u8>> {
    serde_json::from_value(msg.data.get(attribute)?.clone()).ok()
}

/// `getFromLookupByValue(value, lookup)`
fn name_of(value: u8, lookup: &[(&'static str, u8)]) -> Result<&'static str> {
    if let Some((name, _)) = lookup.iter().find(|(_, v)| *v == value) {
        return Ok(name);
    }
    let values: Vec<String> = lookup.iter().map(|(_, v)| v.to_string()).collect();
    bail!("Expected one of: {}, got: '{value}'", values.join(", "))
}

/// A 0x0174 report: the state it publishes, and what is written back to revert (fan) modes the
/// options don't allow (firmware without tags 8/9 still offers them).
fn thermostat(data: &[u8], meta: &Meta) -> Result<(Payload, Vec<u8>)> {
    let (mut system_mode, mut setpoint, mut fan_mode) = (None, None, None);
    let mut i = 0;
    while i + 2 < data.len() {
        match data[i] {
            1 => system_mode = Some(name_of(data[i + 2], &MODE_VALUES)?),
            2 => {
                let Some(high) = data.get(i + 3) else {
                    bail!("Attempt to access memory outside buffer bounds");
                };
                setpoint = Some(f64::from(i16::from_le_bytes([data[i + 2], *high])) / 100.0);
            }
            3 => fan_mode = Some(name_of(data[i + 2], &FAN_VALUES)?),
            _ => {}
        }
        i += if data[i + 1] == dt::INT16 { 4 } else { 3 };
    }
    let mut revert = vec![];
    let value = |lookup: &[(&str, u8)], mode: &str| {
        (lookup.iter().find(|(n, _)| *n == mode)).map_or(0, |(_, v)| *v)
    };
    let modes = allowed_modes(meta.options);
    if system_mode.is_some_and(|m| !modes.contains(&m)) {
        let mode = fallback(&modes, meta.state.get_str("system_mode"));
        system_mode = Some(mode);
        revert.extend(tlv_enum(1, value(&MODE_VALUES, mode)));
        // the W100 then reports the setpoint of the previous mode
        setpoint = None;
    }
    let fan_modes = allowed_fan_modes(meta.options);
    if fan_mode.is_some_and(|m| !fan_modes.contains(&m)) {
        fan_mode =
            (!fan_modes.is_empty()).then(|| fallback(&fan_modes, meta.state.get_str("fan_mode")));
        if let Some(mode) = fan_mode {
            revert.extend(tlv_enum(3, value(&FAN_VALUES, mode)));
        }
    }
    let mut p = Payload::new();
    if let Some(mode) = system_mode {
        p.set("system_mode", mode);
    }
    if let Some(setpoint) = setpoint {
        p.set("occupied_heating_setpoint", number_json(setpoint));
    }
    if let Some(mode) = fan_mode {
        p.set("fan_mode", mode);
    }
    for key in STALE_KEYS {
        if meta.state.get(key).is_some_and(|v| !v.is_null()) {
            p.set(key, Json::Null);
        }
    }
    Ok((p, revert))
}

/// A 0xFFF2 frame of the W100: the state it publishes and the answer. Without acknowledgement
/// and sending back the resulting values, the W100 blocks (E01/E02).
struct PmtsdFrame {
    state: Payload,
    /// The counter of the frame to acknowledge.
    acknowledge: Option<u8>,
    answer: Option<Pmtsd>,
}

impl PmtsdFrame {
    fn parse(frame: &[u8], meta: &Meta) -> Self {
        let mut state = known_state(meta.state);
        let mut pmtsd = Pmtsd::current(meta);
        let marker = (frame.windows(PMTSD_MARKER.len())).position(|w| w == PMTSD_MARKER);
        let after = marker.map(|at| &frame[at + PMTSD_MARKER.len()..]);
        let mut answer = false;
        match after {
            Some([]) => {
                state.set("action", "W100_PMTSD_request");
                answer = true;
            }
            Some([length, data @ ..]) => {
                let data = &data[..data.len().min(usize::from(*length))];
                if !data.is_empty() {
                    changed(data, &mut pmtsd, &mut state, meta);
                    answer = true;
                }
            }
            None => {}
        }
        Self {
            state,
            acknowledge: (frame.get(3) == Some(&0x84)).then(|| frame.get(4).copied().unwrap_or(0)),
            answer: answer.then_some(pmtsd),
        }
    }

    fn answer(&self) -> Vec<Action> {
        let mut steps = vec![];
        if let Some(counter) = self.acknowledge {
            let payload = [&[0x00, 0x00, 0x00][..], &HUB_MAC, &[0x00]].concat();
            steps.push(write_frame(0x24, counter, 0x05, &payload));
        }
        if let Some(pmtsd) = &self.answer {
            steps.extend(pmtsd.send());
        }
        steps
    }
}

/// The changed values of a frame (`T21_S1`): into `pmtsd` and the published `state`. (Fan)
/// modes the options don't allow go back to the previous ones, which the answer reverts.
fn changed(data: &[u8], pmtsd: &mut Pmtsd, state: &mut Payload, meta: &Meta) {
    let previous = pmtsd.state();
    // `toString("ascii")`
    let text: String = data.iter().map(|b| char::from(b & 0x7f)).collect();
    let mut received = vec![chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string()];
    for pair in text.trim_end_matches('\0').split('_') {
        let Some(letter) = pair.chars().next() else {
            continue;
        };
        let value = &pair[letter.len_utf8()..];
        let number = js::parse_float(&json!(value));
        let Some(i) = Pmtsd::index(letter).filter(|_| !number.is_nan()) else {
            continue;
        };
        pmtsd.0[i] = number;
        let key = format!("{}W", letter.to_ascii_uppercase());
        state.set(&key, value);
        received.push(format!("{key}{value}"));
    }
    state.set("PMTSD_from_W100_Data", received.join("_"));
    let new = pmtsd.state();
    let modes = allowed_modes(meta.options);
    if !new
        .get_str("system_mode")
        .is_some_and(|m| modes.contains(&m))
    {
        pmtsd.set_mode(fallback(&modes, previous.get_str("system_mode")));
    }
    let fan_modes = allowed_fan_modes(meta.options);
    if !fan_modes.is_empty()
        && !new
            .get_str("fan_mode")
            .is_some_and(|m| fan_modes.contains(&m))
    {
        pmtsd.set_fan_mode(fallback(&fan_modes, previous.get_str("fan_mode")));
    }
    state.extend(pmtsd.state());
}

fn convert(msg: &ZclMessage, meta: &Meta) -> Result<Payload> {
    let mut p = Payload::new();
    if let Some(v) = msg.data.get("370") {
        let on = js::to_int32(js::number(v)) & 1 != 0;
        p.set("thermostat_mode", if on { "ON" } else { "OFF" });
    }
    // older versions published a bogus 'state' from tag 100 (temperature)
    if msg.data.contains_key("247") && meta.state.get("state").is_some_and(|v| !v.is_null()) {
        p.set("state", Json::Null);
    }
    if let Some(data) = bytes(msg, "372") {
        p.extend(thermostat(&data, meta)?.0);
    }
    if let Some(frame) = bytes(msg, "65522") {
        p.extend(PmtsdFrame::parse(&frame, meta).state);
    }
    Ok(p)
}

/// What herdsman's `w100_specific` keeps and sends itself.
fn respond(msg: &ZclMessage, meta: &Meta) -> Vec<Action> {
    let report = msg.msg_type == MessageType::AttributeReport;
    let now = date_now();
    (meta.store).with(meta.device.ieee_addr, STORE, |k: &mut Kept| {
        if report {
            k.last_report = Some(now);
        }
        if msg.data.contains_key("247") {
            k.struct_received = now;
        }
    });
    let mut steps = vec![];
    // reported on power on
    if report && msg.data.contains_key("238") {
        steps.push(restore(true));
    }
    if let Some(data) = bytes(msg, "372") {
        // firmware updated without reconfigure
        if ha_mode(meta.device).is_none() {
            let mode = meta.state.get("thermostat_mode").filter(|v| !v.is_null());
            let mode = mode.cloned().unwrap_or_else(|| json!("ON"));
            steps.push(set_meta("w100HaMode", mode));
            steps.push(Action::ExposesChanged);
        }
        // a frame that doesn't convert is logged by the converter
        if let Ok((_, revert)) = thermostat(&data, meta)
            && !revert.is_empty()
        {
            steps.push(write_thermostat(&revert));
        }
    }
    if let Some(frame) = bytes(msg, "65522") {
        steps.push(Action::Try {
            actions: PmtsdFrame::parse(&frame, meta).answer(),
            fallback: vec![Action::warn(format!(
                "Aqara W100: Failed to respond to PMTSD frame: {}",
                Action::CAUGHT_ERROR
            ))],
        });
    }
    steps
}

/// `lumi.fromZigbee.w100_specific`
pub fn specific() -> Extend {
    let from_zigbee = fz(
        "manuSpecificLumi",
        REPORT,
        vec![],
        Arc::new(|msg, meta| match convert(msg, meta) {
            Ok(p) => Some(p),
            Err(e) => {
                tracing::error!("{}: {} conversion failed: {e:#}", meta.model, msg.cluster);
                None
            }
        }),
    );
    Extend {
        from_zigbee: vec![from_zigbee],
        responders: vec![Responder {
            cluster: "manuSpecificLumi".into(),
            types: REPORT.to_vec(),
            respond: RespondImpl::Native(Arc::new(respond)),
        }],
        ..Default::default()
    }
}

/// `lumi.fromZigbee.w100_temperature`: also the climate's `local_temperature`, and the defaults
/// of what the thermostat didn't report yet.
pub fn fz_temperature() -> FromZigbee {
    fz(
        "msTemperatureMeasurement",
        REPORT,
        vec![],
        Arc::new(|msg, meta| {
            let temperature = number_json(num(&msg.data, "measuredValue")? / 100.0);
            let mut p = Payload::new();
            p.set("temperature", temperature.clone());
            p.set("local_temperature", temperature);
            p.extend(known_state(meta.state));
            Some(p)
        }),
    )
}
