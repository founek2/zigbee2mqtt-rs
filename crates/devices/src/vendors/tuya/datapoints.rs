//! Tuya datapoints (`dataResponse` / `dataReport` / `dataRequest`) and herdsman's datapoint
//! table converters (`tuya.fz.datapoints` / `tuya.tz.datapoints` with `meta.tuyaDatapoints`).

use std::borrow::Cow;
use std::sync::atomic::{AtomicU16, Ordering};

use anyhow::{Result, bail};
use serde_json::{Value as Json, json};

use std::sync::Arc;

use super::value_converters::{DpValue, ToDevice, ValueConverter};
use super::{CLUSTER, NO_DEFAULT_RESPONSE, dp_type, tuya_command};
use crate::converters::{fz, msg_processed};
use crate::{
    Action, Extend, Meta, Payload, PayloadExt, SetMeta, SetResult, ToZigbee, ZclMessage,
    command_types,
};
use protocol::js;
use protocol::zcl::specific::TuyaDatapointValue;
use protocol::zcl::specific::manu_specific_tuya::{DataRequest, SendData};

/// Parses the payload of `dataResponse` / `dataReport`: `seq` (uint16) + datapoints
/// (`dp`, `datatype`, uint16 big endian length, data), like herdsman's
/// `LIST_TUYA_DATAPOINT_VALUES`.
pub fn parse_datapoints(payload: &[u8]) -> serde_json::Map<String, Json> {
    let mut data = serde_json::Map::new();
    let seq = payload
        .get(..2)
        .map_or(0, |b| u16::from_le_bytes([b[0], b[1]]));
    let mut values = vec![];
    let mut rest = payload.get(2..).unwrap_or_default();
    while rest.len() >= 4 {
        let len = usize::from(u16::from_be_bytes([rest[2], rest[3]]));
        let Some(bytes) = rest.get(4..4 + len) else {
            break;
        };
        values.push(json!({"dp": rest[0], "datatype": rest[1], "data": bytes}));
        rest = &rest[4 + len..];
    }
    data.set("seq", seq);
    data.set("dpValues", Json::Array(values));
    data
}

/// `getDataValue`
pub fn data_value(dp_value: &Json) -> Json {
    let bytes: Vec<u8> = dp_value["data"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|b| b.as_u64().and_then(|b| u8::try_from(b).ok()))
                .collect()
        })
        .unwrap_or_default();
    let number = || bytes.iter().fold(0u64, |acc, b| (acc << 8) | u64::from(*b));
    match dp_value["datatype"]
        .as_u64()
        .and_then(|t| u8::try_from(t).ok())
    {
        Some(dp_type::RAW) => json!(bytes),
        Some(dp_type::BOOL) => json!(bytes.first() == Some(&1)),
        Some(dp_type::VALUE | dp_type::BITMAP) => {
            // JavaScript `value << 8` works on 32 bit signed integers
            json!(js::to_int32(number() as f64))
        }
        Some(dp_type::STRING) => {
            json!(bytes.iter().map(|b| char::from(*b)).collect::<String>())
        }
        Some(dp_type::ENUM) => json!(bytes.first().copied().unwrap_or_default()),
        _ => Json::Null,
    }
}

static SEQ: AtomicU16 = AtomicU16::new(0);

/// herdsman's sequence number of datapoint commands sent without one.
fn next_seq() -> u16 {
    SEQ.try_update(Ordering::Relaxed, Ordering::Relaxed, |s| {
        Some((s + 1) % 0xffff)
    })
    .unwrap_or_default()
}

/// `meta.tuyaSendCommand`: the command datapoints are written with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SendCommand {
    #[default]
    DataRequest,
    SendData,
}

impl std::str::FromStr for SendCommand {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        match s {
            "dataRequest" => Ok(Self::DataRequest),
            "sendData" => Ok(Self::SendData),
            other => bail!("unknown send_command '{other}'"),
        }
    }
}

impl SendCommand {
    /// `sendDataPoints(entity, dpValues, cmd, seq)` (`disableDefaultResponse`).
    fn send_values(self, dp_values: Vec<TuyaDatapointValue>, seq: u16) -> Action {
        match self {
            Self::DataRequest => tuya_command(DataRequest { seq, dp_values }, NO_DEFAULT_RESPONSE),
            Self::SendData => tuya_command(SendData { seq, dp_values }, NO_DEFAULT_RESPONSE),
        }
    }

    /// `sendDataPoints(entity, [dpValue], cmd, seq)`
    fn send(self, dp: u8, datatype: u8, data: &[u8], seq: u16) -> Action {
        let dp_values = vec![TuyaDatapointValue {
            dp,
            datatype,
            data: data.to_vec(),
        }];
        self.send_values(dp_values, seq)
    }
}

