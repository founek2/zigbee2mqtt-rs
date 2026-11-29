//! EZSP commands rsezsp does not provide, EZSP ids it does not name, and small NCP helpers.

use std::time::Duration;

use anyhow::{Result, anyhow, bail};
use rsezsp::ezsp::callback::Callback;
use rsezsp::ezsp::{EzspDecode, EzspEncode, Reader, Writer};
use rsezsp::transport::Transport;
use rsezsp::types::security::{SecurityKey, SecurityKeyType};
use rsezsp::{Command, EzspError, FrameId, Ncp, SlStatus};

use crate::types::Ieee;

const NETWORK_TIMEOUT: Duration = Duration::from_secs(10);

// EZSP ids not (yet) named by rsezsp, values from zigbee-herdsman / UG100.
pub(super) mod id {
    pub const CONFIG_SUPPORTED_NETWORKS: u8 = 0x2d;
    pub const CONFIG_TRANSIENT_KEY_TIMEOUT_S: u8 = 0x36;
    pub const DECISION_CHECK_BINDING_MODIFICATIONS: u8 = 0x12;
    pub const DECISION_MESSAGE_TAG_ONLY_IN_CALLBACK: u8 = 0x40;
    pub const VALUE_STACK_TOKEN_WRITING: u8 = 7;
    pub const VALUE_EXTENDED_SECURITY_BITMASK: u8 = 10;
    pub const VALUE_CCA_THRESHOLD: u8 = 21;
    pub const VALUE_NWK_FRAME_COUNTER: u8 = 35;
    pub const VALUE_TRANSIENT_DEVICE_TIMEOUT: u8 = 67;
    pub const EXT_SECURITY_JOINER_GLOBAL_LINK_KEY: u16 = 0x0010;
    pub const EXT_SECURITY_NWK_LEAVE_REQUEST_NOT_ALLOWED: u16 = 0x0100;
    pub const CONCENTRATOR_HIGH_RAM: u16 = 0xfff9;
    pub const SOURCE_ROUTE_DISCOVERY_RESCHEDULE: u8 = 2;
    /// EmberStatus (EZSP < 14) and sl_status_t (EZSP >= 14, herdsman `SLStatus`) values.
    pub const NETWORK_UP: [u32; 2] = [0x90, 0x15];
    pub const NETWORK_DOWN: [u32; 2] = [0x91, 0x16];
    pub const NOT_JOINED: [u32; 2] = [0x93, 0x17];
}

/// Response consisting of a single status (EmberStatus below EZSP 14, sl_status_t from 14).
#[derive(Debug)]
pub struct StatusResponse {
    pub status: SlStatus,
}

impl EzspDecode for StatusResponse {
    fn decode(input: &mut Reader<'_>) -> Result<Self, EzspError> {
        Ok(Self {
            status: SlStatus::decode(input)?,
        })
    }
}

/// `leaveNetwork` (0x0020); EZSP 14 added an options byte.
pub(super) struct LeaveNetwork;
impl EzspEncode for LeaveNetwork {
    fn encode(&self, out: &mut Writer) -> Result<(), EzspError> {
        if out.version().has_wide_status() {
            out.u8(0);
        }
        Ok(())
    }
}
impl Command for LeaveNetwork {
    type Response = StatusResponse;
    const ID: FrameId = FrameId(0x0020);
}

/// `setManufacturerCode` (0x0015).
///
/// rsezsp 0.1.1 expects an empty response (confirmed on EZSP 13), but EmberZNet 8.0.2 (EZSP 14)
/// answers with a 4 byte `sl_status_t`. zigbee-herdsman does not read the response at all, so
/// any status is only kept for a debug log.
pub(super) struct SetManufacturerCode {
    pub(super) code: u16,
}
impl EzspEncode for SetManufacturerCode {
    fn encode(&self, out: &mut Writer) -> Result<(), EzspError> {
        out.u16(self.code);
        Ok(())
    }
}
impl Command for SetManufacturerCode {
    type Response = OptionalStatusResponse;
    const ID: FrameId = FrameId(0x0015);
}

