//! A Green Power device's frames through the core: commissioning (behind the join filter),
//! its messages, decommissioning, and the sink's commands of permit join and remove. The
//! frames are those of `protocol::green_power`'s tests, herdsman's own.

use std::sync::Arc;
use std::time::Duration;

use serde_json::json;

use crate::Zigbee;
use crate::test_support::{Sleepy, TestHost, test_core_on};
use adapter::{AdapterEvent, Destination};
use protocol::green_power::{
    self, CommunicationMode, PairingFields, PairingOptions, security_key_type, security_level,
};
use protocol::types::{DeviceType, Ieee};
use protocol::zcl::specific::ClusterCommand;
use protocol::zcl::specific::green_power::response::CommisioningMode;

const SOURCE: u32 = 0x0155_a1b2;
const DEVICE: Ieee = Ieee(0x0155_a1b2);
/// The router the frames come through (`gppNwkAddr`).
const PROXY_NWK: u16 = 0x1234;

/// A commissioning notification of a device (ID 2, key 0x21..0x30, outgoing counter 5) through
/// the proxy 0x1234; it can't receive.
const COMMISSIONING: &str =
    "1105040008b2a1550100000000e01b0281f22122232425262728292a2b2c2d2e2f3011223344050000003412d5";
/// Its notification with the GPD command 0x22 (toggle), frame counter 10.
const TOGGLE: &str = "1106000040b2a155010a00000022003412c9";
/// Its decommissioning (0xe1, no payload).
const DECOMMISSIONING: &str = "1106000040b2a155010b000000e1003412c9";

fn hex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

fn key() -> [u8; 16] {
    std::array::from_fn(|i| 0x21 + u8::try_from(i).unwrap())
}

fn core(name: &str) -> (Arc<Zigbee>, Arc<TestHost>, Sleepy) {
    let proxy = json!({
        "id": 2, "type": "Router", "ieeeAddr": "0x0017880100000001", "nwkAddr": PROXY_NWK,
        "modelId": "LCT001", "epList": [11, 242], "endpoints": {}, "interviewCompleted": true,
        "meta": {}
    });
    let sleepy = Sleepy::default();
    sleepy.wake(true);
    let (core, host) = test_core_on(name, &[proxy], Some(sleepy.link()));
    (core, host, sleepy)
}

/// A greenPower frame from the proxy, as Z-Stack forwards it.
fn receive(core: &Arc<Zigbee>, frame: &str) {
    core.handle_event(AdapterEvent::Message {
        sender: PROXY_NWK,
        profile: green_power::PROFILE,
        cluster: green_power::CLUSTER,
        src_endpoint: green_power::ENDPOINT,
        lqi: 120,
        group: 0,
        broadcast: false,
        data: hex(frame),
    });
}