/// `sendDataPoints(entity, dpValues, cmd)`: several datapoints in one command, with the next
/// transaction number.
pub fn send_datapoints(dp_values: Vec<TuyaDatapointValue>, cmd: SendCommand) -> Action {
    cmd.send_values(dp_values, next_seq())
}

/// `dpValueFromEnum(dp, value)`
pub fn dp_value_enum(dp: u8, value: u8) -> TuyaDatapointValue {
    TuyaDatapointValue {
        dp,
        datatype: dp_type::ENUM,
        data: vec![value],
    }
}

/// `convertDecimalValueTo4ByteHexArray`: `Math.round`, negative values as two's complement.
fn value_bytes(v: f64) -> [u8; 4] {
    js::to_uint32(js::math_round(v)).to_be_bytes()
}

/// `sendDataPoint*(entity, dp, value, cmd)`: a datapoint sent with `cmd`.
/// `seq`: herdsman's `seq` argument, else the next transaction number.
pub fn send_datapoint_with(
    dp: u8,
    datatype: u8,
    value: &Json,
    cmd: SendCommand,
    seq: Option<u16>,
) -> Result<Action> {
    let v = datapoint_value(dp, datatype, value)?;
    Ok(send_bytes(dp, datatype, &v.data, cmd, seq))
}

/// `dpValueFromBool` / `FromNumberValue` / `FromEnum` / `FromString` / `FromRaw` /
/// `FromBitmap`: a datapoint's value encoded as its datatype (a `dpValues` entry of
/// `sendDataPoints`).
pub fn datapoint_value(dp: u8, datatype: u8, value: &Json) -> Result<TuyaDatapointValue> {
    let data = match datatype {
        // `value ? 1 : 0`
        dp_type::BOOL => vec![u8::from(js::truthy(value))],
        dp_type::VALUE => {
            let Some(v) = value.as_f64() else {
                bail!("datapoint {dp}: value must be a number, got {value}")
            };
            value_bytes(v).to_vec()
        }
        dp_type::ENUM => vec![
            value
                .as_u64()
                .and_then(|v| u8::try_from(v).ok())
                .ok_or_else(|| anyhow::anyhow!("datapoint {dp}: enum must be a number 0..255"))?,
        ],
        // `convertStringToHexArray`: the char codes, stored as bytes
        dp_type::STRING => value
            .as_str()
            .unwrap_or_default()
            .encode_utf16()
            .map(|c| c.to_le_bytes()[0])
            .collect(),
        dp_type::RAW | dp_type::BITMAP => value
            .as_array()
            .and_then(|a| {
                a.iter()
                    .map(|b| b.as_u64().and_then(|b| u8::try_from(b).ok()))
                    .collect::<Option<Vec<u8>>>()
            })
            .ok_or_else(|| anyhow::anyhow!("datapoint {dp}: raw data must be an array of bytes"))?,
        other => bail!("datapoint {dp}: unknown datatype {other}"),
    };
    Ok(TuyaDatapointValue { dp, datatype, data })
}

/// A datapoint of encoded `data`, with transaction number `seq`, else the next one.
pub(super) fn send_bytes(
    dp: u8,
    datatype: u8,
    data: &[u8],
    cmd: SendCommand,
    seq: Option<u16>,
) -> Action {
    cmd.send(dp, datatype, data, seq.unwrap_or_else(next_seq))
}

// --- the datapoint table (tuya.fz.datapoints / tuya.tz.datapoints) -----------------------

/// An entry of herdsman's `meta.tuyaDatapoints`: `[dp, key, converter, {optimistic}]`. Entries
/// without a key spread the converter's object into the state.
#[derive(Clone, Debug)]
pub struct Datapoint {
    pub dp: u8,
    pub key: Option<String>,
    pub converter: Option<ValueConverter>,
    pub optimistic: bool,
    /// `skip`: the key is not sent when this holds
    pub skip: Option<Skip>,
}

/// The `skip` predicates of datapoint entries (`tuya.skip.*`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Skip {
    /// `stateOnAndBrightnessPresent`: no state when brightness is set and the state is already
    /// the requested one (avoids 100% -> X% brightness jumps)
    StateOnAndBrightnessPresent,
}

impl Skip {
    pub(super) fn applies(self, set: &SetMeta) -> bool {
        match self {
            Self::StateOnAndBrightnessPresent => {
                let key = match set.endpoint_name {
                    Some(ep) if set.meta.endpoints.multi_endpoint => format!("state_{ep}"),
                    _ => "state".to_string(),
                };
                set.message.get("brightness").is_some_and(|b| !b.is_null())
                    && set.meta.state.get(&key) == set.message.get("state")
            }
        }
    }
}

