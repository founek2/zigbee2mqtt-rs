//! Decoding of the cluster specific commands devices send (zigbee-herdsman names for the
//! commands and their parameters).

use serde_json::json;

use devices::{Payload, PayloadExt};
use protocol::zcl::{self, Clusters};

const TUYA: u16 = 0xef00;

/// The cluster specific commands devices send: herdsman's table and the device's custom clusters
/// ([`Clusters::decode_command`]), and the Tuya commands herdsman decodes with encodings of its
/// own. `None`: zigbee-herdsman can't parse the frame, which reaches the converters as a `raw`
/// message.
pub(super) fn parse_cluster_command(
    clusters: &Clusters<'_>,
    cluster: u16,
    h: &zcl::Header,
    payload: &[u8],
) -> Option<(String, Payload)> {
    let mut r = zcl::Reader::new(payload);
    let mut data = Payload::new();
    let name = match (cluster, h.server_to_client, h.command) {
        // manuSpecificTuya (commands sent by the device are herdsman `commandsResponse`)
        (TUYA, true, id @ (0x01 | 0x02 | 0x05 | 0x06 | 0x0a)) => {
            data = devices::tuya::parse_datapoints(payload);
            match id {
                0x01 => "dataResponse",
                0x02 => "dataReport",
                0x05 => "activeStatusReportAlt",
                0x06 => "activeStatusReport",
                _ => "dataReportAlt",
            }
        }
        (TUYA, true, 0x11) => {
            data.set("seq", json!(r.u16().unwrap_or_default()));
            data.set("version", json!(r.u8().unwrap_or_default()));
            "mcuVersionResponse"
        }
        (TUYA, true, 0x24) => "mcuSyncTime",
        (TUYA, true, 0x25) => "mcuGatewayConnectionStatus",
        _ => {
            let (name, data) = clusters.decode_command(
                cluster,
                h.manufacturer_code,
                h.server_to_client,
                h.command,
                payload,
            )?;
            return Some((name.to_string(), data));
        }
    };
    Some((name.to_string(), data))
}

#[cfg(test)]
mod tests {
    use serde_json::Value as Json;

    use super::*;

    fn header(command: u8) -> zcl::Header {
        zcl::Header {
            cluster_specific: true,
            reserved_frame_type: false,
            reserved_bits: 0,
            manufacturer_code: None,
            server_to_client: false,
            disable_default_response: false,
            seq: 7,
            command,
        }
    }

    /// zigbee2mqtt issue #33793: a TS0001_fingerbot (firmware 1.3.3) reports DP 105 with
    /// command 0x05, which zigbee2mqtt logs as `commandActiveStatusReportAlt`
    /// (`messageContents=09a60500076902000400000001`).
    #[test]
    fn tuya_alt_reports_are_datapoint_reports() {
        let frame = zcl::Frame::parse(&hex::decode("09a60500076902000400000001").unwrap()).unwrap();
        let (name, data) =
            parse_cluster_command(&Clusters::default(), TUYA, &frame.header, &frame.payload)
                .unwrap();
        assert_eq!(
            (name.as_str(), Json::Object(data)),
            (
                "activeStatusReportAlt",
                json!({"seq": 1792, "dpValues": [{"dp": 105, "datatype": 2, "data": [0, 0, 0, 1]}]})
            )
        );
        let mut h = frame.header;
        h.command = 0x0a;
        let (name, _) =
            parse_cluster_command(&Clusters::default(), TUYA, &h, &frame.payload).unwrap();
        assert_eq!(name, "dataReportAlt");
    }

