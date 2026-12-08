//! Decoding of the cluster specific commands devices send (zigbee-herdsman names for the
//! commands and their parameters).

use serde_json::json;

use super::incoming::IAS_ZONE;
use crate::devices::{Payload, PayloadExt};
use crate::protocol::zcl;

const TUYA: u16 = 0xef00;

#[derive(Clone, Copy)]
enum Field {
    U8(&'static str),
    U16(&'static str),
    I16(&'static str),
}

use Field::{I16, U8, U16};

/// genOnOff `offWithEffect`, `onWithRecallGlobalScene`, `onWithTimedOff`
const ON_OFF_COMMANDS: [(&str, &[Field]); 3] = [
    ("offWithEffect", &[U8("effectid"), U8("effectvariant")]),
    ("onWithRecallGlobalScene", &[]),
    (
        "onWithTimedOff",
        &[U8("ctrlbits"), U16("ontime"), U16("offwaittime")],
    ),
];

/// lightingColorCtrl commands (each followed by the optional `optionsMask` / `optionsOverride`).
const COLOR_COMMANDS: &[(u8, &str, &[Field])] = &[
    (
        0x00,
        "moveToHue",
        &[U8("hue"), U8("direction"), U16("transtime")],
    ),
    (0x01, "moveHue", &[U8("movemode"), U8("rate")]),
    (
        0x02,
        "stepHue",
        &[U8("stepmode"), U8("stepsize"), U8("transtime")],
    ),
    (
        0x03,
        "moveToSaturation",
        &[U8("saturation"), U16("transtime")],
    ),
    (0x04, "moveSaturation", &[U8("movemode"), U8("rate")]),
    (
        0x05,
        "stepSaturation",
        &[U8("stepmode"), U8("stepsize"), U8("transtime")],
    ),
    (
        0x06,
        "moveToHueAndSaturation",
        &[U8("hue"), U8("saturation"), U16("transtime")],
    ),
    (
        0x07,
        "moveToColor",
        &[U16("colorx"), U16("colory"), U16("transtime")],
    ),
    (0x08, "moveColor", &[I16("ratex"), I16("ratey")]),
    (
        0x09,
        "stepColor",
        &[I16("stepx"), I16("stepy"), U16("transtime")],
    ),
    (
        0x0a,
        "moveToColorTemp",
        &[U16("colortemp"), U16("transtime")],
    ),
    (
        0x40,
        "enhancedMoveToHue",
        &[U16("enhancehue"), U8("direction"), U16("transtime")],
    ),
    (0x41, "enhancedMoveHue", &[U8("movemode"), U16("rate")]),
    (
        0x42,
        "enhancedStepHue",
        &[U8("stepmode"), U16("stepsize"), U16("transtime")],
    ),
    (
        0x43,
        "enhancedMoveToHueAndSaturation",
        &[U16("enhancehue"), U8("saturation"), U16("transtime")],
    ),
    (
        0x44,
        "colorLoopSet",
        &[
            U8("updateflags"),
            U8("action"),
            U8("direction"),
            U16("time"),
            U16("starthue"),
        ],
    ),
    (0x47, "stopMoveStep", &[]),
    (
        0x4b,
        "moveColorTemp",
        &[U8("movemode"), U16("rate"), U16("minimum"), U16("maximum")],
    ),
    (
        0x4c,
        "stepColorTemp",
        &[
            U8("stepmode"),
            U16("stepsize"),
            U16("transtime"),
            U16("minimum"),
            U16("maximum"),
        ],
    ),
];

/// The parameters in order (0 for a payload too short, like herdsman's buffer reads).
fn read_fields(r: &mut zcl::Reader, fields: &[Field], data: &mut Payload) {
    for f in fields {
        let (name, value) = match *f {
            U8(n) => (n, json!(r.u8().unwrap_or_default())),
            U16(n) => (n, json!(r.u16().unwrap_or_default())),
            I16(n) => (n, json!(r.i16().unwrap_or_default())),
        };
        data.insert(name.into(), value);
    }
}

/// The optional `optionsMask` / `optionsOverride` (ZCL 7).
fn read_options(r: &mut zcl::Reader, data: &mut Payload) {
    if let (Some(mask), Some(over)) = (r.u8(), r.u8()) {
        data.set("optionsMask", mask);
        data.set("optionsOverride", over);
    }
}

/// Decodes the cluster specific commands the supported devices send.
pub(super) fn parse_cluster_command(
    cluster: u16,
    h: &zcl::Header,
    payload: &[u8],
) -> Option<(String, Payload)> {
    let mut r = zcl::Reader::new(payload);
    let mut data = Payload::new();
    let name = match (cluster, h.server_to_client, h.command) {
        (IAS_ZONE, true, 0x00) => {
            data.set("zonestatus", json!(r.u16().unwrap_or_default()));
            data.set("extendedstatus", json!(r.u8().unwrap_or_default()));
            data.set("zoneID", json!(r.u8().unwrap_or_default()));
            data.set("delay", json!(r.u16().unwrap_or_default()));
            "statusChangeNotification".to_string()
        }
        (IAS_ZONE, true, 0x01) => {
            data.set("zonetype", json!(r.u16().unwrap_or_default()));
            data.set("manucode", json!(r.u16().unwrap_or_default()));
            "enrollReq".to_string()
        }
        // manuSpecificTuya (commands sent by the device are herdsman `commandsResponse`)
        (TUYA, true, id @ (0x01 | 0x02 | 0x05 | 0x06 | 0x0a)) => {
            data = crate::devices::tuya::parse_datapoints(payload);
            match id {
                0x01 => "dataResponse",
                0x02 => "dataReport",
                0x05 => "activeStatusReportAlt",
                0x06 => "activeStatusReport",
                _ => "dataReportAlt",
            }
            .into()
        }
        // hvacThermostat getWeeklyScheduleRsp: numoftrans, dayofweek, mode (bit 0 heat, bit 1
        // cool), transitions of transitionTime (+ heatSetpoint, + coolSetpoint)
        (0x0201, true, 0x00) => {
            let count = r.u8().unwrap_or_default();
            let dayofweek = r.u8().unwrap_or_default();
            let mode = r.u8().unwrap_or_default();
            let mut transitions = vec![];
            for _ in 0..count {
                let mut t = serde_json::Map::new();
                t.set("transitionTime", json!(r.u16().unwrap_or_default()));
                if mode & 1 != 0 {
                    t.set("heatSetpoint", json!(r.i16().unwrap_or_default()));
                }
                if mode & 2 != 0 {
                    t.set("coolSetpoint", json!(r.i16().unwrap_or_default()));
                }
                transitions.push(serde_json::Value::Object(t));
            }
            data.set("numoftrans", count);
            data.set("dayofweek", dayofweek);
            data.set("mode", mode);
            data.set("transitions", serde_json::Value::Array(transitions));
            "getWeeklyScheduleRsp".into()
        }
        // haApplianceEventsAlerts getAlertsRsp / alertsNotification: alertscount, then
        // `aalert` as alertscount uint24 values
        (0x0b02, true, id @ (0x00 | 0x01)) => {
            let count = r.u8().unwrap_or_default();
            let alerts: Vec<u64> = (0..count).map_while(|_| r.uint_n(3)).collect();
            data.set("alertscount", count);
            data.set("aalert", json!(alerts));
            if id == 0 {
                "getAlertsRsp"
            } else {
                "alertsNotification"
            }
            .into()
        }
        (TUYA, true, 0x11) => {
            data.set("seq", json!(r.u16().unwrap_or_default()));
            data.set("version", json!(r.u8().unwrap_or_default()));
            "mcuVersionResponse".into()
        }
        (TUYA, true, 0x24) => "mcuSyncTime".into(),
        (TUYA, true, 0x25) => "mcuGatewayConnectionStatus".into(),
        _ => return parse_control_command(cluster, h, payload),
    };
    Some((name, data))
}

/// genOnOff, closuresWindowCovering, genScenes, genLevelCtrl and lightingColorCtrl commands
/// sent by remotes.
fn parse_control_command(
    cluster: u16,
    h: &zcl::Header,
    payload: &[u8],
) -> Option<(String, Payload)> {
    let mut r = zcl::Reader::new(payload);
    let mut data = Payload::new();
    let name = match (cluster, h.server_to_client, h.command) {
        (0x0006, false, 0x00) => "off".into(),
        (0x0006, false, 0x01) => "on".into(),
        (0x0006, false, 0x02) => "toggle".into(),
        (0x0006, false, id @ 0x40..=0x42) => {
            let (name, fields) = ON_OFF_COMMANDS[usize::from(id - 0x40)];
            read_fields(&mut r, fields, &mut data);
            name.into()
        }
        (0x0300, false, id) => {
            let (name, fields) = COLOR_COMMANDS
                .iter()
                .find(|(i, _, _)| *i == id)
                .map(|(_, n, f)| (*n, *f))?;
            read_fields(&mut r, fields, &mut data);
            read_options(&mut r, &mut data);
            name.into()
        }
        // Tuya genOnOff extension (`tuya.clusters.addTuyaGenOnOffCluster`): button events
        (0x0006, false, 0xfd) => {
            data.set("value", json!(payload.first().copied().unwrap_or_default()));
            data.set("data", json!(payload.get(1..).unwrap_or_default()));
            "tuyaAction".into()
        }
        // closuresWindowCovering
        (0x0102, false, 0x00) => "upOpen".into(),
        (0x0102, false, 0x01) => "downClose".into(),
        (0x0102, false, 0x02) => "stop".into(),
        // genScenes (zigbee-herdsman field names)
        (0x0005, false, id @ 0x02..=0x05) => {
            data.set("groupid", json!(r.u16().unwrap_or_default()));
            if id != 0x03 || payload.len() > 2 {
                data.set("sceneid", json!(r.u8().unwrap_or_default()));
            }
            if id == 0x05
                && let Some(t) = r.u16()
            {
                data.set("transtime", t);
            }
            match id {
                0x05 => "recall",
                0x04 => "store",
                0x02 => "remove",
                _ => "removeAll",
            }
            .into()
        }
        // genLevelCtrl
        (0x0008, false, id @ 0x00..=0x07) => level_command(id, &mut r, &mut data),
        // unknown to zigbee-herdsman: delivered as a `raw` message
        _ => return None,
    };
    Some((name, data))
}

/// genLevelCtrl `moveToLevel` / `move` / `step` / `stop` (and their `WithOnOff` variants).
fn level_command(id: u8, r: &mut zcl::Reader, data: &mut Payload) -> String {
    match id & 0x03 {
        0x00 => {
            data.set("level", json!(r.u8().unwrap_or_default()));
            data.set("transtime", json!(r.u16().unwrap_or_default()));
        }
        0x01 => {
            data.set("movemode", json!(r.u8().unwrap_or_default()));
            data.set("rate", json!(r.u8().unwrap_or_default()));
        }
        0x02 => {
            data.set("stepmode", json!(r.u8().unwrap_or_default()));
            data.set("stepsize", json!(r.u8().unwrap_or_default()));
            data.set("transtime", json!(r.u16().unwrap_or_default()));
        }
        _ => {}
    }
    read_options(r, data);
    let base = ["moveToLevel", "move", "step", "stop"][usize::from(id & 0x03)];
    if id >= 0x04 {
        format!("{base}WithOnOff")
    } else {
        base.to_string()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::Value as Json;

    use super::*;

    fn header(command: u8) -> zcl::Header {
        zcl::Header {
            cluster_specific: true,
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
        let (name, data) = parse_cluster_command(TUYA, &frame.header, &frame.payload).unwrap();
        assert_eq!(
            (name.as_str(), Json::Object(data)),
            (
                "activeStatusReportAlt",
                json!({"seq": 1792, "dpValues": [{"dp": 105, "datatype": 2, "data": [0, 0, 0, 1]}]})
            )
        );
        let mut h = frame.header;
        h.command = 0x0a;
        let (name, _) = parse_cluster_command(TUYA, &h, &frame.payload).unwrap();
        assert_eq!(name, "dataReportAlt");
    }

    #[test]
    fn scene_and_level_commands_use_herdsman_names() {
        let (name, data) =
            parse_cluster_command(0x0005, &header(0x05), &[0x01, 0x00, 0x0b]).unwrap();
        assert_eq!(
            (name.as_str(), Json::Object(data)),
            ("recall", json!({"groupid": 1, "sceneid": 11}))
        );
        let (name, data) =
            parse_cluster_command(0x0008, &header(0x06), &[0x01, 0x1e, 0x05, 0x00]).unwrap();
        assert_eq!(
            (name.as_str(), Json::Object(data)),
            (
                "stepWithOnOff",
                json!({"stepmode": 1, "stepsize": 30, "transtime": 5})
            )
        );
        let (name, data) =
            parse_cluster_command(0x0008, &header(0x01), &[0x00, 0x32, 0x00, 0x00]).unwrap();
        assert_eq!(
            (name.as_str(), Json::Object(data)),
            (
                "move",
                json!({"movemode": 0, "rate": 50, "optionsMask": 0, "optionsOverride": 0})
            )
        );
        assert_eq!(
            parse_cluster_command(0x0008, &header(0x03), &[]).unwrap().0,
            "stop"
        );
    }

    #[test]
    fn color_and_on_off_effect_commands_use_herdsman_names() {
        let (name, data) =
            parse_cluster_command(0x0300, &header(0x0a), &[0x2c, 0x01, 0x05, 0x00]).unwrap();
        assert_eq!(
            (name.as_str(), Json::Object(data)),
            ("moveToColorTemp", json!({"colortemp": 300, "transtime": 5}))
        );
        let (name, data) = parse_cluster_command(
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
        let (name, data) = parse_cluster_command(0x0006, &header(0x40), &[0x00, 0x00]).unwrap();
        assert_eq!(
            (name.as_str(), Json::Object(data)),
            ("offWithEffect", json!({"effectid": 0, "effectvariant": 0}))
        );
        assert!(parse_cluster_command(0x0300, &header(0x30), &[]).is_none());
    }

    #[test]
    fn appliance_alerts_read_alertscount_uint24_values() {
        let mut h = header(0x01);
        h.server_to_client = true;
        // two alerts: 0x001181 (water leak present) and 0x000082 (battery, not present)
        let payload = [0x02, 0x81, 0x11, 0x00, 0x82, 0x00, 0x00];
        let (name, data) = parse_cluster_command(0x0b02, &h, &payload).unwrap();
        assert_eq!(
            (name.as_str(), Json::Object(data)),
            (
                "alertsNotification",
                json!({"alertscount": 2, "aalert": [0x1181, 0x82]})
            )
        );
        h.command = 0x00;
        assert_eq!(
            parse_cluster_command(0x0b02, &h, &payload).unwrap().0,
            "getAlertsRsp"
        );
    }
}
