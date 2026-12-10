//! [`Action::EnsureIasEnrollment`] lowered: reads, writes and the enroll response.

use anyhow::anyhow;
use serde_json::{Value as Json, json};

use super::device_step;
use crate::{Action, Fields, Payload, ReadThen, SetResult, ZclAction, ZclCommand, ZclOptions};
use protocol::types::Ieee;
use protocol::zcl::SendPolicy;
use protocol::zcl::specific::ss_ias_zone::EnrollRsp;

/// herdsman's IAS enrollment sends with `sendPolicy: "immediate"`.
fn immediate() -> ZclOptions {
    ZclOptions::send_policy(SendPolicy::Immediate)
}

/// [`Action::EnsureIasEnrollment`] (herdsman-converters `ensureLumiIasEnrollment`): nothing
/// when the zone on `endpoint` is enrolled with the coordinator; else the coordinator is
/// written as its CIE address, the enroll response sent, and after 500 ms the zone must be
/// enrolled. Device only.
pub(super) fn ensure_enrollment(action: &Action, endpoint: u8) -> Action {
    device_step(action, move |_| {
        let first = state_read(endpoint, move |values, coordinator| {
            if enrolled(values, coordinator) {
                return Ok(SetResult::default());
            }
            Ok(SetResult {
                actions: enroll(endpoint, coordinator),
                state: Payload::new(),
            })
        });
        vec![first]
    })
}

/// The write, the enroll response, the pause and the check.
fn enroll(endpoint: u8, coordinator: Ieee) -> Vec<Action> {
    let write = ZclAction::write(
        "ssIasZone",
        vec![("iasCieAddr".into(), None, json!(coordinator))],
    );
    let response = ZclCommand {
        disable_response: true,
        ..ZclCommand::cluster_command(&EnrollRsp::accept())
    };
    let check = state_read(endpoint, |values, coordinator| {
        if enrolled(values, coordinator) {
            return Ok(SetResult::default());
        }
        let got = Json::Object(values.clone());
        Err(anyhow!(
            "IAS enrollment failed; expected zoneState=1 and iasCieAddr={coordinator}, got {got}"
        ))
    });
    let send = |action: ZclAction| Action::WithOptions {
        options: immediate(),
        action: Box::new(action.endpoint(endpoint)),
    };
    vec![
        send(write),
        send(ZclAction::Command(response)),
        Action::Wait { ms: 500 },
        check,
    ]
}

/// `zoneState` and `iasCieAddr` read from `endpoint`, then `then` with them and the
/// coordinator.
fn state_read(
    endpoint: u8,
    then: impl Fn(&Payload, Ieee) -> anyhow::Result<SetResult> + Send + Sync + 'static,
) -> Action {
    let read = ZclAction::read("ssIasZone", ["zoneState", "iasCieAddr"]).endpoint(endpoint);
    let r = ReadThen::with_cx(Some(read), move |cx| then(cx.values, cx.coordinator));
    r.options(immediate()).into()
}

/// Whether the zone is enrolled with the coordinator.
fn enrolled(values: &Payload, coordinator: Ieee) -> bool {
    values.get_u64("zoneState") == Some(1)
        && values
            .get_str("iasCieAddr")
            .is_some_and(|a| a.parse::<Ieee>() == Ok(coordinator))
}
