//! Green Power frames the NCP's Green Power endpoint received (zigbee-herdsman ember
//! `ezspGpepIncomingMessageHandler`): the stack has parsed them already, the rest of the
//! program expects the greenPower ZCL frame a proxy would send, so it is put back together.

use rsezsp::ezsp::callback::GpAddress;

use crate::AdapterEvent;
use protocol::green_power::{
    CLUSTER, COMMISSIONING_NOTIFICATION, ENDPOINT, GROUP, NOTIFICATION, PROFILE, gpd_command,
};

/// What `gpepIncomingMessageHandler` reports of a frame.
pub(super) struct GpdFrame {
    pub sequence_number: u8,
    pub address: GpAddress,
    pub security_level: u8,
    pub key_type: u8,
    pub bidirectional_info: u8,
    pub frame_counter: u32,
    pub command_id: u8,
    pub payload: Vec<u8>,
    pub lqi: u8,
}

/// The greenPower `notification` (or `commissioningNotification` for a commissioning frame)
/// of the frame, from the device's source ID as sender; `None` for what herdsman drops: a
/// device addressed by IEEE address, a commissioning frame without payload.
pub(super) fn incoming(f: GpdFrame) -> Option<AdapterEvent> {
    let GpAddress::SourceId { source_id, .. } = f.address else {
        tracing::error!(
            "<=x= [GP] Received IEEE address type in message. Support not implemented upstream. Dropping."
        );
        return None;
    };
    let commissioning = f.command_id == gpd_command::COMMISSIONING;
    let app_id = 0u16;
    let (level, key_type, bidirectional) = (
        u16::from(f.security_level & 0x3),
        u16::from(f.key_type & 0x7),
        u16::from(f.bidirectional_info & 0x1),
    );
    let (command, options) = if commissioning {
        if f.payload.is_empty() {
            tracing::debug!(
                "<=x= [GP] Received commissioning notification with empty payload. Dropping."
            );
            return None;
        }
        let options = app_id | bidirectional << 3 | level << 4 | key_type << 6;
        (COMMISSIONING_NOTIFICATION, options)
    } else {
        let options = app_id | level << 6 | key_type << 8 | bidirectional << 11;
        (NOTIFICATION, options)
    };
    let payload_size = u8::try_from(f.payload.len()).ok()?;
    // frame control: cluster specific, client to server, default response not disabled
    let mut data = vec![0x01, f.sequence_number, command];
    data.extend_from_slice(&options.to_le_bytes());
    data.extend_from_slice(&source_id.to_le_bytes());
    data.extend_from_slice(&f.frame_counter.to_le_bytes());
    data.push(f.command_id);
    data.push(payload_size);
    data.extend_from_slice(&f.payload);
    Some(AdapterEvent::Message {
        // the core falls back to the coordinator when no proxy is named
        sender: {
            let [low, high, ..] = source_id.to_le_bytes();
            u16::from_le_bytes([low, high])
        },
        profile: PROFILE,
        cluster: CLUSTER,
        src_endpoint: ENDPOINT,
        lqi: f.lqi,
        group: GROUP,
        broadcast: false,
        data,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(command_id: u8, payload: Vec<u8>) -> GpdFrame {
        GpdFrame {
            sequence_number: 7,
            address: GpAddress::SourceId {
                source_id: 0x0155_a1b2,
                endpoint: 1,
            },
            security_level: 2,
            key_type: 4,
            bidirectional_info: 1,
            frame_counter: 10,
            command_id,
            payload,
            lqi: 0x80,
        }
    }

    fn data(event: Option<AdapterEvent>) -> (u16, Vec<u8>) {
        match event {
            Some(AdapterEvent::Message { sender, data, .. }) => (sender, data),
            other => panic!("expected a message, got {other:?}"),
        }
    }

    /// The bytes herdsman's `messageContents` holds for the same frame.
    #[test]
    fn frames_are_rebuilt_like_herdsman() {
        let (sender, bytes) = data(incoming(frame(0x22, vec![])));
        assert_eq!(sender, 0xa1b2);
        // options: level 2 << 6 | key type 4 << 8 | bidirectional << 11
        assert_eq!(
            bytes,
            [
                1, 7, 0, 0x80, 0x0c, 0xb2, 0xa1, 0x55, 0x01, 10, 0, 0, 0, 0x22, 0
            ]
        );
        let (_, bytes) = data(incoming(frame(0xe0, vec![0x02, 0x81])));
        // options: bidirectional << 3 | level << 4 | key type << 6
        assert_eq!(
            bytes,
            [
                1, 7, 4, 0x28, 0x01, 0xb2, 0xa1, 0x55, 0x01, 10, 0, 0, 0, 0xe0, 2, 0x02, 0x81
            ]
        );
    }

    #[test]
    fn what_herdsman_drops_is_dropped() {
        assert!(incoming(frame(0xe0, vec![])).is_none());
        let mut ieee = frame(0x22, vec![]);
        ieee.address = GpAddress::Ieee {
            ieee: rsezsp::Eui64::new(1),
            endpoint: 1,
        };
        assert!(incoming(ieee).is_none());
    }
}
