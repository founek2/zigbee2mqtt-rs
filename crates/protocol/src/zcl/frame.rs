//! ZCL frame header and the global (profile wide) commands.

use anyhow::{Result, bail};
use serde_json::Value as Json;

use super::types::{parse_lumi_struct, read_value, write_typed, write_value};
use super::{Reader, dt};

pub mod cmd {
    pub const READ: u8 = 0x00;
    pub const READ_RSP: u8 = 0x01;
    pub const WRITE: u8 = 0x02;
    pub const WRITE_UNDIVIDED: u8 = 0x03;
    pub const WRITE_RSP: u8 = 0x04;
    pub const WRITE_NO_RSP: u8 = 0x05;
    pub const CONFIGURE_REPORTING: u8 = 0x06;
    pub const CONFIGURE_REPORTING_RSP: u8 = 0x07;
    pub const READ_REPORTING_CONFIG: u8 = 0x08;
    pub const READ_REPORTING_CONFIG_RSP: u8 = 0x09;
    pub const REPORT: u8 = 0x0a;
    pub const DEFAULT_RSP: u8 = 0x0b;
    pub const WRITE_STRUCTURED: u8 = 0x0f;
    pub const WRITE_STRUCTURED_RSP: u8 = 0x10;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header {
    /// `true` = cluster specific command, `false` = global (profile wide) command.
    pub cluster_specific: bool,
    /// Frame type 2 or 3, which ZCL reserves (encoded as 2; `cluster_specific` is false):
    /// herdsman can't parse such a frame and passes it on as a `raw` message (Livolo's reports).
    pub reserved_frame_type: bool,
    /// The frame control's reserved bits 5 to 7 (herdsman's `reservedBits`, 0 to 7): Livolo's
    /// frames set them.
    pub reserved_bits: u8,
    pub manufacturer_code: Option<u16>,
    /// `true` when the frame travels server -> client.
    pub server_to_client: bool,
    pub disable_default_response: bool,
    pub seq: u8,
    pub command: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub header: Header,
    pub payload: Vec<u8>,
}

impl Frame {
    pub fn parse(data: &[u8]) -> Result<Self> {
        let mut r = Reader::new(data);
        let Some(fc) = r.u8() else {
            bail!("empty ZCL frame")
        };
        let manufacturer_code = if fc & 0x04 != 0 {
            Some(
                r.u16()
                    .ok_or_else(|| anyhow::anyhow!("truncated ZCL header"))?,
            )
        } else {
            None
        };
        let (Some(seq), Some(command)) = (r.u8(), r.u8()) else {
            bail!("truncated ZCL header")
        };
        Ok(Self {
            header: Header {
                cluster_specific: fc & 0x03 == 0x01,
                reserved_frame_type: fc & 0x02 != 0,
                reserved_bits: fc >> 5,
                manufacturer_code,
                server_to_client: fc & 0x08 != 0,
                disable_default_response: fc & 0x10 != 0,
                seq,
                command,
            },
            payload: r.rest().to_vec(),
        })
    }

    pub fn encode(&self) -> Vec<u8> {
        let h = &self.header;
        let mut fc = u8::from(h.cluster_specific) | (u8::from(h.reserved_frame_type) << 1);
        if h.manufacturer_code.is_some() {
            fc |= 0x04;
        }
        if h.server_to_client {
            fc |= 0x08;
        }
        if h.disable_default_response {
            fc |= 0x10;
        }
        fc |= (h.reserved_bits & 0x07) << 5;
        let mut out = vec![fc];
        if let Some(code) = h.manufacturer_code {
            out.extend_from_slice(&code.to_le_bytes());
        }
        out.push(h.seq);
        out.push(h.command);
        out.extend_from_slice(&self.payload);
        out
    }