/// Waits for the commissioning task to finish (the test adapter answers at once).
async fn until(what: &str, done: impl Fn() -> bool) {
    for _ in 0..200 {
        if done() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
    panic!("timed out waiting for {what}");
}

#[tokio::test]
async fn a_commissioned_device_is_paired_and_created() {
    let (core, _host, sleepy) = core("gp-commission");
    receive(&core, COMMISSIONING);
    until("the device", || core.device(DEVICE).is_some()).await;

    let dev = core.device(DEVICE).unwrap();
    assert_eq!(dev.device_type, DeviceType::GreenPower);
    assert_eq!(dev.nwk_addr, 0xa1b2);
    assert_eq!(dev.model_id.as_deref(), Some("GreenPower_2"));
    assert!(dev.interview_completed);
    assert_eq!(dev.gp_security_key.as_deref(), Some(&key()[..]));
    // created by the commissioning frame itself, herdsman's `createEndpoint(242)`
    assert_eq!(dev.ep_list, [green_power::ENDPOINT]);
    assert!(dev.last_seen.is_some());

    // a unicast pairing to the proxy (the frame wasn't a broadcast): lightweight unicast, the
    // device's key and outgoing counter
    let options = PairingOptions {
        app_id: 0,
        add_sink: true,
        remove_gpd: false,
        communication_mode: CommunicationMode::LightweightUnicast,
        gpd_fixed: false,
        gpd_mac_seq_num_capabilities: true,
        security_level: security_level::FULL,
        security_key_type: security_key_type::PRECONFIGURED_INDIVIDUAL_GPD_KEY,
        gpd_security_frame_counter_present: true,
        gpd_security_key_present: true,
        assigned_alias_present: false,
        groupcast_radius_present: false,
    };
    let fields = PairingFields {
        source_id: SOURCE,
        device_id: Some(2),
        frame_counter: Some(5),
        gpd_key: Some(green_power::encrypt_security_key(SOURCE, &key())),
    };
    let coordinator = crate::test_support::network().ieee;
    let pairing = green_power::pairing(options.encode(), fields, coordinator);
    let sent = sleepy.take_delivered_to();
    assert_eq!(sent.len(), 1, "{sent:?}");
    let (endpoint, frame) = &sent[0];
    assert_eq!(*endpoint, green_power::ENDPOINT);
    // cluster specific, server -> client, no default response; `pairing`
    assert_eq!((frame[0], frame[2]), (0x19, 0x01));
    assert_eq!(frame[3..], pairing.payload());
    assert!(sleepy.take_multicast().is_empty());
}

#[tokio::test]
async fn a_device_the_join_filter_rejects_is_ignored() {
    let (core, host, sleepy) = core("gp-rejected");
    host.reject(DEVICE);
    receive(&core, COMMISSIONING);
    tokio::time::sleep(Duration::from_millis(20)).await;
    assert!(core.device(DEVICE).is_none());
    assert!(sleepy.take_delivered().is_empty());
    assert!(sleepy.take_multicast().is_empty());
}

#[tokio::test]
async fn frames_of_unknown_devices_are_dropped_and_known_ones_seen() {
    let (core, _host, sleepy) = core("gp-messages");
    receive(&core, TOGGLE);
    assert!(core.device(DEVICE).is_none());

    receive(&core, COMMISSIONING);
    until("the device", || core.device(DEVICE).is_some()).await;
    sleepy.take_delivered();
    core.update_device(DEVICE, model::database::Change::Volatile, |d| {
        d.last_seen = None;
    });
    receive(&core, TOGGLE);
    assert!(core.device(DEVICE).unwrap().last_seen.is_some());
    // herdsman sends no default response to a Green Power device
    assert!(sleepy.take_delivered().is_empty());
}

#[tokio::test]
async fn a_decommissioned_device_is_unpaired_and_forgotten() {
    let (core, host, sleepy) = core("gp-decommission");
    receive(&core, COMMISSIONING);
    until("the device", || core.device(DEVICE).is_some()).await;
    sleepy.take_delivered();

    receive(&core, DECOMMISSIONING);
    // the application forgets it (`Host::device_left`)
    until("the removal", || host.left() == [DEVICE]).await;
    let sent = sleepy.take_multicast();
    assert_eq!(sent.len(), 1);
    let (destination, frame) = &sent[0];
    let all = Destination::Broadcast {
        address: 0xfffd,
        endpoint: green_power::ENDPOINT,
    };
    assert_eq!(*destination, all);
    // the decommissioning pairing of herdsman's vector
    assert_eq!(frame[3..], hex("300000b2a15501"));
}

#[tokio::test]
async fn joining_opens_and_closes_green_power_commissioning() {
    let (core, _host, sleepy) = core("gp-permit-join");
    core.permit_join(254, None).await.unwrap();
    core.permit_join(0, None).await.unwrap();
    let all = Destination::Broadcast {
        address: 0xfffd,
        endpoint: green_power::ENDPOINT,
    };
    let sent = sleepy.take_multicast();
    let commands: Vec<_> = sent
        .iter()
        .map(|(d, f)| (*d, f[2], f[3..].to_vec()))
        .collect();
    let mode = CommisioningMode::ID;
    assert_eq!(
        commands,
        [(all, mode, hex("0bfe00")), (all, mode, hex("0a0000"))]
    );
}

#[tokio::test]
async fn a_removed_device_is_unpaired_by_every_proxy() {
    let (core, _host, sleepy) = core("gp-remove");
    receive(&core, COMMISSIONING);
    until("the device", || core.device(DEVICE).is_some()).await;
    let dev = core.device(DEVICE).unwrap();
    core.leave_network(&dev).await.unwrap();
    let sent = sleepy.take_multicast();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].1[3..], hex("502500b2a15501"));
}

/// `Action::GreenPowerResponse` (a PowerTag's acknowledgement): herdsman's
/// `msg.endpoint.commandResponse("greenPower", "response", {options: 0, tempMaster,
/// tempMasterTx: channel - 11, srcID, gpdCmd: 0xfe, gpdPayload: {commandID: 0xfe, buffer:
/// Buffer.alloc(1)}}, {srcEndpoint: 242, disableDefaultResponse: true})` to the device.
#[tokio::test]
async fn a_converters_response_goes_to_the_device_on_the_networks_channel() {
    let (core, _host, sleepy) = core("gp-response");
    receive(&core, COMMISSIONING);
    until("the device", || core.device(DEVICE).is_some()).await;
    sleepy.take_delivered();
    let ack = devices::Action::GreenPowerResponse {
        temp_master: 0x4a5b,
        source_id: SOURCE,
        frame: protocol::zcl::specific::GpdFrame::Other {
            command_id: 0xfe,
            buffer: vec![0],
        },
    };
    core.execute(DEVICE, &ack).await.unwrap();
    let sent = sleepy.take_delivered_to();
    assert_eq!(sent.len(), 1, "{sent:?}");
    let (endpoint, frame) = &sent[0];
    assert_eq!(*endpoint, green_power::ENDPOINT);
    // cluster specific, server -> client, no default response; `response` (0x06)
    assert_eq!((frame[0], frame[2]), (0x19, 0x06));
    // options, tempMaster 0x4a5b, channel 11 as 0, srcID, gpdCmd, a one byte payload
    assert_eq!(frame[3..], hex("005b4a00b2a15501fe0100"));
    assert!(sleepy.take_multicast().is_empty());
}
