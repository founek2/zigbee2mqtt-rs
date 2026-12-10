//! The cluster specific commands devices send, decoded from herdsman's table
//! (`ZclFrame.parsePayloadCluster`): a client to server command, or a server to client one of
//! `commandsResponse`, with its parameters by herdsman's names. A frame herdsman can't parse (an
//! unknown command, a fixed size value past the end, a value outside its restrictions, an
//! encoding herdsman reads by hand) isn't decoded: zigbee-herdsman delivers it as `raw`.

use serde_json::{Map, Value as Json, json};

use super::{COMMANDS, Command, Parameter, buffalo};
use crate::zcl::reader::Reader;
use crate::zcl::types::{dt, read_value};

/// The command `command` of the cluster `cluster_id` with its parameters (`server_to_client`:
/// one of herdsman's `commandsResponse`), or `None` when herdsman can't parse it.
pub fn decode_command(
    cluster_id: u16,
    server_to_client: bool,
    command: u8,
    payload: &[u8],
) -> Option<(&'static str, Map<String, Json>)> {
    let cluster = COMMANDS.iter().find(|c| c.id == cluster_id)?;
    let list = if server_to_client {
        &cluster.responses
    } else {
        &cluster.commands
    };
    let command = list.iter().find(|c| c.id == command)?;
    Some((command.name.as_str(), command.decode(payload)?))
}

/// herdsman `LIST_TYPES`: lists whose length is the parameter before them.
const LIST_TYPES: [u16; 5] = [
    buffalo::LIST_UINT8,
    buffalo::LIST_UINT16,
    buffalo::LIST_UINT24,
    buffalo::LIST_UINT32,
    buffalo::LIST_ZONEINFO,
];

impl Command {
    /// The parameters in order; one whose conditions don't hold is left out.
    fn decode(&self, payload: &[u8]) -> Option<Map<String, Json>> {
        let mut r = Reader::new(payload);
        let mut out = Map::new();
        for (i, p) in self.parameters.iter().enumerate() {
            if !p
                .conditions
                .iter()
                .all(|c| c.holds(&out, Some(r.remaining())))
            {
                continue;
            }
            let length = LIST_TYPES
                .contains(&p.data_type)
                .then(|| i.checked_sub(1).map(|l| &self.parameters[l]))
                .flatten()
                .and_then(|l| out.get(&l.name))
                .and_then(Json::as_u64)
                .and_then(|n| usize::try_from(n).ok());
            let value = read(&mut r, p.data_type, length, &out)?;
            out.insert(p.name.clone(), p.process_read(value)?);
        }
        Some(out)
    }
}

impl Parameter {
    /// herdsman `processParameterRead`: a special value as it is, the type's non-value as `NaN`
    /// (`null` here) unless it is the parameter's minimum or maximum, else the restrictions.
    fn process_read(&self, value: Json) -> Option<Json> {
        let special = self.special.as_ref().is_some_and(|s| {
            let key = value
                .as_str()
                .map_or_else(|| value.to_string(), String::from);
            s.contains_key(&key)
        });
        if special {
            return Some(value);
        }
        if let (Some(invalid), Some(v)) = (non_value(self.data_type), value.as_f64())
            && v == invalid
        {
            let bound = self.min == Some(v) || self.max == Some(v);
            return Some(if bound { value } else { Json::Null });
        }
        self.check(&value).ok()?;
        Some(value)
    }
}

/// herdsman `ZCL_TYPE_INVALID_BY_TYPE` (the 56 and 64 bit ones are `bigint`s, which never
/// equal a decoded number).
#[expect(
    clippy::cast_precision_loss,
    reason = "the non-values below 2^53 are exact in an f64"
)]
fn non_value(data_type: u16) -> Option<f64> {
    let max = |bytes: u32| ((1u64 << (8 * bytes)) - 1) as f64;
    let min = |bytes: u32| -((1u64 << (8 * bytes - 1)) as f64);
    Some(match u8::try_from(data_type).ok()? {
        dt::BOOL | dt::UINT8 | dt::ENUM8 => max(1),
        dt::UINT16 | dt::ENUM16 | 0xe8 | 0xe9 => max(2),
        dt::UINT24 => max(3),
        dt::UINT32 | 0xe0..=0xe2 | 0xea => max(4),
        0x24 => max(5),
        0x25 => max(6),
        0x28 => min(1),
        0x29 => min(2),
        0x2a => min(3),
        0x2b => min(4),
        0x2c => min(5),
        0x2d => min(6),
        _ => return None,
    })
}

