//! Converters local to herdsman's `devices/tuya.ts` (`fzLocal` / `tzLocal`) that several
//! definitions share.

use std::sync::Arc;

use serde_json::json;

use crate::devices::converters::{fz, lookup, table};
use crate::devices::{
    Action, FromZigbee, MessageType, Payload, SetImpl, SetResult, ToZigbee, ZclAction,
};

/// `fzLocal.TS0726_action`: a scene button press (`commandTuyaAction`) as `scene_<endpoint>`.
pub fn fz_ts0726_action() -> FromZigbee {
    fz(
        "genOnOff",
        [MessageType::command("tuyaAction")],
        vec![],
        Arc::new(|msg, _| {
            Some(Payload::from_iter([(
                "action".into(),
                json!(format!("scene_{}", msg.endpoint)),
            )]))
        }),
    )
}

/// `tzLocal.TS0726_switch_mode` (set only): switch / scene, cluster 0xE001 attribute 0xD020.
pub fn tz_ts0726_switch_mode() -> ToZigbee {
    let values = table(&[("switch", 0), ("scene", 1)]);
    ToZigbee {
        keys: vec!["switch_mode".into()],
        set: Some(SetImpl::Native(Arc::new(move |_, value, _| {
            Ok(SetResult {
                actions: vec![Action::Zcl(ZclAction::Write {
                    endpoint: None,
                    cluster: "manuSpecificTuya3".into(),
                    attributes: vec![("53280".into(), Some(0x30), lookup(value, &values)?.clone())],
                    manufacturer_code: None,
                    disable_response: false,
                })],
                state: Payload::from_iter([("switch_mode".into(), value.clone())]),
            })
        }))),
        ..Default::default()
    }
}