    #[test]
    fn scene_and_level_commands_use_herdsman_names() {
        let (name, data) = parse_cluster_command(
            &Clusters::default(),
            0x0005,
            &header(0x05),
            &[0x01, 0x00, 0x0b],
        )
        .unwrap();
        assert_eq!(
            (name.as_str(), Json::Object(data)),
            ("recall", json!({"groupid": 1, "sceneid": 11}))
        );
        let (name, data) = parse_cluster_command(
            &Clusters::default(),
            0x0008,
            &header(0x06),
            &[0x01, 0x1e, 0x05, 0x00],
        )
        .unwrap();
        assert_eq!(
            (name.as_str(), Json::Object(data)),
            (
                "stepWithOnOff",
                json!({"stepmode": 1, "stepsize": 30, "transtime": 5})
            )
        );
        let (name, data) = parse_cluster_command(
            &Clusters::default(),
            0x0008,
            &header(0x01),
            &[0x00, 0x32, 0x00, 0x00],
        )
        .unwrap();
        assert_eq!(
            (name.as_str(), Json::Object(data)),
            (
                "move",
                json!({"movemode": 0, "rate": 50, "optionsMask": 0, "optionsOverride": 0})
            )
        );
        assert_eq!(
            parse_cluster_command(&Clusters::default(), 0x0008, &header(0x03), &[])
                .unwrap()
                .0,
            "stop"
        );
    }

    #[test]
    fn color_and_on_off_effect_commands_use_herdsman_names() {
        let (name, data) = parse_cluster_command(
            &Clusters::default(),
            0x0300,
            &header(0x0a),
            &[0x2c, 0x01, 0x05, 0x00],
        )
        .unwrap();
        assert_eq!(
            (name.as_str(), Json::Object(data)),
            ("moveToColorTemp", json!({"colortemp": 300, "transtime": 5}))
        );
        let (name, data) = parse_cluster_command(
            &Clusters::default(),
            0x0300,
            &header(0x4b),
            &[0x01, 0x32, 0x00, 0x99, 0x00, 0x72, 0x01, 0x00, 0x00],
        )
        .unwrap();
        assert_eq!(
            (name.as_str(), Json::Object(data)),
            (
                "moveColorTemp",
                json!({"movemode": 1, "rate": 50, "minimum": 153, "maximum": 370,
                       "optionsMask": 0, "optionsOverride": 0})
            )
        );
        let (name, data) =
            parse_cluster_command(&Clusters::default(), 0x0006, &header(0x40), &[0x00, 0x00])
                .unwrap();
        assert_eq!(
            (name.as_str(), Json::Object(data)),
            ("offWithEffect", json!({"effectid": 0, "effectvariant": 0}))
        );
        assert!(parse_cluster_command(&Clusters::default(), 0x0300, &header(0x30), &[]).is_none());
    }

    #[test]
    fn keypad_and_lock_commands_come_from_herdsmans_table() {
        // ssIasAce arm from a keypad (client to server)
        let (name, data) = parse_cluster_command(
            &Clusters::default(),
            0x0501,
            &header(0x00),
            &[0x00, 0x04, b'1', b'2', b'3', b'4', 0x00],
        )
        .unwrap();
        assert_eq!(
            (name.as_str(), Json::Object(data)),
            ("arm", json!({"armmode": 0, "code": "1234", "zoneid": 0}))
        );
        // closuresDoorLock setPinCodeRsp (server to client)
        let mut h = header(0x05);
        h.server_to_client = true;
        let (name, data) =
            parse_cluster_command(&Clusters::default(), 0x0101, &h, &[0x00]).unwrap();
        assert_eq!(
            (name.as_str(), Json::Object(data)),
            ("setPinCodeRsp", json!({"status": 0}))
        );
        // a truncated operation event notification is `raw`, as zigbee-herdsman can't parse it
        h.command = 0x20;
        assert!(parse_cluster_command(&Clusters::default(), 0x0101, &h, &[0x00, 0x02]).is_none());
    }

    #[test]
    fn appliance_alerts_read_alertscount_uint24_values() {
        let mut h = header(0x01);
        h.server_to_client = true;
        // two alerts: 0x001181 (water leak present) and 0x000082 (battery, not present)
        let payload = [0x02, 0x81, 0x11, 0x00, 0x82, 0x00, 0x00];
        let (name, data) =
            parse_cluster_command(&Clusters::default(), 0x0b02, &h, &payload).unwrap();
        assert_eq!(
            (name.as_str(), Json::Object(data)),
            (
                "alertsNotification",
                json!({"alertscount": 2, "aalert": [0x1181, 0x82]})
            )
        );
        h.command = 0x00;
        assert_eq!(
            parse_cluster_command(&Clusters::default(), 0x0b02, &h, &payload)
                .unwrap()
                .0,
            "getAlertsRsp"
        );
    }
}
