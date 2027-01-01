//! The core's Touchlink against a fake radio: what herdsman's `Touchlink` sends, in which
//! order, and how long it waits.

use std::collections::HashMap;
use std::sync::{Arc, OnceLock, Weak};

use parking_lot::Mutex;
use tokio::time::Instant;

use super::*;
use crate::test_support::{network, test_core_on};
use adapter::{
    Adapter, AdapterEvent, AdapterResult, BoxFuture, CoordinatorBackup, Delivery, JoinScope,
    NetworkInfo, StartResult, Unicast,
};

const A: Ieee = Ieee(0x0017_8801_0000_000a);
const B: Ieee = Ieee(0x0017_8801_0000_000b);
const TOUCHLINK: u16 = 0x1000;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Call {
    Channel(u8),
    Restore,
    Broadcast(Vec<u8>),
    Unicast(Ieee, Vec<u8>),
}

/// A coordinator whose radio hears the devices of `devices` on their channels: each answers a
/// scan request with a scan response.
#[derive(Clone, Default)]
struct Radio {
    devices: Arc<HashMap<u8, Ieee>>,
    channel: Arc<Mutex<u8>>,
    calls: Arc<Mutex<Vec<Call>>>,
    core: Arc<OnceLock<Weak<Zigbee>>>,
    /// herdsman's deCONZ: inter-PAN isn't supported.
    unsupported: bool,
}

impl Radio {
    fn with(devices: &[(u8, Ieee)]) -> Self {
        Self {
            devices: Arc::new(devices.iter().copied().collect()),
            ..Self::default()
        }
    }

    fn core(&self) -> Arc<Zigbee> {
        let (core, host) = test_core_on(
            "touchlink",
            &[],
            Some(Link::new(Box::new(self.clone()), None)),
        );
        std::mem::forget(host);
        self.core.set(Arc::downgrade(&core)).unwrap();
        core
    }

    fn calls(&self) -> Vec<Call> {
        self.calls.lock().clone()
    }

    fn call(&self, call: Call) -> BoxFuture<'_, AdapterResult<()>> {
        let unsupported = self.unsupported;
        if !unsupported {
            self.calls.lock().push(call);
        }
        Box::pin(async move {
            if unsupported {
                return Err(adapter::AdapterError::Other(anyhow::anyhow!(
                    "not supported"
                )));
            }
            Ok(())
        })
    }
}

/// A scan response (cluster specific, server to client, no default response, sequence 0).
fn scan_response() -> Vec<u8> {
    let mut frame = vec![0x19, 0x00, 0x01];
    frame.extend_from_slice(&[0; 4]); // transactionID
    frame.extend_from_slice(&[0, 0x04, 0x12, 0x00]);
    frame
}

impl Adapter for Radio {
    fn info(&self) -> &NetworkInfo {
        static INFO: OnceLock<NetworkInfo> = OnceLock::new();
        INFO.get_or_init(network)
    }
    fn start_result(&self) -> StartResult {
        StartResult::Resumed
    }
    fn send_unicast<'a>(&'a self, _: Unicast<'a>) -> BoxFuture<'a, AdapterResult<Delivery>> {
        unreachable!("no frames to the network")
    }
    fn permit_join(&self, _: u8, _: JoinScope) -> BoxFuture<'_, AdapterResult<()>> {
        Box::pin(async { Ok(()) })
    }
    fn add_install_code(&self, _: Ieee, _: Vec<u8>, _: bool) -> BoxFuture<'_, AdapterResult<()>> {
        Box::pin(async { Ok(()) })
    }
    fn backup(&self, _: Vec<Ieee>) -> BoxFuture<'_, AdapterResult<CoordinatorBackup>> {
        Box::pin(async { Err(anyhow::anyhow!("no backup").into()) })
    }
    fn set_channel_inter_pan(&self, channel: u8) -> BoxFuture<'_, AdapterResult<()>> {
        *self.channel.lock() = channel;
        self.call(Call::Channel(channel))
    }
    fn restore_channel_inter_pan(&self) -> BoxFuture<'_, AdapterResult<()>> {
        self.call(Call::Restore)
    }
    fn send_inter_pan_unicast<'a>(
        &'a self,
        to: Ieee,
        cluster: u16,
        zcl: &'a [u8],
    ) -> BoxFuture<'a, AdapterResult<()>> {
        assert_eq!(cluster, TOUCHLINK);
        self.call(Call::Unicast(to, zcl.to_vec()))
    }
    fn send_inter_pan_broadcast<'a>(
        &'a self,
        cluster: u16,
        zcl: &'a [u8],
    ) -> BoxFuture<'a, AdapterResult<()>> {
        assert_eq!(cluster, TOUCHLINK);
        let answer = self.devices.get(&self.channel.lock()).copied();
        if let (Some(source), Some(core)) = (answer, self.core.get().and_then(Weak::upgrade)) {
            core.handle_event(AdapterEvent::InterPan {
                source,
                cluster,
                lqi: 200,
                data: scan_response(),
            });
        }
        self.call(Call::Broadcast(zcl.to_vec()))
    }
}