    /// A client -> server request frame.
    pub fn request(
        cluster_specific: bool,
        command: u8,
        seq: u8,
        manufacturer_code: Option<u16>,
        payload: Vec<u8>,
    ) -> Self {
        Self {
            header: Header {
                cluster_specific,
                reserved_frame_type: false,
                reserved_bits: 0,
                manufacturer_code,
                server_to_client: false,
                disable_default_response: true,
                seq,
                command,
            },
            payload,
        }
    }
}

/// `[attrId u16][type u8][value]...` as used by attribute reports.
pub fn parse_report(payload: &[u8]) -> Vec<(u16, Json)> {
    let mut r = Reader::new(payload);
    let mut out = vec![];
    while r.remaining() >= 3 {
        let (Some(id), Some(data_type)) = (r.u16(), r.u8()) else {
            break;
        };
        // [workaround] parse char str as Xiaomi struct for attribute 0xff01 (same as herdsman)
        if id == 0xff01 && data_type == dt::CHAR_STR {
            let Some(len) = r.u8() else { break };
            let Some(bytes) = r.take(len.into()) else {
                break;
            };
            out.push((id, Json::Object(parse_lumi_struct(bytes))));
            continue;
        }
        match read_value(&mut r, data_type) {
            Some(v) => out.push((id, v)),
            None => break,
        }
    }
    out
}

/// `[attrId u16][status u8]([type u8][value])?...` as used by read attributes responses.
pub fn parse_read_response(payload: &[u8]) -> Vec<(u16, Result<Json, u8>)> {
    let mut r = Reader::new(payload);
    let mut out = vec![];
    while r.remaining() >= 3 {
        let (Some(id), Some(status)) = (r.u16(), r.u8()) else {
            break;
        };
        if status != 0 {
            out.push((id, Err(status)));
            continue;
        }
        let Some(data_type) = r.u8() else { break };
        if id == 0xff01 && data_type == dt::CHAR_STR {
            let Some(len) = r.u8() else { break };
            let Some(bytes) = r.take(len.into()) else {
                break;
            };
            out.push((id, Ok(Json::Object(parse_lumi_struct(bytes)))));
            continue;
        }
        match read_value(&mut r, data_type) {
            Some(v) => out.push((id, Ok(v))),
            None => break,
        }
    }
    out
}

/// The records of a write attributes payload (`[attrId u16][type u8][value]...`), each with its
/// bytes: herdsman's pending queue drops the attributes a newer write sets again.
pub fn write_records(payload: &[u8]) -> Vec<(u16, &[u8])> {
    let mut r = Reader::new(payload);
    let mut out = vec![];
    while r.remaining() >= 3 {
        let start = r.position();
        let (Some(id), Some(data_type)) = (r.u16(), r.u8()) else {
            break;
        };
        if read_value(&mut r, data_type).is_none() {
            break;
        }
        out.push((id, &payload[start..r.position()]));
    }
    out
}

pub fn encode_read(attrs: &[u16]) -> Vec<u8> {
    attrs.iter().flat_map(|a| a.to_le_bytes()).collect()
}

pub fn encode_write(attrs: &[(u16, Option<u8>, Json)]) -> Result<Vec<u8>> {
    let mut out = vec![];
    for (id, data_type, value) in attrs {
        out.extend_from_slice(&id.to_le_bytes());
        write_typed(&mut out, *data_type, value)?;
    }
    Ok(out)
}

/// One attribute of a Read Attributes Response: its ID and, when supported, its data type
/// (`None`: herdsman's `undefined`, see [`write_typed`]) and value.
pub type ReadRecord = (u16, Option<(Option<u8>, Json)>);

/// The payload of a Read Attributes Response: per attribute its ID, then success with its data
/// type and value, or `UNSUPPORTED_ATTRIBUTE` without them.
pub fn encode_read_response(records: &[ReadRecord]) -> Result<Vec<u8>> {
    let mut out = vec![];
    for (id, value) in records {
        out.extend_from_slice(&id.to_le_bytes());
        match value {
            Some((data_type, v)) => {
                out.push(super::status::SUCCESS);
                write_typed(&mut out, *data_type, v)?;
            }
            None => out.push(super::status::UNSUPPORTED_ATTRIBUTE),
        }
    }
    Ok(out)
}

pub fn encode_configure_reporting(
    attr: u16,
    data_type: u8,
    min: u16,
    max: u16,
    change: &Json,
) -> Result<Vec<u8>> {
    let mut out = vec![0x00]; // direction: reported
    out.extend_from_slice(&attr.to_le_bytes());
    out.push(data_type);
    out.extend_from_slice(&min.to_le_bytes());
    out.extend_from_slice(&max.to_le_bytes());
    // Reportable change is only present for analog data types.
    if is_analog(data_type) {
        write_value(&mut out, data_type, change)?;
    }
    Ok(out)
}

/// Read Reporting Configuration: `(direction, attribute)` records.
pub fn encode_read_reporting_config(attrs: &[(u8, u16)]) -> Vec<u8> {
    attrs
        .iter()
        .flat_map(|(direction, attr)| {
            let [a, b] = attr.to_le_bytes();
            [*direction, a, b]
        })
        .collect()
}

/// A record of a Read Reporting Configuration response (zigbee-herdsman's field names).
#[derive(Debug, Clone, PartialEq)]
pub struct ReportingConfig {
    pub status: u8,
    pub direction: u8,
    pub attr_id: u16,
    pub data_type: Option<u8>,
    pub min: Option<u16>,
    pub max: Option<u16>,
    pub change: Option<Json>,
    pub timeout: Option<u16>,
}

pub fn parse_read_reporting_config_response(payload: &[u8]) -> Vec<ReportingConfig> {
    let mut r = Reader::new(payload);
    let mut out = vec![];
    while let (Some(status), Some(direction), Some(attr_id)) = (r.u8(), r.u8(), r.u16()) {
        let mut c = ReportingConfig {
            status,
            direction,
            attr_id,
            data_type: None,
            min: None,
            max: None,
            change: None,
            timeout: None,
        };
        if status == 0 {
            if direction == 0 {
                let Some(dt) = r.u8() else { break };
                c.data_type = Some(dt);
                c.min = r.u16();
                c.max = r.u16();
                if is_analog(dt) {
                    c.change = read_value(&mut r, dt);
                }
            } else {
                c.timeout = r.u16();
            }
        }
        out.push(c);
    }
    out
}

fn is_analog(data_type: u8) -> bool {
    matches!(data_type, 0x20..=0x2f | 0x38..=0x3a | 0xe0..=0xe2)
}

/// The responses made of status records: herdsman's `writeRsp` and `configReportRsp`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusRecords {
    /// Write Attributes Response: status, attribute
    Write,
    /// Configure Reporting Response: status, direction, attribute
    ConfigureReporting,
}