/// The `fromZigbee` / `toZigbee` of `tuyaBase({dp: true})` for a datapoint table.
pub fn datapoints(table: Vec<Datapoint>) -> Extend {
    datapoints_with(table, SendCommand::DataRequest)
}

/// [`datapoints`] written with `send_command` (`meta.tuyaSendCommand`).
pub fn datapoints_with(table: Vec<Datapoint>, send_command: SendCommand) -> Extend {
    build(table, send_command, false)
}

/// [`datapoints`] with `tzLocal.dualRailDatapoints` (TS0301_dual_rail) instead of
/// `tuya.tz.datapoints`: the rails' positions must be 0 - 100, and a message with both of them
/// sends the top rail's first.
pub fn dual_rail_datapoints(table: Vec<Datapoint>) -> Extend {
    build(table, SendCommand::DataRequest, true)
}

fn build(table: Vec<Datapoint>, send_command: SendCommand, dual_rail: bool) -> Extend {
    let table = Arc::new(table);
    let keys: Vec<String> = table
        .iter()
        .filter(|d| d.converter.as_ref().is_some_and(ValueConverter::can_set))
        .filter_map(|d| d.key.clone())
        .collect();
    let fz_table = table.clone();
    let from_zigbee = vec![fz(
        CLUSTER,
        command_types([
            "dataResponse",
            "dataReport",
            "dataReportAlt",
            "activeStatusReport",
            "activeStatusReportAlt",
        ]),
        vec![],
        Arc::new(move |msg, meta| from_datapoints(&fz_table, msg, meta)),
    )];
    let mut to_zigbee = ToZigbee::new(keys).on_set(move |key, _, set| {
        if dual_rail {
            dual_rail_set(&table, key, set, send_command)
        } else {
            to_datapoints(&table, key, set, send_command)
        }
    });
    to_zigbee.endpoint_keys = true;
    Extend {
        from_zigbee,
        to_zigbee: vec![to_zigbee],
        ..Default::default()
    }
}

/// `tuya.fz.datapoints`
fn from_datapoints(table: &[Datapoint], msg: &ZclMessage, meta: &Meta) -> Option<Payload> {
    if msg_processed(msg, meta) {
        return None;
    }
    let mut result = Payload::new();
    // what herdsman's converters `publish` before the result
    let mut published = Payload::new();
    // `meta.state` with what earlier datapoints of the message changed in it
    let mut state = Cow::Borrowed(meta.state);
    for dp_value in msg.data.get("dpValues")?.as_array()? {
        let dp = dp_value["dp"].as_u64().unwrap_or_default();
        let value = data_value(dp_value);
        let entry = table.iter().find(|d| u64::from(d.dp) == dp);
        let Some((entry, converter)) = entry
            .and_then(|e| e.converter.as_ref().map(|c| (e, c)))
            .filter(|(_, c)| c.can_get())
        else {
            // herdsman's template string: `undefined` without a manufacturer name
            tracing::debug!(
                "Datapoint {dp} not defined for '{}' with value {}",
                meta.device.manuf_name.as_deref().unwrap_or("undefined"),
                js::string(&value)
            );
            continue;
        };
        let meta = Meta {
            state: &state,
            ..*meta
        };
        let converted = match converter.decode_in(&value, &meta, Some(msg)) {
            Ok(c) => c,
            Err(e) => {
                tracing::error!("{}: datapoint {dp}: {e:#}", meta.device.ieee_addr);
                return None;
            }
        };
        if !converted.extra.is_empty() {
            state.to_mut().extend(converted.extra.clone());
            published.extend(converted.extra);
        }
        match (&entry.key, converted.value) {
            (Some(key), Some(v)) => {
                result.insert(key.clone(), v);
            }
            // `Object.assign(result, {...from(), ...result})`
            (None, Some(Json::Object(values))) => {
                for (k, v) in values {
                    result.entry(k).or_insert(v);
                }
            }
            // `undefined`
            _ => {}
        }
    }
    published.extend(result);
    (!published.is_empty()).then_some(published)
}