fn transaction(frame: &[u8]) -> [u8; 4] {
    frame[3..7].try_into().unwrap()
}

/// herdsman's frames: frame control 0x11 (cluster specific, no default response), sequence 0.
#[test]
fn frames_are_herdsmans() {
    let scan = ScanRequest {
        transaction_id: 0x0403_0201,
        zigbee_information: 4,
        touchlink_information: 18,
    };
    assert_eq!(
        inter_pan_frame(&scan),
        [0x11, 0, 0x00, 1, 2, 3, 4, 0x04, 0x12]
    );
    assert_eq!(
        inter_pan_frame(&identify_request(0x0403_0201)),
        [0x11, 0, 0x06, 1, 2, 3, 4, 0xff, 0xff]
    );
    let reset = ResetToFactoryNew {
        transaction_id: 0x0403_0201,
    };
    assert_eq!(inter_pan_frame(&reset), [0x11, 0, 0x07, 1, 2, 3, 4]);
}

#[tokio::test(start_paused = true)]
async fn scan_tries_every_channel_and_restores_the_channel() {
    let radio = Radio::with(&[(15, A), (20, B)]);
    let core = radio.core();
    let start = Instant::now();

    let found = core.touchlink_scan().await.unwrap();

    let expected = [
        TouchlinkDevice {
            ieee: A,
            channel: 15,
        },
        TouchlinkDevice {
            ieee: B,
            channel: 20,
        },
    ];
    assert_eq!(found, expected);
    let calls = radio.calls();
    let channels: Vec<_> = (calls.iter())
        .filter_map(|c| match c {
            Call::Channel(ch) => Some(*ch),
            _ => None,
        })
        .collect();
    assert_eq!(channels, SCAN_CHANNELS);
    assert_eq!(calls.len(), 2 * 16 + 1);
    assert_eq!(calls.last(), Some(&Call::Restore));
    assert!(matches!(&calls[1], Call::Broadcast(f) if f[..3] == [0x11, 0, 0x00]));
    // 14 channels without an answer wait 500 ms each
    assert_eq!(start.elapsed(), Duration::from_millis(14 * 500));
    assert!(!core.lock().session.touchlink_running());
}

#[tokio::test(start_paused = true)]
async fn identify_scans_the_channel_then_identifies_with_the_same_transaction() {
    let radio = Radio::with(&[(25, A)]);
    let core = radio.core();

    core.touchlink_identify(A, 25).await.unwrap();

    let calls = radio.calls();
    let [
        Call::Channel(25),
        Call::Broadcast(scan),
        Call::Unicast(A, identify),
        Call::Restore,
    ] = &calls[..]
    else {
        panic!("{calls:?}");
    };
    assert_eq!(identify[..3], [0x11, 0, 0x06]);
    assert_eq!(identify[7..], [0xff, 0xff]);
    assert_eq!(transaction(scan), transaction(identify));
}

#[tokio::test(start_paused = true)]
async fn identify_fails_without_an_answer_and_still_restores() {
    let radio = Radio::with(&[]);
    let core = radio.core();

    let err = core.touchlink_identify(A, 11).await.unwrap_err();

    assert_eq!(
        err.to_string(),
        "Inter-PAN touchlink response: timeout after 0.5s"
    );
    assert_eq!(radio.calls().last(), Some(&Call::Restore));
    assert!(!core.lock().session.touchlink_running());
}

