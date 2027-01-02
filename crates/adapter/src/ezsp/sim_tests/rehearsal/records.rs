//! EZSP 14 guarded resume, reached only on the in-memory test transport.
//! Layout: SiliconLabs/simplicity_sdk v2024.6.2 protocol/zigbee/stack/config/token-stack.h.
//! Wire framing: zigbee-herdsman 10.0.4 ezspGetTokenData. Hardware unverified.
use super::Guard;
use crate::backup::{CoordinatorBackup, StackBackup, channels_from_mask};
use crate::ezsp::commands::{check, cmd, export_key};
use anyhow::{Result, ensure};
use rsezsp::ezsp::command::{GetEui64, GetNetworkKeyInfo};
use rsezsp::ezsp::version::ProtocolVersion;
use rsezsp::ezsp::{Command, EzspDecode, EzspEncode, EzspError, FrameId, Reader, Writer};
use rsezsp::transport::Transport;
use rsezsp::types::security::{SecurityKeyType, SecurityManContext, SecurityManFlags};
use rsezsp::{Ncp, SlStatus};

// No generic token interface. Never read key storage as a raw token.
#[repr(u32)]
#[derive(Clone, Copy)]
enum Record {
    Node = 0x1ee64,
    Management = 0x1e125,
}

struct RecordResponse {
    status: SlStatus,
    bytes: Vec<u8>,
}

impl EzspEncode for Record {
    fn encode(&self, out: &mut Writer) -> Result<(), EzspError> {
        out.u32(*self as u32);
        out.u32(0);
        Ok(())
    }
}
impl EzspDecode for RecordResponse {
    fn decode(input: &mut Reader<'_>) -> Result<Self, EzspError> {
        let status = SlStatus::decode(input)?;
        let size = input.u32()? as usize;
        // Reader::take checks the actual frame length before allocation.
        Ok(Self {
            status,
            bytes: input.take(size)?.to_vec(),
        })
    }
}
impl Command for Record {
    const ID: FrameId = FrameId(0x0102);
    type Response = RecordResponse;
    fn is_available(v: ProtocolVersion) -> bool {
        v.raw() == 14
    }
}

async fn read<T: Transport, const N: usize>(ncp: &mut Ncp<T>, r: Record) -> Result<[u8; N]> {
    let response = cmd(ncp, r, "read saved Ember network").await?;
    check(response.status, "read saved Ember network")?;
    response
        .bytes
        .try_into()
        .map_err(|_| anyhow::anyhow!("unrecognized Ember token length"))
}

// zigbee-herdsman 10.0.4 ezspCheckKeyContext. Ask only whether an indexed
// application key is present. No application key bytes cross the transport.
struct CheckAppKey(u8);
struct KeyStatus(SlStatus);

impl EzspEncode for CheckAppKey {
    fn encode(&self, out: &mut Writer) -> Result<(), EzspError> {
        SecurityManContext {
            core_key_type: SecurityKeyType(4), // APP_LINK
            key_index: self.0,
            flags: SecurityManFlags::KEY_INDEX_IS_VALID,
            ..SecurityManContext::network_key()
        }
        .encode(out)
    }
}
impl EzspDecode for KeyStatus {
    fn decode(input: &mut Reader<'_>) -> Result<Self, EzspError> {
        Ok(Self(SlStatus::decode(input)?))
    }
}
impl Command for CheckAppKey {
    const ID: FrameId = FrameId(0x0110);
    type Response = KeyStatus;
    fn is_available(v: ProtocolVersion) -> bool {
        v.raw() == 14
    }
}

fn require_vacant(status: SlStatus) -> Result<()> {
    const NOT_FOUND: SlStatus = SlStatus(0x002d);
    ensure!(
        status == NOT_FOUND,
        "Ember application key present or slot unverifiable"
    );
    Ok(())
}

// The current Ember backup reader has no application key coverage. Do not
// treat an empty backup as proof that the radio also has an empty table.
pub(super) async fn check_key_table<T: Transport>(ncp: &mut Ncp<T>) -> Result<u16> {
    let table = cmd(
        ncp,
        rsezsp::ezsp::command::GetConfigurationValue {
            config_id: rsezsp::types::network::ConfigId::KEY_TABLE_SIZE,
        },
        "read key table size",
    )
    .await?;
    check(table.status, "read key table size")?;
    ensure!(
        (1..=255).contains(&table.value),
        "unverifiable Ember key table size"
    );
    for index in 0..u8::try_from(table.value)? {
        let response = cmd(ncp, CheckAppKey(index), "check application key slot").await?;
        require_vacant(response.0)?;
    }
    Ok(table.value)
}