/// A response that is empty or a status (whatever the NCP sends; extra bytes are dropped).
#[derive(Debug)]
pub struct OptionalStatusResponse {
    pub status: Option<SlStatus>,
}
impl EzspDecode for OptionalStatusResponse {
    fn decode(input: &mut Reader<'_>) -> Result<Self, EzspError> {
        let status = if input.is_empty() {
            None
        } else {
            SlStatus::decode(input).ok()
        };
        input.take_rest();
        Ok(Self { status })
    }
}

/// `exportKey` (0x0114) for one of the security manager's core keys (network key, TC link key).
///
/// rsezsp 0.1.1 encodes `sl_zb_sec_man_context_t.derived_type` in one byte (a 17 byte context);
/// EmberZNet and zigbee-herdsman use two (18 bytes: core key type, key index, derived type u16,
/// EUI64, multi-network index, flags, PSA key algorithm permission u32).
pub(super) struct ExportKey {
    pub(super) key_type: SecurityKeyType,
}
impl EzspEncode for ExportKey {
    fn encode(&self, out: &mut Writer) -> Result<(), EzspError> {
        out.u8(self.key_type.0);
        out.u8(0); // key index
        out.u16(0); // derived type: none
        out.bytes(&[0; 8]); // EUI64
        out.u8(0); // multi-network index
        out.u8(0); // flags
        out.u32(0); // PSA key algorithm permission
        Ok(())
    }
}
impl Command for ExportKey {
    type Response = ExportKeyResponse;
    const ID: FrameId = FrameId(0x0114);
}

/// `exportKey` response like zigbee-herdsman `ezspExportKey`: key then status below EZSP 14,
/// status, key and the echoed 18 byte context from 14 on (rsezsp 0.1.1 always reads key first,
/// which takes the status and the first 12 key bytes as the key on EZSP 14).
pub(super) struct ExportKeyResponse {
    pub(super) status: SlStatus,
    pub(super) key: SecurityKey,
}
impl EzspDecode for ExportKeyResponse {
    fn decode(input: &mut Reader<'_>) -> Result<Self, EzspError> {
        if input.version().has_wide_status() {
            let status = SlStatus(input.u32()?);
            let key = SecurityKey::decode(input)?;
            input.take(18)?; // sl_zb_sec_man_context_t (IN/OUT)
            Ok(Self { status, key })
        } else {
            let key = SecurityKey::decode(input)?;
            Ok(Self {
                status: SlStatus(input.u32()?),
                key,
            })
        }
    }
}

/// `clearTransientLinkKeys` (0x006B): no response parameters in herdsman, which does not read
/// any; EZSP 14 firmware may answer with a status like `setManufacturerCode`.
pub(super) struct ClearTransientLinkKeys;
impl EzspEncode for ClearTransientLinkKeys {
    fn encode(&self, _out: &mut Writer) -> Result<(), EzspError> {
        Ok(())
    }
}
impl Command for ClearTransientLinkKeys {
    type Response = OptionalStatusResponse;
    const ID: FrameId = FrameId(0x006b);
}

/// `setValue` (0x00AB)
pub(super) struct SetValue {
    pub(super) id: u8,
    pub(super) value: Vec<u8>,
}
impl EzspEncode for SetValue {
    fn encode(&self, out: &mut Writer) -> Result<(), EzspError> {
        out.u8(self.id);
        out.length_prefixed(&self.value)
    }
}
impl Command for SetValue {
    type Response = StatusResponse;
    const ID: FrameId = FrameId(0x00ab);
}

/// `clearKeyTable` (0x00B1)
pub(super) struct ClearKeyTable;
impl EzspEncode for ClearKeyTable {
    fn encode(&self, _out: &mut Writer) -> Result<(), EzspError> {
        Ok(())
    }
}
impl Command for ClearKeyTable {
    type Response = StatusResponse;
    const ID: FrameId = FrameId(0x00b1);
}