#[tokio::test(start_paused = true)]
async fn factory_reset_waits_two_seconds_after_identify() {
    let radio = Radio::with(&[(11, A)]);
    let core = radio.core();
    let start = Instant::now();

    assert!(core.touchlink_factory_reset(A, 11).await.unwrap());

    let calls = radio.calls();
    let [
        _,
        Call::Broadcast(scan),
        Call::Unicast(A, _),
        Call::Unicast(A, reset),
        Call::Restore,
    ] = &calls[..]
    else {
        panic!("{calls:?}");
    };
    assert_eq!(reset[..3], [0x11, 0, 0x07]);
    assert_eq!(transaction(scan), transaction(reset));
    assert_eq!(start.elapsed(), Duration::from_secs(2));
}

#[tokio::test(start_paused = true)]
async fn factory_reset_first_resets_the_first_device_that_answers() {
    let radio = Radio::with(&[(20, A), (25, B)]);
    let core = radio.core();

    assert!(core.touchlink_factory_reset_first().await.unwrap());

    let calls = radio.calls();
    // channels 11 and 15 don't answer; 20 does, and the scan stops there
    assert_eq!(
        calls[..5],
        [
            Call::Channel(11),
            Call::Broadcast(calls[1].clone().broadcast()),
            Call::Channel(15),
            Call::Broadcast(calls[3].clone().broadcast()),
            Call::Channel(20),
        ]
    );
    assert!(matches!(&calls[6], Call::Unicast(A, f) if f[2] == 0x06));
    assert!(matches!(&calls[7], Call::Unicast(A, f) if f[2] == 0x07));
    assert_eq!(calls[8..], [Call::Restore]);
}

#[tokio::test(start_paused = true)]
async fn factory_reset_first_without_an_answer_is_false() {
    let radio = Radio::with(&[]);
    let core = radio.core();

    assert!(!core.touchlink_factory_reset_first().await.unwrap());
    assert_eq!(radio.calls().len(), 2 * 16 + 1);
}

#[tokio::test(start_paused = true)]
async fn one_operation_at_a_time_and_stop_restores_a_cancelled_one() {
    let radio = Radio::with(&[]);
    let core = radio.core();
    // an operation that was cancelled before its end
    assert!(core.lock().session.start_touchlink());

    let err = core.touchlink_scan().await.unwrap_err();
    assert_eq!(err.to_string(), "Touchlink operation already in progress");
    assert!(radio.calls().is_empty());

    core.stop_touchlink().await;
    assert_eq!(radio.calls(), [Call::Restore]);
    assert!(!core.lock().session.touchlink_running());
    core.stop_touchlink().await;
    assert_eq!(radio.calls(), [Call::Restore], "nothing to restore");
}

/// herdsman-converters' `philips_hue_factory_reset`: Signify's `hueResetRequest` on every
/// channel, a second apart.
#[tokio::test(start_paused = true)]
async fn hue_reset_is_broadcast_on_every_channel() {
    let radio = Radio::with(&[]);
    let core = radio.core();
    let start = Instant::now();

    (core.touchlink_hue_reset(0xdddd_dddd_dddd_ddd1, &[0x0012_3456, 0x00ab_cdef]))
        .await
        .unwrap();

    let mut frame = vec![0x15, 0x0b, 0x10, 0x00, 0x00, 0xd1];
    frame.extend_from_slice(&[0xdd; 7]);
    frame.extend_from_slice(&[2, 0x56, 0x34, 0x12, 0x00, 0xef, 0xcd, 0xab, 0x00]);
    let mut expected = vec![];
    for channel in SCAN_CHANNELS {
        expected.extend([Call::Channel(channel), Call::Broadcast(frame.clone())]);
    }
    expected.push(Call::Restore);
    assert_eq!(radio.calls(), expected);
    assert_eq!(start.elapsed(), Duration::from_secs(16));
    assert!(!core.lock().session.touchlink_running());
}

#[tokio::test(start_paused = true)]
async fn hue_reset_waits_for_another_touchlink_operation() {
    let radio = Radio::with(&[]);
    let core = radio.core();
    assert!(core.lock().session.start_touchlink());

    let err = core.touchlink_hue_reset(1, &[1]).await.unwrap_err();
    assert_eq!(err.to_string(), "Touchlink operation already in progress");
    assert!(radio.calls().is_empty());
}