/// `tuya.tz.datapoints`: one call handles every key of the message.
fn to_datapoints(
    table: &[Datapoint],
    key: &str,
    set: &SetMeta,
    send_command: SendCommand,
) -> Result<SetResult> {
    let mut state = Payload::new();
    let mut actions = vec![];
    for (attr, value) in set.message {
        let converted_key = match set.endpoint_name {
            Some(ep)
                if set.meta.endpoints.multi_endpoint && !attr.starts_with(&format!("{key}_")) =>
            {
                format!("{attr}_{ep}")
            }
            _ => attr.clone(),
        };
        let entry = table
            .iter()
            .find(|d| d.key.as_deref() == Some(converted_key.as_str()));
        let Some((entry, converter)) = entry
            .and_then(|e| e.converter.as_ref().map(|c| (e, c)))
            .filter(|(_, c)| c.can_set())
        else {
            bail!("No datapoint defined for '{attr}'");
        };
        if entry.skip.is_some_and(|s| s.applies(set)) {
            continue;
        }
        match converter.encode(value, set)? {
            Some(ToDevice::Value(v)) => {
                let dp = converter.datapoint(&v).unwrap_or(entry.dp);
                actions.push(send(send_command, dp, &v));
            }
            Some(ToDevice::Sent(sent)) => actions.extend(sent),
            None => {}
        }
        if entry.optimistic {
            state.insert(attr.clone(), value.clone());
        }
    }
    Ok(SetResult { actions, state })
}

/// `tzLocal.dualRailDatapoints.convertSet`
fn dual_rail_set(
    table: &[Datapoint],
    key: &str,
    set: &SetMeta,
    send_command: SendCommand,
) -> Result<SetResult> {
    // `position` addressed to an endpoint is that rail's
    let position_key = |attr: &str| match set.endpoint_name {
        Some(ep) if attr == "position" => format!("position_{ep}"),
        _ => attr.to_string(),
    };
    for (attr, target) in set.message {
        if matches!(
            position_key(attr).as_str(),
            "position_top" | "position_bottom"
        ) {
            let v = crate::utils::assert_number(target, Some("position"))?;
            if !v.is_finite() || !(0.0..=100.0).contains(&v) {
                bail!("Position must be between 0 and 100");
            }
        }
    }
    let find = |rail: &str| set.message.iter().find(|(a, _)| position_key(a) == rail);
    if set.message.len() == 2
        && let (Some(top), Some(bottom)) = (find("position_top"), find("position_bottom"))
    {
        // Zigbee2MQTT can put the selected endpoint's position last; send top first regardless.
        let message: Payload = [top, bottom]
            .into_iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        let set = SetMeta {
            message: &message,
            ..*set
        };
        return to_datapoints(table, key, &set, send_command);
    }
    to_datapoints(table, key, set, send_command)
}

/// `sendDataPoint*` with sequence 1, as `tuya.tz.datapoints` sends.
fn send(cmd: SendCommand, dp: u8, value: &DpValue) -> Action {
    let (datatype, data) = match value {
        DpValue::Bool(b) => (dp_type::BOOL, vec![u8::from(*b)]),
        DpValue::Number(n) => (dp_type::VALUE, value_bytes(*n).to_vec()),
        DpValue::Enum(e) => (dp_type::ENUM, vec![*e]),
        // `charCodeAt`, stored as bytes
        DpValue::Str(s) => (
            dp_type::STRING,
            s.encode_utf16().map(|c| c.to_le_bytes()[0]).collect(),
        ),
        DpValue::Raw(b) => (dp_type::RAW, b.clone()),
    };
    cmd.send(dp, datatype, &data, 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ZclAction, ZclCommand};

    #[test]
    fn datapoints_roundtrip() {
        // seq 0x0102, dp 104 value 600, dp 102 string "12:00:00"
        let mut p = vec![0x02, 0x01, 104, 2, 0, 4, 0, 0, 0x02, 0x58, 102, 3, 0, 8];
        p.extend_from_slice(b"12:00:00");
        let d = parse_datapoints(&p);
        assert_eq!(d["seq"], 0x0102);
        let dps = d["dpValues"].as_array().unwrap();
        assert_eq!(data_value(&dps[0]), json!(600));
        assert_eq!(data_value(&dps[1]), json!("12:00:00"));
        use crate::CommandKey;
        let Action::Zcl(ZclAction::Command(ZclCommand {
            command,
            payload,
            disable_response,
            disable_default_response,
            ..
        })) = send_datapoint_with(
            104,
            dp_type::VALUE,
            &json!(600),
            SendCommand::DataRequest,
            None,
        )
        .unwrap()
        else {
            panic!()
        };
        // herdsman's `{disableDefaultResponse: true}`
        assert_eq!(
            (command, disable_response, disable_default_response),
            (CommandKey::Id(0), false, true)
        );
        assert_eq!(
            payload.as_bytes().unwrap()[2..],
            [104, 2, 0, 4, 0, 0, 0x02, 0x58]
        );
    }
}
