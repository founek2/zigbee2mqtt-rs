//! `tuyaFirmwareId` / `tuya.fz.mcu_version`: the software build ID of a Tuya device without one
//! is its decoded Zigbee module version (`appVersion`), on TS0601 also the MCU version.

use std::sync::Arc;

use serde_json::{Value as Json, json};

use super::{CLUSTER, tuya_command};
use crate::database::DeviceRecord;
use crate::devices::{Action, DeviceActions, RespondImpl, Responder, command_types};
use crate::protocol::zcl::specific::manu_specific_tuya::McuVersionRequest;

/// `decodeTuyaVersion`: `major.minor.patch` from the bits `mmmmmmmm_mm|nn|pppp`.
pub(super) fn decode_version(value: u64) -> String {
    format!(
        "{}.{}.{}",
        value >> 6,
        (value & 0b0011_0000) >> 4,
        value & 0b0000_1111
    )
}

/// A software build ID reported by the device itself stays (`!meta.hasCustomFirmwareId`).
fn keeps_own_id(dev: &DeviceRecord) -> bool {
    dev.sw_build_id.is_some() && dev.meta.get("hasCustomFirmwareId") != Some(&json!(true))
}

fn set_build_id(id: String) -> Vec<Action> {
    let field = |field: &str, value: Json| Action::SetDeviceField {
        field: field.into(),
        value,
        only_if: None,
    };
    vec![
        field("swBuildId", json!(id)),
        field("meta.hasCustomFirmwareId", json!(true)),
    ]
}

/// The `tuyaFirmwareId` configure step: TS0601 devices are asked for their MCU version (the
/// reply is handled by [`mcu_version_responder`]), others get the decoded `appVersion`.
pub(super) fn firmware_id() -> Action {
    Action::ForDevice(DeviceActions(Arc::new(|dev, _, _| {
        if keeps_own_id(dev) {
            return vec![];
        }
        if dev.model_id.as_deref() == Some("TS0601") {
            return vec![
                tuya_command(McuVersionRequest { seq: 2 }, false).with_default_endpoint(1),
            ];
        }
        match dev.app_version.filter(|v| *v != 0) {
            Some(z) => set_build_id(decode_version(z)),
            None => vec![],
        }
    })))
}

/// `tuya.fz.mcu_version`: `Zigbee module: <appVersion>, MCU module: <version>`.
pub(super) fn mcu_version_responder() -> Responder {
    Responder {
        cluster: CLUSTER.into(),
        types: command_types(["mcuVersionResponse"]).to_vec(),
        respond: RespondImpl::Native(Arc::new(|msg, meta| {
            let dev = meta.device;
            if keeps_own_id(dev) {
                return vec![];
            }
            let z = dev.app_version.filter(|v| *v != 0);
            let m = msg
                .data
                .get("version")
                .and_then(Json::as_u64)
                .filter(|v| *v != 0);
            match (z, m) {
                (Some(z), Some(m)) => set_build_id(format!(
                    "Zigbee module: {}, MCU module: {}",
                    decode_version(z),
                    decode_version(m)
                )),
                _ => vec![],
            }
        })),
    }
}

#[cfg(test)]
mod tests {
    use super::decode_version;

    #[test]
    fn decodes_tuya_versions() {
        // 0b01_00_0110 = 70: 1.0.6; 0b10_01_0011 = 147: 2.1.3
        assert_eq!(decode_version(70), "1.0.6");
        assert_eq!(decode_version(147), "2.1.3");
        assert_eq!(decode_version(64), "1.0.0");
    }
}
