//! `m.genericGreenPower()`: the commands of a Green Power device as actions with their payload.

use std::sync::Arc;

use serde_json::{Value as Json, json};

use crate::converters::{fz, msg_processed_as};
use crate::exposes::{Expose, access, presets};
use crate::{Extend, Meta, Payload, PayloadExt, TransactionKey, ZclMessage, command_types};

/// herdsman-converters `GPDF_COMMANDS`: the GPD commands by ID (ascending, as `Object.values`
/// lists them).
const GPDF_COMMANDS: &[(u8, &str)] = &[
    (0x00, "identify"),
    (0x10, "recall_scene0"),
    (0x11, "recall_scene1"),
    (0x12, "recall_scene2"),
    (0x13, "recall_scene3"),
    (0x14, "recall_scene4"),
    (0x15, "recall_scene5"),
    (0x16, "recall_scene6"),
    (0x17, "recall_scene7"),
    (0x18, "store_scene0"),
    (0x19, "store_scene1"),
    (0x1a, "store_scene2"),
    (0x1b, "store_scene3"),
    (0x1c, "store_scene4"),
    (0x1d, "store_scene5"),
    (0x1e, "store_scene6"),
    (0x1f, "store_scene7"),
    (0x20, "off"),
    (0x21, "on"),
    (0x22, "toggle"),
    (0x23, "release"),
    (0x30, "move_up"),
    (0x31, "move_down"),
    (0x32, "step_up"),
    (0x33, "step_down"),
    (0x34, "level_control_stop"),
    (0x35, "move_up_with_on_off"),
    (0x36, "move_down_with_on_off"),
    (0x37, "step_up_with_on_off"),
    (0x38, "step_down_with_on_off"),
    (0x40, "move_hue_stop"),
    (0x41, "move_hue_up"),
    (0x42, "move_hue_down"),
    (0x43, "step_hue_up"),
    (0x44, "step_huw_down"),
    (0x45, "move_saturation_stop"),
    (0x46, "move_saturation_up"),
    (0x47, "move_saturation_down"),
    (0x48, "step_saturation_up"),
    (0x49, "step_saturation_down"),
    (0x4a, "move_color"),
    (0x4b, "step_color"),
    (0x50, "lock_door"),
    (0x51, "unlock_door"),
    (0x60, "press11"),
    (0x61, "release11"),
    (0x62, "press12"),
    (0x63, "release12"),
    (0x64, "press22"),
    (0x65, "release22"),
    (0x66, "short_press11"),
    (0x67, "short_press12"),
    (0x68, "short_press22"),
    (0x69, "press_8bit_vector"),
    (0x6a, "release_8bit_vector"),
    (0xa0, "attribute_reporting"),
    (0xa1, "manufacture_specific_attr_reporting"),
    (0xa2, "multi_cluster_reporting"),
    (0xa3, "manufacturer_specific_mcluster_reporting"),
    (0xa4, "request_attributes"),
    (0xa5, "read_attributes_response"),
    (0xa6, "zcl_tunneling"),
    (0xa8, "compact_attribute_reporting"),
    (0xaf, "any_sensor_command_a0_a3"),
    (0xe0, "commissioning"),
    (0xe1, "decommissioning"),
    (0xe2, "success"),
    (0xe3, "channel_request"),
    (0xe4, "application_description"),
];

/// The action of a GPD command: its `GPDF_COMMANDS` name, else `unknown_<id>`.
fn action(command_id: u8) -> String {
    GPDF_COMMANDS
        .iter()
        .find(|(id, _)| *id == command_id)
        .map_or_else(
            || format!("unknown_{command_id}"),
            |(_, name)| (*name).to_string(),
        )
}

/// The GPD command of a greenPower notification the converters of Green Power devices handle:
/// none for a frame already processed (herdsman `hasAlreadyProcessedMessage(msg, model,
/// msg.data.frameCounter, `${ieee}_${commandID}`)`: proxies repeat frames) or a commissioning
/// command (`>= 0xe0`, the coordinator's).
pub(crate) fn new_command(msg: &ZclMessage, meta: &Meta) -> Option<u8> {
    let command_id = msg.data.get("commandID").and_then(Json::as_u64)?;
    let command_id = u8::try_from(command_id).ok()?;
    // herdsman `frameCounter ?? zclTransactionSequenceNumber`
    let id = (msg.data.get("frameCounter").and_then(Json::as_i64)).unwrap_or(i64::from(msg.tsn));
    let key = format!("{}_{command_id}", meta.device.ieee_addr);
    if msg_processed_as(meta, TransactionKey::Named(key), id) {
        return None;
    }
    (command_id < 0xe0).then_some(command_id)
}

/// `m.genericGreenPower()`
pub fn generic_green_power() -> Extend {
    let names = GPDF_COMMANDS.iter().map(|(_, name)| json!(name)).collect();
    let byte = Expose::numeric("payload", access::STATE).with_description("Byte");
    let exposes = vec![
        presets::action(names),
        Expose::list("payload", access::STATE, byte).with_description("Payload of the command"),
    ];
    let types = command_types(["notification", "commissioningNotification"]);
    let from_zigbee = vec![fz(
        "greenPower",
        types,
        vec![],
        Arc::new(|msg, meta| {
            let command_id = new_command(msg, meta)?;
            let raw = msg.data.get("commandFrame").and_then(|f| f.get("raw"));
            let payload = raw.cloned().unwrap_or_else(|| json!([]));
            let mut out = Payload::new();
            out.set("action", action(command_id));
            out.set("payload", payload);
            Some(out)
        }),
    )];
    Extend {
        exposes,
        from_zigbee,
        ..Extend::default()
    }
}
