//! The Z-Stack requests of herdsman's zstack adapter for Touchlink, against a fake NCP that
//! accepts every request.

use std::sync::Arc;

use parking_lot::Mutex;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::mpsc;
use tokio::time::Instant;
use zigbee_znp::client::{ClientConfig, Znp};
use zigbee_znp::frame::{Decoded, Decoder, Frame, Kind};
use zigbee_znp::{IncomingMsg, Indication};

use super::*;
use crate::znp::send::Confirms;
use crate::{Adapter, AdapterEvent, JoinScope, NetworkInfo, StartResult, Unicast};

const BULB: Ieee = Ieee(0x0017_8801_0000_00aa);

/// The requests the fake NCP got, after the start (ping, version).
type Requests = Arc<Mutex<Vec<Request>>>;

/// A Z-Stack 3.x.0 NCP answering every request with success.
async fn fake_ncp(mut io: tokio::io::DuplexStream, requests: Requests) {
    let mut decoder = Decoder::new();
    let mut buf = [0; 512];
    while let Ok(n @ 1..) = io.read(&mut buf).await {
        for decoded in decoder.push(&buf[..n]) {
            let Decoded::Frame(frame) = decoded else {
                continue;
            };
            let request = Request::decode(&frame).expect("a known request");
            let data = match request {
                Request::SysVersion => vec![2, 1, 2, 7, 1],
                Request::SysPing => vec![0, 0],
                other => {
                    requests.lock().push(other);
                    vec![0]
                }
            };
            let srsp = Frame::new(Kind::Srsp, frame.subsystem, frame.id, data);
            io.write_all(&srsp.encode().unwrap()).await.unwrap();
        }
    }
}

async fn adapter() -> (ZnpAdapter, Requests) {
    let (host, ncp) = tokio::io::duplex(4096);
    let requests = Requests::default();
    tokio::spawn(fake_ncp(ncp, requests.clone()));
    let config = ClientConfig {
        skip_bootloader: false,
        bootloader_delay: Duration::ZERO,
        ..ClientConfig::default()
    };
    let (znp, _events) = Znp::start(host, config).await.unwrap();
    let adapter = ZnpAdapter {
        znp,
        product: 1,
        trans_id: 1.into(),
        confirms: Confirms::default(),
        inter_pan: crate::InterPanLock::default(),
        inter_pan_registered: false.into(),
        info: NetworkInfo {
            pan_id: 0x1a62,
            extended_pan_id: "0xdddddddddddddddd".into(),
            channel: 11,
            ieee: Ieee(0x0012_4b00_1122_3344),
            firmware: "test".into(),
            coordinator_type: "zStack3x0",
        },
        start_result: StartResult::Resumed,
        backup_path: std::path::PathBuf::new(),
    };
    (adapter, requests)
}

fn ctl(cmd: u8, data: &[u8]) -> Request {
    Request::AfInterPanCtl {
        cmd,
        data: data.to_vec(),
    }
}

#[tokio::test(start_paused = true)]
async fn the_inter_pan_endpoint_is_registered_once_and_the_restore_pauses() {
    let (adapter, requests) = adapter().await;
    Adapter::set_channel_inter_pan(&adapter, 11).await.unwrap();
    Adapter::set_channel_inter_pan(&adapter, 15).await.unwrap();
    let start = Instant::now();
    Adapter::restore_channel_inter_pan(&adapter).await.unwrap();

    assert_eq!(start.elapsed(), Duration::from_secs(3));
    let expected = [ctl(1, &[11]), ctl(2, &[12]), ctl(1, &[15]), ctl(0, &[])];
    assert_eq!(*requests.lock(), expected);
}

#[tokio::test(start_paused = true)]
async fn inter_pan_frames_go_from_endpoint_12_to_any_pan() {
    let (adapter, requests) = adapter().await;
    let zcl = [0x11, 0x00, 0x06, 1, 2, 3, 4, 0xff, 0xff];
    Adapter::send_inter_pan_unicast(&adapter, BULB, 0x1000, &zcl)
        .await
        .unwrap();
    Adapter::send_inter_pan_broadcast(&adapter, 0x1000, &zcl)
        .await
        .unwrap();

    let request = |addr_mode, destination, trans_id| Request::AfDataRequestExt {
        addr_mode,
        destination,
        destination_endpoint: 0xfe,
        destination_pan: 0xffff,
        source_endpoint: 12,
        cluster: 0x1000,
        trans_id,
        options: 0,
        radius: 30,
        data: zcl.to_vec(),
    };
    let expected = [request(3, BULB.0, 1), request(2, 0xffff, 2)];
    assert_eq!(*requests.lock(), expected);
}

/// herdsman `checkInterpanLock`: from setting the channel until it is restored.
#[tokio::test(start_paused = true)]
async fn the_network_waits_for_the_channel_to_be_restored() {
    let (adapter, _) = adapter().await;
    Adapter::set_channel_inter_pan(&adapter, 20).await.unwrap();

    let err = Adapter::permit_join(&adapter, 10, JoinScope::Router).await;
    assert_eq!(err.unwrap_err().to_string(), LOCKED);
    let unicast = Unicast {
        nwk: 0x1234,
        profile: 0x0104,
        cluster: 6,
        src_endpoint: 1,
        dst_endpoint: 1,
        payload: &[0x01, 0x00, 0x01],
        expects_response: true,
        disable_recovery: false,
    };
    let err = Adapter::send_unicast(&adapter, unicast).await;
    assert_eq!(err.unwrap_err().to_string(), LOCKED);

    Adapter::restore_channel_inter_pan(&adapter).await.unwrap();
    Adapter::permit_join(&adapter, 0, JoinScope::Router)
        .await
        .unwrap();
}

#[tokio::test]
async fn a_touchlink_frame_from_an_ieee_address_is_inter_pan() {
    let incoming = |cluster| {
        Indication::Incoming(Box::new(IncomingMsg {
            group: 0,
            cluster,
            source: 0xfffe,
            source_ieee: Some(zigbee_primitives::Ieee(BULB.0)),
            source_endpoint: 0xfe,
            destination_endpoint: 12,
            broadcast: false,
            lqi: 150,
            secured: false,
            timestamp: 0,
            tsn: 0,
            data: vec![0x19, 0x00, 0x01],
            last_hop: None,
            extended: true,
        }))
    };
    let (tx, mut rx) = mpsc::channel(4);
    let confirms = Confirms::default();
    super::super::forward(incoming(0x1000), &tx, &confirms).await;
    super::super::forward(incoming(0x0006), &tx, &confirms).await;
    drop(tx);

    let Some(AdapterEvent::InterPan {
        source,
        cluster,
        lqi,
        data,
    }) = rx.recv().await
    else {
        panic!("an inter-PAN frame");
    };
    assert_eq!((source, cluster, lqi), (BULB, 0x1000, 150));
    assert_eq!(data, [0x19, 0x00, 0x01]);
    assert!(rx.recv().await.is_none(), "another cluster is dropped");
}
