//! zigbee-herdsman's `onDeviceJoined` and `onDeviceAnnounce`: only joins create devices and
//! start interviews, and every join is asked zigbee2mqtt's join filter.

use std::sync::Arc;
use std::time::Duration;

use serde_json::json;

use crate::test_support::{Sleepy, TestHost, test_core_on};
use crate::{CoreEvent, InterviewStatus, Zigbee};
use protocol::types::Ieee;

const PLUG: Ieee = Ieee(0x0012_4b00_0000_0001);
const PLUG_NWK: u16 = 0x1111;
const UNKNOWN: Ieee = Ieee(0x0012_4b00_0000_0002);

/// A core with the plug, its interview `interviewed` or not.
fn core(interviewed: bool) -> (Arc<Zigbee>, Arc<TestHost>, Sleepy) {
    let record = json!({
        "id": 2, "type": "Router", "ieeeAddr": PLUG, "nwkAddr": PLUG_NWK,
        "interviewCompleted": interviewed,
        "interviewState": if interviewed { "SUCCESSFUL" } else { "FAILED" },
        "epList": [], "endpoints": {}, "meta": {}
    });
    let sleepy = Sleepy::default();
    sleepy.wake(true);
    let (c, host) = test_core_on("join", &[record], Some(sleepy.link()));
    (c, host, sleepy)
}

/// Lets what was spawned run (the clock is paused).
async fn settle() {
    tokio::time::sleep(Duration::from_millis(500)).await;
}

fn interview_started(events: &[CoreEvent]) -> bool {
    events.iter().any(|e| {
        matches!(
            e,
            CoreEvent::Interview {
                status: InterviewStatus::Started,
                ..
            }
        )
    })
}

/// herdsman `Device announce is from unknown device`: nothing is created, sent or emitted.
#[tokio::test(start_paused = true)]
async fn an_announce_from_an_unknown_device_is_ignored() {
    let (c, host, sleepy) = core(true);
    let count = || c.read(|v| v.db.devices().count());
    let before = count();
    c.on_device_announce(0x2222, UNKNOWN);
    settle().await;
    assert!(c.device(UNKNOWN).is_none());
    assert_eq!(count(), before);
    assert!(host.take_events().is_empty());
    assert!(sleepy.take_delivered().is_empty());
}

/// herdsman `onDeviceJoined` asks `acceptJoiningDeviceHandler` for a known device too: a
/// blocked one is sent a Mgmt_Leave_req without rejoin and stays in the database unchanged.
#[tokio::test(start_paused = true)]
async fn a_known_device_the_join_filter_rejects_is_asked_to_leave() {
    let (c, host, sleepy) = core(true);
    host.reject(PLUG);
    c.on_device_joined(0x3333, PLUG);
    settle().await;
    let sent = sleepy.take_delivered_to();
    assert_eq!(sent.len(), 1, "{sent:?}");
    let (endpoint, frame) = &sent[0];
    assert_eq!(*endpoint, 0, "a ZDO request");
    // the device's IEEE address, then the flags: neither rejoin nor remove children
    assert_eq!(frame[1..], [PLUG.0.to_le_bytes().as_slice(), &[0]].concat());
    assert_eq!(c.device(PLUG).unwrap().nwk_addr, PLUG_NWK);
    assert!(host.take_events().is_empty());
}

/// herdsman interviews in `onDeviceJoined` alone (interview pending or failed); an announce
/// of the same device starts none.
#[tokio::test(start_paused = true)]
async fn only_a_join_starts_an_interview() {
    let (c, host, _sleepy) = core(false);
    c.on_device_announce(0x3333, PLUG);
    settle().await;
    let events = host.take_events();
    assert!(!interview_started(&events), "{events:?}");
    assert!(
        events
            .iter()
            .any(|e| matches!(e, CoreEvent::DeviceAnnounced { ieee: PLUG })),
        "{events:?}"
    );
    assert_eq!(c.device(PLUG).unwrap().nwk_addr, 0x3333);

    c.on_device_joined(0x3333, PLUG);
    settle().await;
    let events = host.take_events();
    assert!(interview_started(&events), "{events:?}");
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, CoreEvent::DeviceJoined { .. })),
        "a known device: {events:?}"
    );
}