impl StatusRecords {
    /// The command of the response.
    pub fn command(self) -> u8 {
        match self {
            Self::Write => cmd::WRITE_RSP,
            Self::ConfigureReporting => cmd::CONFIGURE_REPORTING_RSP,
        }
    }

    fn record_len(self) -> usize {
        match self {
            Self::Write => 3,
            Self::ConfigureReporting => 4,
        }
    }

    /// The statuses of the response's records. herdsman's `parse`: a first status SUCCESS is
    /// the whole answer (the records of successful attributes are left out, and an all-success
    /// response is one SUCCESS without attribute), else every record is a failure.
    pub fn statuses(self, payload: &[u8]) -> Vec<u8> {
        match payload.first() {
            None => vec![],
            Some(0) => vec![0],
            Some(_) => (payload.chunks(self.record_len()))
                .map(|record| record[0])
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    #[test]
    fn read_reporting_config() {
        use super::*;
        assert_eq!(encode_read_reporting_config(&[(0, 0x0000)]), [0, 0, 0]);
        // onOff (bool, no change), currentLevel (uint8, change 1), unsupported attribute
        let payload = [
            0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x10, 0x0e, //
            0x00, 0x00, 0x00, 0x00, 0x20, 0x01, 0x00, 0x2c, 0x01, 0x01, //
            0x86, 0x00, 0x05, 0x00,
        ];
        let r = parse_read_reporting_config_response(&payload);
        assert_eq!(r.len(), 3);
        assert_eq!(
            (r[0].data_type, r[0].min, r[0].max, &r[0].change),
            (Some(0x10), Some(0), Some(3600), &None)
        );
        assert_eq!(
            (r[1].min, r[1].max, &r[1].change),
            (Some(1), Some(300), &Some(json!(1)))
        );
        assert_eq!((r[2].status, r[2].attr_id, r[2].min), (0x86, 5, None));
    }

    use super::*;

    #[test]
    fn frame_roundtrip_with_manufacturer_code() {
        let f = Frame::request(false, cmd::WRITE, 7, Some(0x115f), vec![1, 2, 3]);
        let bytes = f.encode();
        assert_eq!(bytes, vec![0x14, 0x5f, 0x11, 7, cmd::WRITE, 1, 2, 3]);
        assert_eq!(Frame::parse(&bytes).unwrap(), f);
    }

    #[test]
    fn reserved_frame_types_and_bits_round_trip() {
        // a Livolo report (frame type 2, reserved bits 3) and its write (global, reserved bits 3,
        // manufacturer specific, server to client, no default response)
        let report = [0x7a, 0xd1, 0xc7, 0x93, 0x03];
        let f = Frame::parse(&report).unwrap();
        assert!(f.header.reserved_frame_type && !f.header.cluster_specific);
        assert_eq!((f.header.reserved_bits, f.header.seq), (3, 0xd1));
        assert_eq!(f.encode(), report);
        let write = [0x7c, 0xd2, 0x1a, 0xe9, cmd::WRITE];
        let f = Frame::parse(&write).unwrap();
        assert!(!f.header.reserved_frame_type && f.header.server_to_client);
        assert_eq!(f.header.reserved_bits, 3);
        assert_eq!(f.encode(), write);
        let h = Frame::parse(&[0x03, 1, 2]).unwrap().header;
        assert!(h.reserved_frame_type && !h.cluster_specific);
    }

    #[test]
    fn parses_attribute_report() {
        // onOff = true, then a uint16 and a signed int16
        let payload = [
            0x00, 0x00, 0x10, 0x01, 0x21, 0x00, 0x21, 0x34, 0x12, 0x00, 0x00, 0x29, 0xfe, 0xff,
        ];
        let attrs = parse_report(&payload);
        assert_eq!(
            attrs,
            vec![(0, json!(1)), (0x21, json!(0x1234)), (0, json!(-2))]
        );
    }

    #[test]
    fn parses_read_response_with_failure() {
        let payload = [
            0x05, 0x00, 0x00, 0x42, 0x03, b'a', b'b', b'c', 0x06, 0x00, 0x86,
        ];
        let attrs = parse_read_response(&payload);
        assert_eq!(attrs, vec![(5, Ok(json!("abc"))), (6, Err(0x86))]);
    }

    #[test]
    fn xiaomi_ff01_in_report_is_struct() {
        let inner = [0x03, 0x28, 25u8];
        let mut payload = vec![0x01, 0xff, dt::CHAR_STR, u8::try_from(inner.len()).unwrap()];
        payload.extend_from_slice(&inner);
        let attrs = parse_report(&payload);
        assert_eq!(attrs[0].0, 0xff01);
        assert_eq!(attrs[0].1["3"], json!(25));
    }

    #[test]
    fn configure_reporting_encoding() {
        let p = encode_configure_reporting(0x0000, dt::BOOL, 0, 3600, &json!(0)).unwrap();
        assert_eq!(p, vec![0x00, 0x00, 0x00, dt::BOOL, 0x00, 0x00, 0x10, 0x0e]);
        let p = encode_configure_reporting(0x0021, dt::UINT8, 3600, 7200, &json!(2)).unwrap();
        assert_eq!(
            p,
            vec![0x00, 0x21, 0x00, dt::UINT8, 0x10, 0x0e, 0x20, 0x1c, 0x02]
        );
    }

    /// herdsman's writes of Livolo's made-up data types and of untyped numeric attributes: the
    /// bytes as they are; a read response with them.
    #[test]
    fn custom_data_types_are_written_as_they_are() {
        let bytes = json!([1, 0, 0, 0, 0, 0, 0, 0]);
        let p = encode_write(&[(1, Some(1), bytes.clone()), (4865, None, bytes.clone())]).unwrap();
        assert_eq!(
            p,
            [
                1, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0x01, 0x13, 0, 1, 0, 0, 0, 0, 0, 0, 0
            ]
        );
        let err = encode_write(&[(1, Some(0x88), json!(5))]).unwrap_err();
        assert_eq!(err.to_string(), "Write for '136' not available");
        let err = encode_write(&[(1, None, json!("a"))]).unwrap_err();
        assert_eq!(err.to_string(), "Write for 'undefined' not available");
        let p = encode_read_response(&[(8194, Some((Some(0x0e), json!(0)))), (5, None)]).unwrap();
        assert_eq!(p, [0x02, 0x20, 0, 0x0e, 0, 0, 0, 0, 0, 0, 0, 5, 0, 0x86]);
    }

    #[test]
    fn splits_write_records() {
        use super::*;
        let p = encode_write(&[
            (0x0000, Some(dt::UINT8), json!(5)),
            (0x0010, Some(dt::CHAR_STR), json!("ab")),
            (0x4001, Some(dt::UINT16), json!(300)),
        ])
        .unwrap();
        let records = write_records(&p);
        let ids: Vec<u16> = records.iter().map(|(id, _)| *id).collect();
        assert_eq!(ids, [0x0000, 0x0010, 0x4001]);
        assert_eq!(records[1].1, [0x10, 0x00, dt::CHAR_STR, 2, b'a', b'b']);
        assert_eq!(records.iter().map(|(_, b)| b.len()).sum::<usize>(), p.len());
    }

    /// herdsman's `writeRsp.parse` and `configReportRsp.parse`.
    #[test]
    fn status_records_as_herdsman_reads_them() {
        use super::StatusRecords::{ConfigureReporting, Write};
        let cases: [(StatusRecords, &[u8], &[u8]); 8] = [
            (Write, &[0x00], &[0x00]),
            (ConfigureReporting, &[0x00], &[0x00]),
            // a success record per attribute: the first SUCCESS is the answer
            (ConfigureReporting, &[0x00, 0x00, 0x03, 0x40], &[0x00]),
            (
                ConfigureReporting,
                &[0x00, 0x00, 0x05, 0x00, 0x00, 0x00, 0x06, 0x00],
                &[0x00],
            ),
            (Write, &[0x00, 0x03, 0x40, 0x00, 0x04, 0x40], &[0x00]),
            // failures: every record
            (Write, &[0x86, 0x03, 0x40, 0x87, 0x04, 0x40], &[0x86, 0x87]),
            (
                ConfigureReporting,
                &[0x86, 0x00, 0x03, 0x40, 0x8c, 0x00, 0x04, 0x40],
                &[0x86, 0x8c],
            ),
            // a failure without its attribute (herdsman can't parse it) stays a failure
            (ConfigureReporting, &[0x86], &[0x86]),
        ];
        for (kind, payload, statuses) in cases {
            assert_eq!(kind.statuses(payload), statuses, "{kind:?} {payload:02x?}");
        }
        assert_eq!(Write.command(), cmd::WRITE_RSP);
        assert_eq!(ConfigureReporting.command(), cmd::CONFIGURE_REPORTING_RSP);
    }
}
