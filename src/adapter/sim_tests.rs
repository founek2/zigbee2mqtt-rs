//! Startup tests against a simulated EmberZNet 7.4 NCP (EZSP v13).
//!
//! The simulator speaks real ASH + EZSP bytes (using rsezsp's codec), so these tests cover the
//! actual encodings as well as zigbee-herdsman's network decision logic.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use rsezsp::ash::{AshFrame, Decoded, Decoder, encode};
use rsezsp::ezsp::{HeaderFormat, frame};
use rsezsp::transport::{Transport, TransportError};

use super::backup::CoordinatorBackup;
use super::*;
use crate::config::NetworkSettings;

const NCP_EUI64: [u8; 8] = [0x08, 0x07, 0x06, 0x05, 0x04, 0x03, 0x02, 0x01]; // wire order

#[derive(Clone, Debug, PartialEq)]
struct SimNetwork {
    pan_id: u16,
    ext_pan_id: [u8; 8],
    channel: u8,
    network_key: [u8; 16],
    tc_link_key: [u8; 16],
    frame_counter: u32,
}

#[derive(Default)]
struct SimState {
    network: Option<SimNetwork>,
    /// Security state given by `setInitialSecurityState`, used by the next `formNetwork`.
    pending_security: Option<([u8; 16], [u8; 16])>,
    pending_frame_counter: u32,
    /// Every command received: (frame id, parameters).
    log: Vec<(u16, Vec<u8>)>,
    /// A simulated device implementing the OTA client.
    ota_device: Option<SimOtaDevice>,
}

/// An OTA client (genOta) behind the simulated NCP: answers Image Notify with a Query Next Image
/// Request and downloads an offered image block by block.
#[derive(Debug, Default)]
struct SimOtaDevice {
    nwk: u16,
    ieee: u64,
    manufacturer_code: u16,
    image_type: u16,
    file_version: u32,
    tsn: u8,
    image_size: u32,
    new_version: u32,
    received: Vec<u8>,
    /// status of the last query response / upgrade end
    finished: Option<u8>,
}

impl SimOtaDevice {
    fn zcl(&mut self, command: u8, payload: &[u8]) -> Vec<u8> {
        self.tsn = self.tsn.wrapping_add(1);
        // cluster specific, client -> server, no default response
        let mut f = vec![0x11, self.tsn, command];
        f.extend_from_slice(payload);
        f
    }

    fn ids(&self, version: u32) -> Vec<u8> {
        let mut p = self.manufacturer_code.to_le_bytes().to_vec();
        p.extend_from_slice(&self.image_type.to_le_bytes());
        p.extend_from_slice(&version.to_le_bytes());
        p
    }

    fn block_request(&mut self) -> Vec<u8> {
        let mut p = vec![0x00];
        p.extend(self.ids(self.new_version));
        p.extend_from_slice(&(self.received.len() as u32).to_le_bytes());
        p.push(48); // maximum data size
        self.zcl(0x03, &p)
    }

    /// genBasic read of `dateCode` / `swBuildId` (the version depends on the installed firmware).
    fn read_basic(&mut self, frame: &[u8]) -> Vec<(u16, u16, Vec<u8>)> {
        let (tsn, command, attrs) = (frame[1], frame[2], &frame[3..]);
        if command != 0x00 {
            return vec![];
        }
        let mut rsp = vec![0x18, tsn, 0x01]; // global, server -> client, read attributes response
        for id in attrs.chunks(2).map(|c| u16::from_le_bytes([c[0], c[1]])) {
            let value = match id {
                0x0006 => "20250101".to_string(),
                0x4000 => format!("{}.0.0", self.file_version >> 12),
                _ => continue,
            };
            rsp.extend_from_slice(&id.to_le_bytes());
            rsp.extend_from_slice(&[0x00, 0x42, value.len() as u8]);
            rsp.extend_from_slice(value.as_bytes());
        }
        vec![(0x0104, 0x0000, rsp)]
    }