/// `setConcentrator` (0x0010)
pub(super) struct SetConcentrator {
    pub(super) concentrator_type: u16,
    pub(super) min_time: u16,
    pub(super) max_time: u16,
    pub(super) route_error_threshold: u8,
    pub(super) delivery_failure_threshold: u8,
    pub(super) max_hops: u8,
}
impl EzspEncode for SetConcentrator {
    fn encode(&self, out: &mut Writer) -> Result<(), EzspError> {
        out.u8(1); // on
        out.u16(self.concentrator_type);
        out.u16(self.min_time);
        out.u16(self.max_time);
        out.u8(self.route_error_threshold);
        out.u8(self.delivery_failure_threshold);
        out.u8(self.max_hops);
        Ok(())
    }
}
impl Command for SetConcentrator {
    type Response = StatusResponse;
    const ID: FrameId = FrameId(0x0010);
}

/// `setSourceRouteDiscoveryMode` (0x005A), returns the time until the next MTORR in ms.
pub(super) struct SetSourceRouteDiscoveryMode(pub(super) u8);
pub struct RemainingTime(pub u32);
impl EzspDecode for RemainingTime {
    fn decode(input: &mut Reader<'_>) -> Result<Self, EzspError> {
        Ok(Self(input.u32()?))
    }
}
impl EzspEncode for SetSourceRouteDiscoveryMode {
    fn encode(&self, out: &mut Writer) -> Result<(), EzspError> {
        out.u8(self.0);
        Ok(())
    }
}
impl Command for SetSourceRouteDiscoveryMode {
    type Response = RemainingTime;
    const ID: FrameId = FrameId(0x005a);
}

// --- helpers ------------------------------------------------------------------------------------

pub(super) fn check(status: SlStatus, what: &str) -> Result<()> {
    if status.is_ok() {
        Ok(())
    } else {
        bail!("{what} failed with {status}")
    }
}

pub(super) fn is(status: SlStatus, values: [u32; 2]) -> bool {
    values.contains(&status.0)
}

pub(super) async fn cmd<T: Transport, C: Command>(
    ncp: &mut Ncp<T>,
    command: C,
    what: &str,
) -> Result<C::Response> {
    ncp.command(command)
        .await
        .map_err(|e| anyhow!("{what}: {e}"))
}

pub(super) async fn set_value<T: Transport>(
    ncp: &mut Ncp<T>,
    id: u8,
    value: Vec<u8>,
    what: &str,
) -> Result<()> {
    check(cmd(ncp, SetValue { id, value }, what).await?.status, what)
}

/// herdsman `emberSetEzspValue`: the status is only logged (EZSP v13 firmware rejects some values,
/// e.g. `STACK_TOKEN_WRITING` with EzspStatus 0x70 on EmberZNet 7.4.1).
pub(super) async fn try_set_value<T: Transport>(
    ncp: &mut Ncp<T>,
    id: u8,
    value: Vec<u8>,
    what: &str,
) -> Result<()> {
    let status = cmd(ncp, SetValue { id, value }, what).await?.status;
    if !status.is_ok() {
        tracing::debug!("{what}: status {status}");
    }
    Ok(())
}

/// Polls callbacks until `wanted` stack status arrives; other callbacks are kept for later.
pub(super) async fn wait_stack_status<T: Transport>(
    ncp: &mut Ncp<T>,
    wanted: [u32; 2],
    pending: &mut Vec<Callback>,
    what: &str,
) -> Result<()> {
    let deadline = tokio::time::Instant::now() + NETWORK_TIMEOUT;
    while tokio::time::Instant::now() < deadline {
        for cb in ncp
            .poll(Duration::from_millis(250))
            .await
            .map_err(|e| anyhow!("{what}: {e}"))?
        {
            match cb {
                Callback::StackStatus { status } if is(status, wanted) => return Ok(()),
                Callback::StackStatus { status } => {
                    tracing::debug!("{what}: stack status {status}");
                }
                other => pending.push(other),
            }
        }
    }
    bail!("{what}: timeout waiting for stack status")
}