fn verify_build(info: &[u8]) -> Result<()> {
    // EZSP VERSION_INFO packs a little-endian build, four version bytes and release type.
    let [lo, hi, 8, 0, 2, 0, 0xaa] = info else {
        anyhow::bail!("expected EmberZNet 8.0.2 GA");
    };
    ensure!(
        u16::from_le_bytes([*lo, *hi]) == 397,
        "unexpected Ember build"
    );
    Ok(())
}

pub(super) async fn preflight<T: Transport>(ncp: &mut Ncp<T>, pin: &Guard) -> Result<(u32, u16)> {
    ensure!(ncp.version().raw() == 14, "expected EZSP 14");
    let ieee = cmd(ncp, GetEui64, "read coordinator").await?.eui64;
    ensure!(ieee.raw() == pin.ieee, "unexpected Ember coordinator");
    ensure!(
        ncp.stack_version() >> 4 == 0x802,
        "expected EmberZNet 8.0.2"
    );
    let version = cmd(
        ncp,
        rsezsp::ezsp::command::GetValue {
            value_id: rsezsp::types::network::ValueId::VERSION_INFO,
        },
        "read Ember firmware build",
    )
    .await?;
    check(version.status, "read Ember firmware build")?;
    verify_build(&version.value)?;
    let node: [u8; 16] = read(ncp, Record::Node).await?;
    let [a, b, c, d, m0, m1, update]: [u8; 7] = read(ncp, Record::Management).await?;
    ensure!(
        node[4..8] == [2, 1, 0, 0] && [m0, m1] == [0, 0],
        "expected Zigbee PRO coordinator and local network manager"
    );
    let security = cmd(
        ncp,
        rsezsp::ezsp::command::GetConfigurationValue {
            config_id: rsezsp::types::network::ConfigId::SECURITY_LEVEL,
        },
        "read security level",
    )
    .await?;
    check(security.status, "read security level")?;
    ensure!(security.value == 5, "unexpected security level");
    let key = cmd(ncp, GetNetworkKeyInfo, "read key status").await?;
    check(key.status, "read key status")?;
    ensure!(
        key.network_key_set && !key.alternate_network_key_set,
        "missing or rotating network key"
    );
    ensure!(
        key.network_key_frame_counter < u32::MAX - 4096,
        "insufficient counter headroom"
    );
    let mask = u32::from_le_bytes([a, b, c, d]);
    ensure!(mask & !0x07ff_f800 == 0, "invalid saved channel mask");
    let tc = export_key(ncp, SecurityKeyType::TC_LINK, "read trust center key").await?;
    let mut extended_pan_id = [0; 8];
    extended_pan_id.copy_from_slice(&node[8..]);
    let snapshot = CoordinatorBackup {
        coordinator_ieee: ieee.to_wire(),
        pan_id: u16::from_le_bytes([node[0], node[1]]),
        extended_pan_id,
        channel: node[3],
        channel_mask: channels_from_mask(mask),
        nwk_update_id: update,
        network_key: crate::ezsp::startup::export_network_key(ncp).await?,
        network_key_sequence: key.network_key_sequence_number,
        network_key_frame_counter: key.network_key_frame_counter,
        security_level: 5,
        stack: StackBackup::Ezsp {
            version: 14,
            hashed_tclk: *tc.key.expose(),
        },
        // This build cannot attest a populated link-key table.
        devices: Vec::new(),
    };
    pin.verify_ember(&snapshot)?;
    Ok((key.network_key_frame_counter, check_key_table(ncp).await?))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_an_explicit_empty_key_slot_is_accepted() {
        for status in [
            SlStatus::OK,
            SlStatus::NOT_SUPPORTED,
            SlStatus::FAIL,
            SlStatus::INVALID_STATE,
            SlStatus(0xffff),
        ] {
            assert!(require_vacant(status).is_err());
        }
        assert!(require_vacant(SlStatus(0x002d)).is_ok());
    }

    #[test]
    fn requires_exact_ga_build() {
        let expected = [0x8d, 1, 8, 0, 2, 0, 0xaa];
        assert!(verify_build(&expected).is_ok());
        assert!(verify_build(&expected[..6]).is_err());
        for i in 0..7 {
            let mut wrong = expected;
            wrong[i] ^= 1;
            assert!(verify_build(&wrong).is_err());
        }
    }

    #[test]
    fn malformed_record_lengths_are_rejected() {
        for bytes in [
            vec![],
            vec![0; 7],
            vec![0, 0, 0, 0, 16, 0, 0, 0, 1],
            vec![0, 0, 0, 0, 255, 255, 255, 255],
        ] {
            assert!(
                RecordResponse::decode(&mut Reader::new(&bytes, ProtocolVersion::new(14))).is_err()
            );
        }
    }
}
