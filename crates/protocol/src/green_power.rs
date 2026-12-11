//! Green Power (zigbee-herdsman `controller/greenPower.ts`, `zspec/consts.ts`): the endpoint,
//! profile and group of Green Power proxies and sinks, a device's IEEE address from its source
//! ID, the frames a sink sends (pairing, commissioning mode, response), and the security of
//! the frames a Green Power device sends (AES-CCM* with the device's key).

use aes::Aes128;
use aes::cipher::generic_array::GenericArray;
use aes::cipher::{BlockEncrypt, KeyInit};
use serde::Deserialize;
use serde_json::Value as Json;

use crate::types::Ieee;
use crate::zcl::specific::GpdFrame;
use crate::zcl::specific::green_power::response::{CommisioningMode, Pairing, Response};

/// `GP_ENDPOINT`
pub const ENDPOINT: u8 = 242;
/// `GP_PROFILE_ID`
pub const PROFILE: u16 = 0xa1e0;
/// `GP_GROUP_ID`: the group proxies send notifications to
pub const GROUP: u16 = 0x0b84;
/// The greenPower cluster
pub const CLUSTER: u16 = 0x0021;
/// greenPower `notification` (client to server)
pub const NOTIFICATION: u8 = 0x00;
/// greenPower `commissioningNotification` (client to server)
pub const COMMISSIONING_NOTIFICATION: u8 = 0x04;
/// zigbee-herdsman `INTEROPERABILITY_LINK_KEY` ("ZigBeeAlliance09")
const INTEROPERABILITY_LINK_KEY: [u8; 16] = *b"ZigBeeAlliance09";

/// GPD commands (Green Power spec A.4.1).
pub mod gpd_command {
    pub const COMMISSIONING: u8 = 0xe0;
    pub const DECOMMISSIONING: u8 = 0xe1;
    pub const SUCCESS: u8 = 0xe2;
    pub const CHANNEL_REQUEST: u8 = 0xe3;
    pub const APPLICATION_DESCRIPTION: u8 = 0xe4;
    pub const MANUFACTURER_ATTRIBUTE_REPORTING: u8 = 0xa1;
    pub const COMMISSIONING_REPLY: u8 = 0xf0;
    pub const CHANNEL_CONFIGURATION: u8 = 0xf3;
}

/// `sourceIdToIeeeAddress`: Green Power devices have no IEEE address, their source ID is
/// unique and static.
pub fn ieee_of(source_id: u32) -> Ieee {
    Ieee(u64::from(source_id))
}

/// herdsman `Number(device.ieeeAddr)` of a Green Power device: its source ID.
pub fn source_id_of(ieee: Ieee) -> Option<u32> {
    u32::try_from(ieee.0).ok()
}

/// `GPCommunicationMode`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommunicationMode {
    FullUnicast = 0,
    GroupcastToDgroupId = 1,
    GroupcastToPrecommissionedGroupId = 2,
    LightweightUnicast = 3,
}

/// `ZigbeeNWKGPSecurityLevel`
pub mod security_level {
    pub const NO: u8 = 0;
    pub const FULL: u8 = 2;
    pub const FULL_ENCRYPTION: u8 = 3;
}

/// `ZigbeeNWKGPSecurityKeyType`
pub mod security_key_type {
    pub const NO_KEY: u8 = 0;
    pub const PRECONFIGURED_INDIVIDUAL_GPD_KEY: u8 = 4;
}

/// The options of a pairing (`encodePairingOptions`, A.3.3.5.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PairingOptions {
    pub app_id: u8,
    pub add_sink: bool,
    pub remove_gpd: bool,
    pub communication_mode: CommunicationMode,
    pub gpd_fixed: bool,
    pub gpd_mac_seq_num_capabilities: bool,
    pub security_level: u8,
    pub security_key_type: u8,
    pub gpd_security_frame_counter_present: bool,
    pub gpd_security_key_present: bool,
    pub assigned_alias_present: bool,
    pub groupcast_radius_present: bool,
}

impl PairingOptions {
    /// `encodePairingOptions`: the 24 bit options.
    pub fn encode(&self) -> u32 {
        let bit = |b: bool, shift: u32| u32::from(b) << shift;
        (u32::from(self.app_id) & 0x7)
            | bit(self.add_sink, 3)
            | bit(self.remove_gpd, 4)
            | ((self.communication_mode as u32) << 5 & 0x60)
            | bit(self.gpd_fixed, 7)
            | bit(self.gpd_mac_seq_num_capabilities, 8)
            | (u32::from(self.security_level) << 9 & 0x600)
            | (u32::from(self.security_key_type) << 11 & 0x3800)
            | bit(self.gpd_security_frame_counter_present, 14)
            | bit(self.gpd_security_key_present, 15)
            | bit(self.assigned_alias_present, 16)
            | bit(self.groupcast_radius_present, 17)
    }
}

/// What a pairing carries besides its options.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PairingFields {
    pub source_id: u32,
    pub device_id: Option<u8>,
    pub frame_counter: Option<u32>,
    pub gpd_key: Option<[u8; 16]>,
}