/// Up to `n` bytes: herdsman reads strings and buffers with `subarray`, which gives fewer at the
/// end of the frame.
fn take_up_to<'a>(r: &mut Reader<'a>, n: usize) -> &'a [u8] {
    let n = n.min(r.remaining());
    r.take(n).unwrap_or_default()
}

/// herdsman `readListThermoTransitions`: `numoftrans` transitions, with the heat / cool setpoint
/// the bits of `mode` announce.
fn thermo_transitions(r: &mut Reader, payload: &Map<String, Json>) -> Option<Json> {
    let count = payload.get("numoftrans")?.as_u64()?;
    let mode = payload.get("mode")?.as_u64()?;
    let mut out = vec![];
    for _ in 0..count {
        let mut t = Map::new();
        t.insert("transitionTime".into(), json!(r.u16()?));
        if mode & 1 != 0 {
            t.insert("heatSetpoint".into(), json!(r.i16()?));
        }
        if mode & 2 != 0 {
            t.insert("coolSetpoint".into(), json!(r.i16()?));
        }
        out.push(Json::Object(t));
    }
    Some(Json::Array(out))
}

/// `BuffaloZcl.read` (`payload`: the parameters read so far); `None` where herdsman throws or
/// reads an encoding of its own.
fn read(
    r: &mut Reader,
    data_type: u16,
    length: Option<usize>,
    payload: &Map<String, Json>,
) -> Option<Json> {
    let list = |r: &mut Reader, bytes: usize| -> Option<Json> {
        let values: Option<Vec<u64>> = (0..length?).map(|_| r.uint_n(bytes)).collect();
        Some(json!(values?))
    };
    Some(match data_type {
        // a length of 0xff / 0xffff is the non-value: an empty string
        0x41 => match r.u8()? {
            0xff => json!([]),
            n => json!(take_up_to(r, n.into())),
        },
        0x42 => match r.u8()? {
            0xff => json!(""),
            n => json!(String::from_utf8_lossy(take_up_to(r, n.into()))),
        },
        0x43 => match r.u16()? {
            0xffff => json!([]),
            n => json!(take_up_to(r, n.into())),
        },
        0x44 => match r.u16()? {
            0xffff => json!(""),
            n => json!(String::from_utf8_lossy(take_up_to(r, n.into()))),
        },
        t if t <= 0xff => read_value(r, u8::try_from(t).ok()?)?,
        buffalo::LIST_UINT8 => list(r, 1)?,
        buffalo::LIST_UINT16 => list(r, 2)?,
        buffalo::LIST_UINT24 => list(r, 3)?,
        buffalo::LIST_UINT32 => list(r, 4)?,
        buffalo::LIST_ZONEINFO => {
            let zones: Option<Vec<Json>> = (0..length?)
                .map(|_| Some(json!({"zoneID": r.u8()?, "zoneStatus": r.u16()?})))
                .collect();
            Json::Array(zones?)
        }
        buffalo::LIST_THERMO_TRANSITIONS => thermo_transitions(r, payload)?,
        // the rest of the frame (herdsman `readBuffer(options.length ?? buffer.length)`)
        buffalo::USE_DATA_TYPE | buffalo::BUFFER => {
            json!(take_up_to(r, length.unwrap_or(usize::MAX)))
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn door_lock_notifications_use_herdsman_names() {
        // closuresDoorLock operationEventNotification: keypad (0), unlock (2), user 3, no PIN,
        // local time 0, no data
        let payload = [0x00, 0x02, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
        let (name, data) = decode_command(0x0101, true, 0x20, &payload).unwrap();
        assert_eq!(name, "operationEventNotification");
        assert_eq!(
            Json::Object(data),
            json!({"opereventsrc": 0, "opereventcode": 2, "userid": 3, "pin": [],
                   "zigbeelocaltime": 0, "data": ""})
        );
        // getPinCodeRsp: user 1, enabled, unrestricted, PIN "1234"
        let payload = [0x01, 0x00, 0x01, 0x00, 0x04, b'1', b'2', b'3', b'4'];
        let (name, data) = decode_command(0x0101, true, 0x06, &payload).unwrap();
        assert_eq!(name, "getPinCodeRsp");
        assert_eq!(
            Json::Object(data),
            json!({"userid": 1, "userstatus": 1, "usertype": 0, "pincodevalue": [49, 50, 51, 52]})
        );
    }

    #[test]
    fn a_frame_herdsman_cannot_parse_is_not_decoded() {
        // a fixed size parameter past the end (herdsman's buffer read throws): `raw`
        assert!(decode_command(0x0101, true, 0x20, &[0x00, 0x02, 0x03]).is_none());
        // unknown command
        assert!(decode_command(0x0101, true, 0x7f, &[]).is_none());
        // a short string is read as far as it goes
        let (_, data) =
            decode_command(0x0101, true, 0x06, &[0x01, 0x00, 0x01, 0x00, 0x04, b'1']).unwrap();
        assert_eq!(data["pincodevalue"], json!([49]));
    }

    #[test]
    fn ias_ace_commands_follow_their_conditions() {
        // ssIasAce arm (client to server): mode 3, code "12", zone 0
        let (name, data) =
            decode_command(0x0501, false, 0x00, &[0x03, 0x02, b'1', b'2', 0x00]).unwrap();
        assert_eq!(name, "arm");
        assert_eq!(
            Json::Object(data),
            json!({"armmode": 3, "code": "12", "zoneid": 0})
        );
        let (name, data) = decode_command(0x0501, false, 0x07, &[]).unwrap();
        assert_eq!((name, data.len()), ("getPanelStatus", 0));
    }

    #[test]
    fn thermostat_schedules_read_their_transitions() {
        // hvacThermostat getWeeklyScheduleRsp: 2 transitions on Monday, heat setpoints
        let payload = [
            0x02, 0x02, 0x01, 0x68, 0x01, 0xd0, 0x07, 0x38, 0x04, 0x08, 0x07,
        ];
        let (name, data) = decode_command(0x0201, true, 0x00, &payload).unwrap();
        assert_eq!(name, "getWeeklyScheduleRsp");
        assert_eq!(
            Json::Object(data),
            json!({"numoftrans": 2, "dayofweek": 2, "mode": 1, "transitions": [
                {"transitionTime": 360, "heatSetpoint": 2000},
                {"transitionTime": 1080, "heatSetpoint": 1800}]})
        );
    }

    #[test]
    fn non_values_are_nan() {
        // operationEventNotification with user 0xffff: herdsman's NaN
        let payload = [0x01, 0x01, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
        let (_, data) = decode_command(0x0101, true, 0x20, &payload).unwrap();
        assert_eq!(data["userid"], Json::Null);
    }

    #[test]
    fn optional_trailing_parameters_need_their_bytes() {
        // genLevelCtrl moveToLevel without and with optionsMask / optionsOverride
        let (_, data) = decode_command(0x0008, false, 0x00, &[0x80, 0x0a, 0x00]).unwrap();
        assert_eq!(Json::Object(data), json!({"level": 128, "transtime": 10}));
        let (_, data) =
            decode_command(0x0008, false, 0x00, &[0x80, 0x0a, 0x00, 0x01, 0x01]).unwrap();
        assert_eq!(
            Json::Object(data),
            json!({"level": 128, "transtime": 10, "optionsMask": 1, "optionsOverride": 1})
        );
    }
}
