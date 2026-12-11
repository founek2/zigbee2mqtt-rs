//! The Green Power callback: `gpepIncomingMessageHandler` and `EmberGpAddress`.

use super::Callback;
use crate::ezsp::codec::{EzspDecode, Reader};
use crate::ezsp::error::EzspError;
use crate::ezsp::version::ProtocolVersion;
use crate::types::network::Eui64;

impl Callback {
    /// `GPEP_INCOMING_MESSAGE_HANDLER`.
    pub(super) fn decode_gpep(
        input: &mut Reader<'_>,
        version: ProtocolVersion,
    ) -> Result<Self, EzspError> {
        let status = input.u8()?;
        let gpd_link = input.u8()?;
        let sequence_number = input.u8()?;
        let address = GpAddress::decode(input)?;
        let security_level = input.u8()?;
        let key_type = input.u8()?;
        let auto_commissioning = input.u8()? != 0;
        let bidirectional_info = input.u8()?;
        let frame_counter = input.u32()?;
        let command_id = input.u8()?;
        let mic = input.u32()?;
        let proxy_table_index = input.u8()?;
        let payload = input.length_prefixed()?.to_vec();
        let last_hop_lqi = if version.has_gp_packet_info() {
            // sender, sender EUI64, binding index, address index, then the LQI
            input.take(2 + 8 + 1 + 1)?;
            input.u8()?
        } else {
            gpd_link
        };
        Ok(Self::GpepIncomingMessage {
            status,
            gpd_link,
            sequence_number,
            address,
            security_level,
            key_type,
            auto_commissioning,
            bidirectional_info,
            frame_counter,
            command_id,
            mic,
            proxy_table_index,
            payload,
            last_hop_lqi,
        })
    }
}

/// `EmberGpAddress`: a Green Power device by source ID or by IEEE address, and its endpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpAddress {
    /// Application ID 0.
    SourceId {
        /// The device's source ID.
        source_id: u32,
        /// Its endpoint.
        endpoint: u8,
    },
    /// Application ID 2.
    Ieee {
        /// The device's IEEE address.
        ieee: Eui64,
        /// Its endpoint.
        endpoint: u8,
    },
}

impl GpAddress {
    /// `readEmberGpAddress`: the application ID, then 8 bytes (a source ID and 4 filler bytes,
    /// or an IEEE address), then the endpoint.
    fn decode(input: &mut Reader<'_>) -> Result<Self, EzspError> {
        match input.u8()? {
            0 => {
                let source_id = input.u32()?;
                input.u32()?;
                Ok(Self::SourceId {
                    source_id,
                    endpoint: input.u8()?,
                })
            }
            2 => Ok(Self::Ieee {
                ieee: Eui64::decode(input)?,
                endpoint: input.u8()?,
            }),
            other => Err(EzspError::UnknownEnum {
                name: "EmberGpApplicationId",
                value: u32::from(other),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ezsp::frame::FrameId;

    const V13: ProtocolVersion = ProtocolVersion::new(0x0d);

    /// The layout of zigbee-herdsman's `GPEP_INCOMING_MESSAGE_HANDLER`: the packet
    /// information follows the payload from EZSP 16 on.
    #[test]
    fn a_green_power_frame_decodes_with_and_without_packet_info() {
        let mut bytes = vec![
            0x00, 0xd5, 0x07, // status, gpd link, sequence
            0x00, 0xb2, 0xa1, 0x55, 0x01, 0, 0, 0, 0,
            0x01, // source ID 0x0155a1b2, endpoint 1
            0x00, 0x00, 0x00,
            0x00, // security level, key type, auto commissioning, bidirectional
            0x0a, 0x00, 0x00, 0x00, // frame counter
            0x22, // toggle
            0, 0, 0, 0,    // MIC
            0xff, // proxy table index
            0x02, 0xab, 0xcd, // payload
        ];
        let decoded =
            Callback::decode(FrameId::GPEP_INCOMING_MESSAGE_HANDLER, &bytes, V13).expect("decodes");
        let Callback::GpepIncomingMessage {
            address,
            frame_counter,
            command_id,
            payload,
            last_hop_lqi,
            ..
        } = decoded
        else {
            panic!("expected a Green Power frame, got {decoded:?}");
        };
        assert_eq!(
            address,
            GpAddress::SourceId {
                source_id: 0x0155_a1b2,
                endpoint: 1
            }
        );
        assert_eq!((frame_counter, command_id), (10, 0x22));
        assert_eq!(payload, [0xab, 0xcd]);
        assert_eq!(last_hop_lqi, 0xd5, "below EZSP 16 the GPD link stands in");

        // sender, EUI64, binding, address index, LQI 0x80, RSSI, timestamp
        bytes.extend_from_slice(&[0x34, 0x12, 1, 2, 3, 4, 5, 6, 7, 8, 0xff, 0xff, 0x80, 0xc4]);
        bytes.extend_from_slice(&[0, 0, 0, 0]);
        let v16 = ProtocolVersion::new(0x10);
        let decoded =
            Callback::decode(FrameId::GPEP_INCOMING_MESSAGE_HANDLER, &bytes, v16).expect("decodes");
        assert!(matches!(
            decoded,
            Callback::GpepIncomingMessage {
                last_hop_lqi: 0x80,
                ..
            }
        ));
    }
}