/// greenPower `pairing` (herdsman `sendPairingCommand`): the sink is the coordinator
/// (`coordinator`) for the unicast modes, the Green Power group for the groupcast ones. Only the
/// parameters whose herdsman conditions hold on `options` are written.
pub fn pairing(options: u32, fields: PairingFields, coordinator: Ieee) -> Pairing {
    // `sinkIEEEAddr` / `sinkNwkAddr` / `sinkGroupID`: bits 4..6 (removeGpd and the mode)
    let sink = (options >> 4) & 0x7;
    let unicast_sink = matches!(sink, 0 | 6);
    let set = |mask: u32| options & mask == mask;
    Pairing {
        options,
        // application ID 0: addressed by source ID
        src_id: (options & 0x7 == 0).then_some(fields.source_id),
        sink_ieee_addr: unicast_sink.then_some(coordinator.0),
        sink_nwk_addr: unicast_sink.then_some(0x0000),
        sink_group_id: matches!(sink, 2 | 4).then_some(GROUP),
        device_id: fields.device_id.filter(|_| set(0x8)),
        frame_counter: fields.frame_counter.filter(|_| set(0x4000)),
        gpd_key: fields.gpd_key.filter(|_| set(0x8000)),
        ..Pairing::default()
    }
}

/// herdsman `Device.removeFromNetwork` of a Green Power device: a pairing removing it (options
/// 0x002550: remove, groupcast to the pre-commissioned group, full security, individual key).
pub fn remove_pairing(source_id: u32) -> Pairing {
    Pairing {
        options: 0x0000_2550,
        src_id: Some(source_id),
        ..Pairing::default()
    }
}

/// greenPower `commisioningMode` of herdsman's `permitJoin(time, networkAddress)`: enter
/// (`seconds` above 0) or exit commissioning, with the window, exit on the window's end, unicast
/// replies when one router opens.
pub fn commissioning_mode(seconds: u16, unicast: bool) -> CommisioningMode {
    // action | windowPresent | exitMode 0b10 | channelPresent 0 | unicastCommunication
    let options = u8::from(seconds > 0) | 0x2 | (0b10 << 2) | (u8::from(unicast) << 5);
    CommisioningMode {
        options,
        commisioning_window: Some(seconds),
        channel: None,
    }
}

/// greenPower `response` carrying a frame for the device through the proxy `temp_master`.
pub fn response(temp_master: u16, temp_master_tx: u8, source_id: u32, frame: GpdFrame) -> Response {
    let gpd_cmd = match &frame {
        GpdFrame::CommissioningReply { .. } => gpd_command::COMMISSIONING_REPLY,
        GpdFrame::ChannelConfiguration { .. } => gpd_command::CHANNEL_CONFIGURATION,
        GpdFrame::Other { command_id, .. } => *command_id,
        GpdFrame::None => 0,
    };
    Response {
        options: 0,
        temp_master,
        temp_master_tx,
        src_id: Some(source_id),
        gpd_cmd,
        gpd_payload: frame,
        ..Response::default()
    }
}

/// AES-128 in counter mode as CCM* encrypts (`aes128CcmStar`, Node's `aes-128-ccm` without its
/// tag): block `i` (from 1) of `data` is XORed with `AES(key, flags | nonce | i)`. The MIC is
/// neither computed nor checked, as in herdsman.
fn ccm_star_ctr(key: &[u8; 16], nonce: &[u8; 13], data: &[u8]) -> Vec<u8> {
    let cipher = Aes128::new(GenericArray::from_slice(key));
    let mut out = Vec::with_capacity(data.len());
    for (i, chunk) in data.chunks(16).enumerate() {
        let counter = u16::try_from(i + 1).unwrap_or(u16::MAX);
        let mut block = [0u8; 16];
        // flags: L - 1 = 1 (a two byte counter)
        block[0] = 0x01;
        block[1..14].copy_from_slice(nonce);
        block[14..].copy_from_slice(&counter.to_be_bytes());
        let mut stream = GenericArray::from(block);
        cipher.encrypt_block(&mut stream);
        out.extend(chunk.iter().zip(stream.iter()).map(|(d, k)| d ^ k));
    }
    out
}

/// The nonce of a Green Power device: its source ID twice, then `third`, then 0x05.
fn nonce(source_id: u32, third: u32) -> [u8; 13] {
    let mut nonce = [0u8; 13];
    nonce[0..4].copy_from_slice(&source_id.to_le_bytes());
    nonce[4..8].copy_from_slice(&source_id.to_le_bytes());
    nonce[8..12].copy_from_slice(&third.to_le_bytes());
    nonce[12] = 0x05;
    nonce
}

/// `encryptSecurityKey`: the device's key as the sink hands it to proxies (and uses to decrypt):
/// encrypted with the interoperability link key, the source ID as nonce.
pub fn encrypt_security_key(source_id: u32, key: &[u8; 16]) -> [u8; 16] {
    let encrypted = ccm_star_ctr(
        &INTEROPERABILITY_LINK_KEY,
        &nonce(source_id, source_id),
        key,
    );
    let mut out = [0u8; 16];
    out.copy_from_slice(&encrypted);
    out
}