/// herdsman `sendRaw` with `interPan`, on the channel the radio is on (0 here).
fn raw_inter_pan(to: Option<Ieee>, command: &str, payload: serde_json::Value) -> crate::RawZcl {
    crate::RawZcl {
        destination: crate::RawDestination::InterPan {
            to,
            timeout: Duration::from_secs(10),
        },
        src_endpoint: 1,
        profile: 0x0104,
        cluster: "touchlink".into(),
        cluster_specific: true,
        server_to_client: false,
        disable_default_response: true,
        manufacturer_code: None,
        tsn: Some(0),
        command: command.into(),
        payload,
        disable_response: false,
    }
}

#[tokio::test(start_paused = true)]
async fn a_raw_inter_pan_broadcast_returns_the_response() {
    let radio = Radio::with(&[(0, A)]);
    let core = radio.core();
    let scan = serde_json::json!({"transactionID": 0x0403_0201, "zigbeeInformation": 4, "touchlinkInformation": 18});

    let reply = core
        .send_raw_zcl(&raw_inter_pan(None, "scanRequest", scan))
        .await
        .unwrap();

    let Some(crate::RawReply::InterPan(reply)) = reply else {
        panic!("{reply:?}");
    };
    assert_eq!(
        (reply.source, reply.cluster, reply.lqi),
        (A, TOUCHLINK, 200)
    );
    assert_eq!(reply.frame.header.command, 0x01);
    let broadcast = Call::Broadcast(vec![0x11, 0, 0x00, 1, 2, 3, 4, 0x04, 0x12]);
    assert_eq!(radio.calls(), [broadcast], "no channel change, no lock");
}

#[tokio::test(start_paused = true)]
async fn a_raw_inter_pan_frame_to_a_device_or_without_response() {
    let radio = Radio::with(&[]);
    let core = radio.core();
    let identify = serde_json::json!({"transactionID": 1, "duration": 5});

    let to_a = raw_inter_pan(Some(A), "identifyRequest", identify.clone());
    assert!(core.send_raw_zcl(&to_a).await.unwrap().is_none());
    let mut quiet = raw_inter_pan(None, "identifyRequest", identify.clone());
    quiet.disable_response = true;
    assert!(core.send_raw_zcl(&quiet).await.unwrap().is_none());
    let frame = vec![0x11, 0, 0x06, 1, 0, 0, 0, 5, 0];
    assert_eq!(
        radio.calls(),
        [Call::Unicast(A, frame.clone()), Call::Broadcast(frame)]
    );

    let waits = raw_inter_pan(None, "identifyRequest", identify);
    let err = core.send_raw_zcl(&waits).await.unwrap_err();
    assert_eq!(
        err.to_string(),
        "Command 'identifyRequest' has no response, cannot wait for response."
    );
}

#[tokio::test(start_paused = true)]
async fn a_raw_inter_pan_broadcast_times_out() {
    let radio = Radio::with(&[]);
    let core = radio.core();
    let scan =
        serde_json::json!({"transactionID": 1, "zigbeeInformation": 4, "touchlinkInformation": 18});
    let start = Instant::now();

    let err = (core.send_raw_zcl(&raw_inter_pan(None, "scanRequest", scan)))
        .await
        .unwrap_err();
    assert_eq!(
        err.to_string(),
        "Inter-PAN scanRequest response: timeout after 10s"
    );
    assert_eq!(start.elapsed(), Duration::from_secs(10));
}

/// herdsman's deCONZ adapter: the first call fails, and so does the restore.
#[tokio::test(start_paused = true)]
async fn an_adapter_without_inter_pan_is_not_supported() {
    let radio = Radio {
        unsupported: true,
        ..Radio::default()
    };
    let core = radio.core();

    let err = core.touchlink_scan().await.unwrap_err();
    assert_eq!(err.to_string(), "not supported");
    assert!(!core.lock().session.touchlink_running());
}

impl Call {
    fn broadcast(self) -> Vec<u8> {
        match self {
            Call::Broadcast(f) => f,
            other => panic!("{other:?}"),
        }
    }
}