    /// Handles a ZCL frame from the coordinator, returns `(profile, cluster, frame)` to send back.
    fn handle(&mut self, frame: &[u8]) -> Vec<(u16, u16, Vec<u8>)> {
        let manufacturer_specific = frame[0] & 0x04 != 0;
        let at = if manufacturer_specific { 3 } else { 1 };
        let (command, p) = (frame[at + 1], &frame[at + 2..]);
        let ota = |f: Vec<u8>| vec![(0x0104, 0x0019, f)];
        match command {
            0x00 => {
                let mut q = vec![0x00];
                q.extend(self.ids(self.file_version));
                ota(self.zcl(0x01, &q))
            }
            0x02 if p[0] == 0x00 => {
                self.new_version = u32::from_le_bytes(p[5..9].try_into().unwrap());
                self.image_size = u32::from_le_bytes(p[9..13].try_into().unwrap());
                ota(self.block_request())
            }
            0x02 => {
                self.finished = Some(p[0]);
                vec![]
            }
            0x05 if p[0] == 0x00 => {
                let offset = u32::from_le_bytes(p[9..13].try_into().unwrap()) as usize;
                let size = p[13] as usize;
                assert_eq!(offset, self.received.len(), "blocks arrive in order");
                self.received.extend_from_slice(&p[14..14 + size]);
                if (self.received.len() as u32) < self.image_size {
                    ota(self.block_request())
                } else {
                    let mut e = vec![0x00];
                    e.extend(self.ids(self.new_version));
                    ota(self.zcl(0x06, &e))
                }
            }
            0x07 => {
                // new firmware running: device announce
                self.finished = Some(0x00);
                self.file_version = self.new_version;
                let mut a = vec![0x01];
                a.extend_from_slice(&self.nwk.to_le_bytes());
                a.extend_from_slice(&self.ieee.to_le_bytes());
                a.push(0x8e);
                vec![(0x0000, 0x0013, a)]
            }
            _ => vec![],
        }
    }
}

#[derive(Clone)]
struct SimNcp {
    state: Arc<Mutex<SimState>>,
    decoder: Arc<Mutex<Decoder>>,
    out: Arc<Mutex<VecDeque<Vec<u8>>>>,
    frame_num: Arc<Mutex<u8>>,
    /// ack number of the last host frame (for frames the simulator sends on its own)
    last_ack: Arc<Mutex<u8>>,
}

impl SimNcp {
    fn new(network: Option<SimNetwork>) -> Self {
        Self {
            state: Arc::new(Mutex::new(SimState {
                network,
                ..Default::default()
            })),
            decoder: Arc::new(Mutex::new(Decoder::new())),
            out: Arc::new(Mutex::new(VecDeque::new())),
            frame_num: Arc::new(Mutex::new(0)),
            last_ack: Arc::new(Mutex::new(0)),
        }
    }

    /// A message from a device that the host did not ask for (incomingMessageHandler).
    fn inject(&self, sender: u16, profile: u16, cluster: u16, frame: &[u8]) {
        let mut cb = vec![0x00];
        cb.extend_from_slice(&profile.to_le_bytes());
        cb.extend_from_slice(&cluster.to_le_bytes());
        cb.extend_from_slice(&[1, 1, 0, 0, 0, 0, 0, 200, 0xc0]);
        cb.extend_from_slice(&sender.to_le_bytes());
        cb.extend_from_slice(&[0xff, 0xff, frame.len() as u8]);
        cb.extend_from_slice(frame);
        let ack = *self.last_ack.lock().unwrap();
        self.callback(0x0045, cb, ack);
    }

    fn log(&self) -> Vec<(u16, Vec<u8>)> {
        self.state.lock().unwrap().log.clone()
    }

    fn sent(&self, id: u16) -> Vec<Vec<u8>> {
        self.log()
            .into_iter()
            .filter(|(f, _)| *f == id)
            .map(|(_, p)| p)
            .collect()
    }

    fn push(&self, f: AshFrame) {
        self.out.lock().unwrap().push_back(encode(&f).unwrap());
    }

    fn push_data(&self, payload: Vec<u8>, ack_num: u8) {
        let mut n = self.frame_num.lock().unwrap();
        self.push(AshFrame::Data {
            frame_num: *n,
            ack_num,
            retransmit: false,
            payload,
        });
        *n = (*n + 1) & 7;
    }