/// `decryptPayload`: a frame's payload decrypted with the key from [`encrypt_security_key`].
pub fn decrypt_payload(
    source_id: u32,
    frame_counter: u32,
    key: &[u8; 16],
    payload: &[u8],
) -> Vec<u8> {
    ccm_star_ctr(key, &nonce(source_id, frame_counter), payload)
}

/// The fields of a decoded greenPower `notification` / `commissioningNotification` the sink
/// reads (herdsman's `frame.payload`); `command_id` is absent for the cluster's other commands.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Notification {
    #[serde(default)]
    pub options: u16,
    #[serde(default, rename = "srcID")]
    pub src_id: Option<u32>,
    #[serde(default, rename = "frameCounter")]
    pub frame_counter: Option<u32>,
    #[serde(default, rename = "commandID")]
    pub command_id: Option<u8>,
    #[serde(default, rename = "commandFrame")]
    pub command_frame: Option<Json>,
    #[serde(default, rename = "gppNwkAddr")]
    pub gpp_nwk_addr: Option<u16>,
    #[serde(default, rename = "gppGpdLink")]
    pub gpp_gpd_link: Option<u8>,
}

/// The 0xe0 commissioning frame of a device (the fields the sink uses).
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Commissioning {
    #[serde(rename = "deviceID")]
    pub device_id: u8,
    #[serde(default)]
    pub options: u8,
    #[serde(default, rename = "securityKey")]
    pub security_key: Vec<u8>,
    #[serde(default, rename = "outgoingCounter")]
    pub outgoing_counter: u32,
}

impl Commissioning {
    /// The device's key, 16 bytes (zeros where a short frame left some out).
    pub fn key(&self) -> [u8; 16] {
        let mut key = [0u8; 16];
        for (k, b) in key.iter_mut().zip(&self.security_key) {
            *k = *b;
        }
        key
    }
}

/// The 0xe3 channel request frame.
#[derive(Clone, Copy, Debug, Default, Deserialize)]
pub struct ChannelRequest {
    #[serde(default, rename = "nextChannel")]
    pub next_channel: u8,
}

/// The 15 bytes of a notification before the GPD command payload: ZCL header (3), options (2),
/// source ID (4), frame counter (4), command ID, payload size.
const HEADER: usize = 15;

impl Notification {
    pub fn commission(&self) -> Option<Commissioning> {
        serde_json::from_value(self.command_frame.clone()?).ok()
    }

    pub fn channel_request(&self) -> Option<ChannelRequest> {
        serde_json::from_value(self.command_frame.clone()?).ok()
    }

    /// Whether herdsman decrypts the frame (`processCommand`): full encryption, and for a
    /// commissioning notification only when the proxy's security processing failed.
    pub fn is_encrypted(&self, commissioning: bool) -> bool {
        let options = self.options;
        let level = if commissioning {
            (options >> 4) & 0x3
        } else {
            (options >> 6) & 0x3
        };
        u8::try_from(level).ok() == Some(security_level::FULL_ENCRYPTION)
            && (!commissioning || (options >> 9) & 0x1 == 1)
    }

    /// herdsman's decryption in `processCommand`: the ZCL frame `data` with its GPD command
    /// (`commandID` and payload) decrypted with the device's `key`, the payload size and
    /// command ID replaced, and the options marking it unsecured, ready to be parsed again.
    /// `None` without a source ID or frame counter, or for a frame shorter than its header.
    pub fn decrypted(&self, data: &[u8], commissioning: bool, key: &[u8; 16]) -> Option<Vec<u8>> {
        let (source_id, counter) = (self.src_id?, self.frame_counter?);
        let options = self.options;
        let (mic_bit, gpp_bit) = if commissioning {
            (0x200, 0x800)
        } else {
            (0, 0x4000)
        };
        let mut end = data.len();
        if options & gpp_bit != 0 {
            end = end.checked_sub(3)?;
        }
        if mic_bit != 0 && options & mic_bit != 0 {
            end = end.checked_sub(4)?;
        }
        let encrypted = data.get(HEADER..end)?;
        // the command ID is encrypted with the payload; 4 bytes stand in for the MIC
        let mut payload = vec![self.command_id?];
        payload.extend_from_slice(encrypted);
        payload.extend_from_slice(&[0; 4]);
        let hashed = encrypt_security_key(source_id, key);
        let mut decrypted = decrypt_payload(source_id, counter, &hashed, &payload);
        decrypted.truncate(payload.len() - 4);
        let mut frame = data[..HEADER].to_vec();
        // security level `No` (and security processing not failed)
        let options = if commissioning {
            options & !0x30 & !0x200
        } else {
            options & !0xc0
        };
        frame[3..5].copy_from_slice(&options.to_le_bytes());
        frame[HEADER - 2] = decrypted[0];
        frame[HEADER - 1] = u8::try_from(decrypted.len() - 1).ok()?;
        frame.extend_from_slice(&decrypted[1..]);
        frame.extend_from_slice(&data[end..]);
        Some(frame)
    }
}

#[cfg(test)]
mod tests;
