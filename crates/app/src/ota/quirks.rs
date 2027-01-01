//! The device quirks of zigbee-herdsman's `Device.checkOta`.

use serde_json::json;

use super::Current;
use devices::{Action, ZclAction};
use model::database::DeviceRecord;

/// genScenes
const SCENES: u16 = 0x0005;

/// Lumi devices whose reported file version is wrong: their `meta.lumiFileVersion` (from the
/// manuSpecificLumi attribute report) is used instead.
const LUMI_FILE_VERSION: [&str; 3] = [
    "lumi.airrtc.agl001",
    "lumi.curtain.acn003",
    "lumi.curtain.agl001",
];

/// The version `checkOta` compares: `current`, or `meta.lumiFileVersion` for the Lumi devices
/// that report a wrong one (zigbee2mqtt issues 15745, 16345).
pub(super) fn current_version(dev: &DeviceRecord, current: &Current) -> Current {
    let lumi = dev
        .meta
        .get("lumiFileVersion")
        .and_then(serde_json::Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .filter(|v| *v != 0);
    match lumi {
        Some(file_version)
            if LUMI_FILE_VERSION.contains(&dev.model_id.as_deref().unwrap_or("")) =>
        {
            Current {
                file_version,
                ..*current
            }
        }
        _ => *current,
    }
}

/// `PP-WHT-US` is checked after writing genScenes `currentGroup` = 49502 on its first endpoint
/// with genScenes as output cluster (zigbee-OTA pull request 14).
pub(super) fn before_check(dev: &DeviceRecord) -> Option<Action> {
    if dev.model_id.as_deref() != Some("PP-WHT-US") {
        return None;
    }
    let endpoint = (dev.endpoints.values()).find(|e| e.out_cluster_list.contains(&SCENES))?;
    let write = ZclAction::write(
        "genScenes",
        vec![("currentGroup".into(), None, json!(49502))],
    );
    Some(Action::Zcl(write.endpoint(endpoint.ep_id)))
}

#[cfg(test)]
mod tests {
    use serde_json::{Value as Json, json};

    use super::*;

    fn device(model_id: &str, meta: Json, endpoints: Json) -> DeviceRecord {
        serde_json::from_value(json!({
            "id": 2, "type": "Router", "ieeeAddr": "0x00158d0001234567", "nwkAddr": 4660,
            "modelId": model_id, "epList": [1, 2], "endpoints": endpoints,
            "interviewCompleted": true, "meta": meta
        }))
        .unwrap()
    }

    const CURRENT: Current = Current {
        field_control: 0,
        manufacturer_code: 4447,
        image_type: 0x0d00,
        file_version: 0x0000_0017,
        hardware_version: None,
    };

    #[test]
    fn lumi_devices_use_their_lumi_file_version() {
        let meta = json!({"lumiFileVersion": 0x0819});
        let curtain = device("lumi.curtain.acn003", meta.clone(), json!({}));
        assert_eq!(current_version(&curtain, &CURRENT).file_version, 0x0819);
        assert_eq!(current_version(&curtain, &CURRENT).image_type, 0x0d00);
        // other models, a missing or zero version keep the reported one
        for dev in [
            device("lumi.curtain.acn002", meta, json!({})),
            device("lumi.airrtc.agl001", json!({}), json!({})),
            device(
                "lumi.curtain.agl001",
                json!({"lumiFileVersion": 0}),
                json!({}),
            ),
        ] {
            assert_eq!(current_version(&dev, &CURRENT), CURRENT);
        }
    }

    #[test]
    fn pp_wht_us_writes_the_scenes_group_first() {
        let endpoints = json!({
            "1": {"epId": 1, "inClusterList": [0], "outClusterList": [25]},
            "2": {"epId": 2, "inClusterList": [0], "outClusterList": [5, 25]}
        });
        let dev = device("PP-WHT-US", json!({}), endpoints.clone());
        let expected = ZclAction::write(
            "genScenes",
            vec![("currentGroup".into(), None, json!(49502))],
        );
        assert_eq!(before_check(&dev), Some(Action::Zcl(expected.endpoint(2))));
        assert_eq!(
            before_check(&device("PP-WHT-US", json!({}), json!({}))),
            None
        );
        assert_eq!(
            before_check(&device("PP-WHT-EU", json!({}), endpoints)),
            None
        );
    }
}