    fn respond(&self, seq: u8, id: u16, params: Vec<u8>, ack: u8) {
        let mut p = vec![seq, 0x80, 0x01];
        p.extend_from_slice(&id.to_le_bytes());
        p.extend(params);
        self.push_data(p, ack);
    }

    fn callback(&self, id: u16, params: Vec<u8>, ack: u8) {
        let mut p = vec![0x00, 0x90, 0x01];
        p.extend_from_slice(&id.to_le_bytes());
        p.extend(params);
        self.push_data(p, ack);
    }

    fn network_params(n: &SimNetwork) -> Vec<u8> {
        let mut v = vec![0x00, 0x01]; // status OK, coordinator
        v.extend_from_slice(&n.ext_pan_id);
        v.extend_from_slice(&n.pan_id.to_le_bytes());
        v.extend_from_slice(&[5, n.channel, 0]);
        v.extend_from_slice(&0u16.to_le_bytes());
        v.push(0); // nwk update id
        v.extend_from_slice(&(1u32 << n.channel).to_le_bytes());
        v
    }

    /// Answers one EZSP command like EmberZNet 7.4 would.
    fn handle(&self, payload: &[u8], ack: u8) {
        // the very first frame is the legacy-format version command
        if payload.len() == 4 && payload[1] == 0x00 && payload[2] == 0x00 {
            self.push_data(vec![payload[0], 0x80, 0x00, 13, 2, 0x40, 0x74], ack);
            return;
        }
        let f = frame::parse(payload, HeaderFormat::Extended).unwrap();
        let (seq, id, params) = (f.sequence, f.frame_id.0, f.parameters.to_vec());
        self.state.lock().unwrap().log.push((id, params.clone()));
        let ok = vec![0x00];
        let ok32 = vec![0, 0, 0, 0];
        let mut st = self.state.lock().unwrap();
        match id {
            0x0000 => self.respond(seq, id, vec![13, 2, 0x40, 0x74], ack),
            0x0015 | 0x006b => self.respond(seq, id, vec![], ack),
            0x0017 => match st.network {
                Some(_) => {
                    self.respond(seq, id, ok, ack);
                    self.callback(0x0019, vec![0x90], ack);
                }
                None => self.respond(seq, id, vec![0x93], ack),
            },
            0x0028 => {
                let p = st.network.as_ref().map_or_else(
                    || vec![0x93, 0x00].into_iter().chain([0; 20]).collect(),
                    Self::network_params,
                );
                self.respond(seq, id, p, ack);
            }
            0x0114 => {
                // exportKey: context[0] = key type (1 network, 2 TC link)
                let n = st.network.clone().expect("network");
                let mut p = if params[0] == 1 {
                    n.network_key.to_vec()
                } else {
                    n.tc_link_key.to_vec()
                };
                p.extend(ok32);
                self.respond(seq, id, p, ack);
            }
            0x0116 => {
                let n = st.network.clone().expect("network");
                let mut p = ok32;
                p.extend_from_slice(&[1, 0, 0, 0]);
                p.extend_from_slice(&n.frame_counter.to_le_bytes());
                self.respond(seq, id, p, ack);
            }
            0x0020 => {
                st.network = None;
                self.respond(seq, id, ok, ack);
                self.callback(0x0019, vec![0x91], ack);
            }
            0x0068 => {
                // bitmask u16, preconfigured key, network key, ...
                let tclk: [u8; 16] = params[2..18].try_into().unwrap();
                let nk: [u8; 16] = params[18..34].try_into().unwrap();
                st.pending_security = Some((tclk, nk));
                self.respond(seq, id, ok, ack);
            }
            0x00ab if params[0] == 7 => self.respond(seq, id, vec![0x70], ack), // EmberZNet 7.4.1 rejects STACK_TOKEN_WRITING
            0x00ab => {
                if params[0] == 35 {
                    st.pending_frame_counter = u32::from_le_bytes(params[2..6].try_into().unwrap());
                }
                self.respond(seq, id, ok, ack);
            }
            0x001e => {
                let (tc_link_key, network_key) = st
                    .pending_security
                    .take()
                    .expect("security state set before forming");
                st.network = Some(SimNetwork {
                    ext_pan_id: params[0..8].try_into().unwrap(),
                    pan_id: u16::from_le_bytes([params[8], params[9]]),
                    channel: params[11],
                    network_key,
                    tc_link_key,
                    frame_counter: st.pending_frame_counter,
                });
                self.respond(seq, id, ok, ack);
                self.callback(0x0019, vec![0x90], ack);
            }
            0x0026 => self.respond(seq, id, NCP_EUI64.to_vec(), ack),
            0x005a => self.respond(seq, id, 5000u32.to_le_bytes().to_vec(), ack),
            0x0111 => self.respond(seq, id, ok32, ack),
            0x0034 => {
                self.respond(seq, id, vec![0x00, 0x42], ack);
                // type u8, destination u16, APS frame (11 bytes), tag u8 (EZSP 13), length u8, message
                let (dest, cluster) = (
                    u16::from_le_bytes([params[1], params[2]]),
                    u16::from_le_bytes([params[5], params[6]]),
                );
                let message = params[16..16 + params[15] as usize].to_vec();
                if let Some(dev) = st
                    .ota_device
                    .as_mut()
                    .filter(|d| d.nwk == dest && (cluster == 0x0019 || cluster == 0x0000))
                {
                    let nwk = dev.nwk;
                    let replies = if cluster == 0x0000 {
                        dev.read_basic(&message)
                    } else {
                        dev.handle(&message)
                    };
                    for (profile, cluster, frame) in replies {
                        // incomingMessageHandler: type, APS frame, lqi, rssi, sender, binding / address index, message
                        let mut cb = vec![0x00];
                        cb.extend_from_slice(&profile.to_le_bytes());
                        cb.extend_from_slice(&cluster.to_le_bytes());
                        let ep = u8::from(profile != 0);
                        cb.extend_from_slice(&[ep, ep, 0, 0, 0, 0, 0, 200, 0xc0]);
                        cb.extend_from_slice(&nwk.to_le_bytes());
                        cb.extend_from_slice(&[0xff, 0xff, frame.len() as u8]);
                        cb.extend_from_slice(&frame);
                        self.callback(0x0045, cb, ack);
                    }
                }
            }
            0x0036 => self.respond(seq, id, vec![0x00, 0x42], ack),
            _ => self.respond(seq, id, ok, ack), // single status OK
        }
    }
}