/// An IEEE address / extended PAN id in wire (little endian) byte order as `0x...`.
pub(super) fn wire_to_hex(wire: [u8; 8]) -> String {
    Ieee(u64::from_le_bytes(wire)).to_string()
}

#[cfg(test)]
mod tests {
    use rsezsp::ProtocolVersion;

    use super::*;

    fn encode<C: EzspEncode>(c: &C, version: u8) -> Vec<u8> {
        let mut w = Writer::new(ProtocolVersion::new(version));
        c.encode(&mut w).unwrap();
        w.into_vec()
    }

    /// Byte layouts as written by zigbee-herdsman's `ezsp.ts`.
    #[test]
    fn custom_command_encodings_match_herdsman() {
        assert_eq!(encode(&LeaveNetwork, 13), Vec::<u8>::new());
        assert_eq!(encode(&LeaveNetwork, 14), vec![0x00]);
        assert_eq!(
            encode(
                &SetValue {
                    id: id::VALUE_NWK_FRAME_COUNTER,
                    value: 0x01020304u32.to_le_bytes().to_vec()
                },
                13
            ),
            vec![35, 4, 4, 3, 2, 1]
        );
        let c = SetConcentrator {
            concentrator_type: 0xfff9,
            min_time: 5,
            max_time: 60,
            route_error_threshold: 3,
            delivery_failure_threshold: 1,
            max_hops: 0,
        };
        assert_eq!(encode(&c, 13), vec![1, 0xf9, 0xff, 5, 0, 60, 0, 3, 1, 0]);
        let mut export = vec![SecurityKeyType::TC_LINK.0];
        export.extend_from_slice(&[0; 17]);
        assert_eq!(
            encode(
                &ExportKey {
                    key_type: SecurityKeyType::TC_LINK
                },
                13
            ),
            export,
            "18 byte sl_zb_sec_man_context_t"
        );
    }

    #[test]
    fn status_width_follows_version() {
        let r =
            StatusResponse::decode(&mut Reader::new(&[0x93], ProtocolVersion::new(13))).unwrap();
        assert!(is(r.status, id::NOT_JOINED));
        let r =
            StatusResponse::decode(&mut Reader::new(&[0x17, 0, 0, 0], ProtocolVersion::new(14)))
                .unwrap();
        assert!(is(r.status, id::NOT_JOINED));
    }

    #[test]
    fn set_manufacturer_code_accepts_any_response() {
        assert_eq!(
            encode(&SetManufacturerCode { code: 0x1049 }, 14),
            vec![0x49, 0x10]
        );
        let decode = |b: &[u8], v| {
            let mut r = Reader::new(b, ProtocolVersion::new(v));
            let s = OptionalStatusResponse::decode(&mut r).unwrap().status;
            assert!(r.is_empty());
            s
        };
        assert_eq!(decode(&[], 13), None);
        assert_eq!(decode(&[0, 0, 0, 0], 14), Some(SlStatus::OK));
        assert_eq!(decode(&[0, 0, 0, 0, 7], 14), Some(SlStatus::OK));
    }

    /// Layouts of zigbee-herdsman `ezspExportKey`.
    #[test]
    fn export_key_response_follows_version() {
        let key: Vec<u8> = (1..=16).collect();
        let mut v13 = key.clone();
        v13.extend_from_slice(&[0, 0, 0, 0]);
        let mut r = Reader::new(&v13, ProtocolVersion::new(13));
        let d = ExportKeyResponse::decode(&mut r).unwrap();
        assert!(r.is_empty() && d.status.is_ok());
        assert_eq!(d.key.expose().as_slice(), key.as_slice());

        let mut v14 = vec![0, 0, 0, 0];
        v14.extend_from_slice(&key);
        v14.extend_from_slice(&[4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        let mut r = Reader::new(&v14, ProtocolVersion::new(14));
        let d = ExportKeyResponse::decode(&mut r).unwrap();
        assert!(r.is_empty() && d.status.is_ok());
        assert_eq!(d.key.expose().as_slice(), key.as_slice());
    }
}