impl Transport for SimNcp {
    async fn write(&mut self, data: &[u8]) -> Result<(), TransportError> {
        let decoded = self.decoder.lock().unwrap().feed(data);
        for d in decoded {
            match d {
                Decoded::Frame(AshFrame::Rst) => self.push(AshFrame::RstAck {
                    version: 2,
                    reset_code: 0x0b,
                }),
                Decoded::Frame(AshFrame::Data {
                    frame_num, payload, ..
                }) => {
                    let ack = (frame_num + 1) & 7;
                    *self.last_ack.lock().unwrap() = ack;
                    self.push(AshFrame::Ack {
                        ack_num: ack,
                        not_ready: false,
                    });
                    self.handle(&payload, ack);
                }
                _ => {}
            }
        }
        Ok(())
    }

    async fn read(&mut self) -> Result<Vec<u8>, TransportError> {
        loop {
            if let Some(b) = self.out.lock().unwrap().pop_front() {
                return Ok(b);
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }
}

fn config() -> NetworkSettings {
    NetworkSettings {
        pan_id: 0x1a62,
        ext_pan_id: [0xdd; 8],
        network_key: [7; 16],
        channel: 11,
    }
}

fn sim_network(c: &NetworkSettings) -> SimNetwork {
    SimNetwork {
        pan_id: c.pan_id,
        ext_pan_id: c.ext_pan_id,
        channel: c.channel,
        network_key: c.network_key,
        tc_link_key: [9; 16],
        frame_counter: 1000,
    }
}

fn temp_backup(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("z2m-rs-sim-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join("coordinator_backup.json");
    let _ = std::fs::remove_file(&p);
    p
}

async fn start(sim: &SimNcp, backup: &Path) -> Adapter {
    Adapter::start_with(sim.clone(), "sim", config(), backup)
        .await
        .expect("adapter starts")
        .0
}

const LEAVE: u16 = 0x0020;
const FORM: u16 = 0x001e;

#[tokio::test]
async fn matching_network_is_resumed() {
    let sim = SimNcp::new(Some(sim_network(&config())));
    let a = start(&sim, &temp_backup("resume")).await;
    assert_eq!(a.start_result, StartResult::Resumed);
    assert!(sim.sent(LEAVE).is_empty() && sim.sent(FORM).is_empty());
    assert_eq!(a.info.pan_id, 0x1a62);
    assert_eq!(a.info.ieee, "0x0102030405060708");
    assert_eq!(a.info.extended_pan_id, "0xdddddddddddddddd");
    assert!(a.info.firmware.contains("7.4.4"), "{}", a.info.firmware);
}

#[tokio::test]
async fn different_network_key_without_backup_resets_like_herdsman() {
    let mut n = sim_network(&config());
    n.network_key = [1; 16];
    let sim = SimNcp::new(Some(n));
    let a = start(&sim, &temp_backup("reset")).await;
    assert_eq!(a.start_result, StartResult::Reset);
    assert_eq!(sim.sent(LEAVE).len(), 1);
    let formed = sim.state.lock().unwrap().network.clone().unwrap();
    assert_eq!(
        (
            formed.pan_id,
            formed.ext_pan_id,
            formed.network_key,
            formed.channel
        ),
        (0x1a62, [0xdd; 8], [7; 16], 11)
    );
    assert_ne!(
        formed.tc_link_key, [9; 16],
        "a new random TC link key is used"
    );
    assert_eq!(formed.frame_counter, 0);
}

#[tokio::test]
async fn different_pan_with_matching_backup_restores() {
    let mut other = sim_network(&config());
    other.pan_id = 0x4444;
    let sim = SimNcp::new(Some(other));
    let path = temp_backup("restore");
    let backup = CoordinatorBackup {
        ezsp_version: 13,
        pan_id: 0x1a62,
        extended_pan_id: [0xdd; 8],
        channel: 11,
        channel_mask: vec![11],
        nwk_update_id: 0,
        network_key: [7; 16],
        network_key_sequence: 0,
        network_key_frame_counter: 123_456,
        hashed_tclk: [5; 16],
        coordinator_ieee: NCP_EUI64,
    };
    backup.save(&path).unwrap();
    let a = start(&sim, &path).await;
    assert_eq!(a.start_result, StartResult::Restored);
    let formed = sim.state.lock().unwrap().network.clone().unwrap();
    assert_eq!(
        formed.tc_link_key, [5; 16],
        "hashed TC link key from the backup"
    );
    assert_eq!(formed.frame_counter, 123_456, "NWK frame counter restored");
    assert_eq!(formed.pan_id, 0x1a62);
}

#[tokio::test]
async fn no_network_forms_from_config() {
    let sim = SimNcp::new(None);
    let a = start(&sim, &temp_backup("empty")).await;
    assert_eq!(a.start_result, StartResult::Reset);
    assert!(sim.sent(LEAVE).is_empty());
    assert_eq!(sim.sent(FORM).len(), 1);
}

#[tokio::test]
async fn permit_join_imports_well_known_transient_key() {
    let sim = SimNcp::new(Some(sim_network(&config())));
    let a = start(&sim, &temp_backup("join")).await;
    a.permit_join(254).await.unwrap();
    let import = sim.sent(0x0111);
    // v13: eui64 (wildcard), key, flags
    let mut expected = vec![0xff; 8];
    expected.extend_from_slice(b"ZigBeeAlliance09");
    expected.push(0);
    assert_eq!(import, vec![expected]);
    let policies = sim.sent(0x0055);
    assert_eq!(
        policies.last().unwrap(),
        &vec![0x00, 0x03],
        "TRUST_CENTER = ALLOW_JOINS | ALLOW_UNSECURED_REJOINS"
    );
    assert_eq!(sim.sent(0x0022), vec![vec![254]]);
    assert_eq!(
        sim.sent(0x0036).len(),
        1,
        "permit join broadcast to routers"
    );

    a.permit_join(0).await.unwrap();
    assert_eq!(sim.sent(0x006b).len(), 1, "transient keys cleared");
    assert_eq!(sim.sent(0x0055).last().unwrap(), &vec![0x00, 0x02]);
}

#[tokio::test]
async fn backup_reads_network_state() {
    let sim = SimNcp::new(Some(sim_network(&config())));
    let a = start(&sim, &temp_backup("backup")).await;
    let b = a.backup().await.unwrap();
    assert_eq!(
        (b.pan_id, b.extended_pan_id, b.channel),
        (0x1a62, [0xdd; 8], 11)
    );
    assert_eq!(b.network_key, [7; 16]);
    assert_eq!(b.hashed_tclk, [9; 16]);
    assert_eq!(b.network_key_frame_counter, 1000);
    assert_eq!(b.coordinator_ieee, NCP_EUI64);
    assert!(b.matches(&config()));
}

/// OTA check and update against the simulated device, image from an own index
/// (`ota.zigbee_ota_override_index_location`) next to configuration.yaml.
#[tokio::test]
async fn ota_check_and_update_end_to_end() {
    let dir = std::env::temp_dir().join(format!("z2m-rs-sim-{}-ota", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("ota")).unwrap();
    // image 0x1286 / 8199, version 0x2000 with 333 bytes of firmware
    let firmware: Vec<u8> = (0..333u32).map(|i| (i * 7 % 251) as u8).collect();
    let total = 56 + 6 + firmware.len() as u32;
    let mut file = vec![0x1e, 0xf1, 0xee, 0x0b, 0x00, 0x01, 56, 0, 0, 0];
    file.extend_from_slice(&0x1286u16.to_le_bytes());
    file.extend_from_slice(&8199u16.to_le_bytes());
    file.extend_from_slice(&0x2000u32.to_le_bytes());
    file.extend_from_slice(&[2, 0]);
    file.extend_from_slice(&[0u8; 32]);
    file.extend_from_slice(&total.to_le_bytes());
    file.extend_from_slice(&[0, 0]);
    file.extend_from_slice(&(firmware.len() as u32).to_le_bytes());
    file.extend_from_slice(&firmware);
    std::fs::write(dir.join("ota/zbminir2.ota"), &file).unwrap();
    // own index: local image, fields come from its header; main index unreachable on purpose
    std::fs::write(
        dir.join("ota/index.json"),
        r#"[{"url": "ota/zbminir2.ota", "releaseNotes": "test image"}]"#,
    )
    .unwrap();
    std::fs::write(
        dir.join("configuration.yaml"),
        "mqtt:\n  enabled: false\nota:\n  zigbee_ota_override_index_location: ota/index.json\n",
    )
    .unwrap();
    const IEEE: &str = "0x00124b00aaaa0001";
    std::fs::write(
        dir.join("database.db"),
        format!(
            r#"{{"id":2,"type":"Router","ieeeAddr":"{IEEE}","nwkAddr":4660,"manufName":"SONOFF","powerSource":"Mains (single phase)","modelId":"ZBMINIR2","epList":[1],"endpoints":{{"1":{{"profId":260,"epId":1,"devId":256,"inClusterList":[0,6],"outClusterList":[25],"clusters":{{}},"binds":[],"configuredReportings":[],"meta":{{}}}}}},"interviewCompleted":true,"interviewState":"SUCCESSFUL","meta":{{"configured":1}}}}"#
        ),
    )
    .unwrap();

    let sim = SimNcp::new(Some(sim_network(&config())));
    sim.state.lock().unwrap().ota_device = Some(SimOtaDevice {
        nwk: 4660,
        ieee: 0x00124b00aaaa0001,
        manufacturer_code: 0x1286,
        image_type: 8199,
        file_version: 0x1000,
        ..Default::default()
    });
    // the main zigbee-OTA index is not used offline: point the "main" index at the same file
    let (adapter, events) = Adapter::start_with(
        sim.clone(),
        "sim",
        config(),
        &dir.join("coordinator_backup.json"),
    )
    .await
    .unwrap();
    let registry = crate::devices::Registry::load_dirs(
        &[(
            crate::devices::Location::Bundled,
            crate::devices::Source::Native,
        )],
        None,
    )
    .unwrap();
    let cfg = crate::config::Config::load(&dir.join("configuration.yaml")).unwrap();
    let db = crate::database::Database::load(&dir.join("database.db")).unwrap();
    let info = adapter.info.clone();
    let ota_settings = cfg.settings.ota.clone();
    let c = std::sync::Arc::new(crate::herdsman::Controller::new(
        Some(adapter),
        info,
        registry,
        cfg,
        db,
        &dir,
    ));
    let ota = crate::services::ota::Ota::spawn(c.clone(), ota_settings, &dir, c.subscribe());
    c.spawn_event_loop(events);

    // check: version 0x1000 installed, 0x2000 in the own index
    let check = serde_json::json!({"id": IEEE, "url": "ota/index.json"});
    let r = ota
        .handle_request("device/ota_update/check", IEEE, IEEE, &check)
        .await
        .unwrap();
    assert_eq!(r["update_available"], true, "{r}");
    assert_eq!(r["release_notes"], "test image");
    assert_eq!(
        sim.state
            .lock()
            .unwrap()
            .ota_device
            .as_ref()
            .unwrap()
            .finished,
        Some(0x98),
        "query answered with NO_IMAGE_AVAILABLE"
    );
    let update = c.state(IEEE)["update"].clone();
    assert_eq!(update["state"], "available");
    assert_eq!(
        (
            update["installed_version"].as_u64(),
            update["latest_version"].as_u64()
        ),
        (Some(0x1000), Some(0x2000))
    );

    // a query the device sends on its own is answered with NO_IMAGE_AVAILABLE (no automatic update)
    sim.state
        .lock()
        .unwrap()
        .ota_device
        .as_mut()
        .unwrap()
        .finished = None;
    let mut query = vec![0x11, 0x77, 0x01, 0x00, 0x86, 0x12];
    query.extend_from_slice(&8199u16.to_le_bytes());
    query.extend_from_slice(&0x1000u32.to_le_bytes());
    sim.inject(4660, 0x0104, 0x0019, &query);
    let mut answered = None;
    for _ in 0..100 {
        answered = sim
            .sent(0x0034)
            .iter()
            .rev()
            .find(|p| {
                u16::from_le_bytes([p[5], p[6]]) == 0x0019
                    && p[16..].starts_with(&[0x19, 0x77, 0x02])
            })
            .map(|p| p[19]);
        if answered.is_some() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(
        answered,
        Some(0x98),
        "spontaneous query answered with NO_IMAGE_AVAILABLE (same sequence number)"
    );

    // update: the device downloads the whole image and announces itself with the new version
    let payload =
        serde_json::json!({"id": IEEE, "url": "ota/index.json", "image_block_response_delay": 1});
    let r = ota
        .handle_request("device/ota_update/update", IEEE, IEEE, &payload)
        .await
        .unwrap();
    assert_eq!(
        (
            r["from"]["file_version"].as_u64(),
            r["to"]["file_version"].as_u64()
        ),
        (Some(0x1000), Some(0x2000)),
        "{r}"
    );
    assert_eq!(
        (
            r["from"]["software_build_id"].as_str(),
            r["to"]["software_build_id"].as_str()
        ),
        (Some("1.0.0"), Some("2.0.0"))
    );
    assert_eq!(r["to"]["date_code"], "20250101");
    let dev = sim.state.lock().unwrap().ota_device.take().unwrap();
    assert_eq!(dev.received, file, "the device got the whole image");
    assert_eq!(dev.file_version, 0x2000);
    let update = c.state(IEEE)["update"].clone();
    assert_eq!(update["state"], "idle");
    assert_eq!(update["installed_version"].as_u64(), Some(0x2000));
    assert!(update.get("progress").is_none());
    let _ = std::fs::remove_dir_all(dir);
}
