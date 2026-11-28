//! The "herdsman" layer: device registry, interview, configure, request/response correlation,
//! converter dispatch and device state.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Map, Value as Json, json};
use tokio::sync::{mpsc, oneshot};

use crate::adapter::{Adapter, AdapterEvent, COORDINATOR_ENDPOINT, HA_PROFILE, NetworkInfo};
use crate::bridge::Bus;
use crate::config::Config;
use crate::database::{Database, DeviceRecord, EndpointRecord, interview};
use crate::devices::{Action, Definition, Meta, Payload, Registry, ZclMessage};
use std::future::Future;
use std::pin::Pin;
use crate::zcl::{self, Frame, cmd};
use crate::zdo;

const RESPONSE_TIMEOUT: Duration = Duration::from_secs(10);
const IAS_ZONE: u16 = 0x0500;
const IAS_ZONE_ID: u8 = 23;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum PendingKey {
    Zdo { nwk: u16, cluster: u16, seq: u8 },
    Zcl { nwk: u16, seq: u8 },
}

enum Response {
    Zdo(Vec<u8>),
    Zcl(Frame),
}

pub struct Inner {
    pub config: Config,
    pub db: Database,
    pub state: HashMap<String, Payload>,
    /// update time (epoch ms) of every state property, persisted in `state-v2.json`
    pub state_timestamps: crate::state::Timestamps,
    interviewing: HashSet<String>,
    state_dirty: bool,
    db_dirty: bool,
    pub permit_join_end: Option<i64>,
    last_joined: Option<String>,
}

pub struct Controller {
    pub adapter: Option<Adapter>,
    pub network: NetworkInfo,
    pub registry: Registry,
    pub bus: Arc<Bus>,
    pub inner: Mutex<Inner>,
    pub availability: crate::availability::Availability,
    pub ota: crate::ota::Ota,
    pending: Mutex<HashMap<PendingKey, oneshot::Sender<Response>>>,
    zcl_seq: AtomicU8,
    zdo_seq: AtomicU8,
    state_path: std::path::PathBuf,
}

pub fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

fn power_source(v: u64) -> &'static str {
    match v & 0x7f {
        1 => "Mains (single phase)",
        2 => "Mains (3 phase)",
        3 => "Battery",
        4 => "DC Source",
        5 => "Emergency mains constantly powered",
        6 => "Emergency mains and transfer switch",
        _ => "Unknown",
    }
}

impl Controller {
    pub fn new(
        adapter: Option<Adapter>,
        network: NetworkInfo,
        registry: Registry,
        bus: Arc<Bus>,
        config: Config,
        mut db: Database,
        state_path: std::path::PathBuf,
    ) -> Arc<Self> {
        if !db.devices.iter().any(DeviceRecord::is_coordinator) {
            let id = db.next_id();
            db.devices.insert(
                0,
                DeviceRecord {
                    id,
                    device_type: "Coordinator".into(),
                    ieee_addr: network.ieee.clone(),
                    nwk_addr: 0,
                    ep_list: vec![COORDINATOR_ENDPOINT],
                    interview_completed: true,
                    interview_state: Some(interview::SUCCESSFUL.into()),
                    ..Default::default()
                },
            );
        }
        let (state, state_timestamps) = crate::state::load(&state_path);
        Arc::new(Self {
            adapter,
            network,
            registry,
            bus,
            availability: Default::default(),
            ota: Default::default(),
            inner: Mutex::new(Inner {
                config,
                db,
                state,
                state_timestamps,
                interviewing: HashSet::new(),
                state_dirty: false,
                db_dirty: true,
                permit_join_end: None,
                last_joined: None,
            }),
            pending: Mutex::new(HashMap::new()),
            zcl_seq: AtomicU8::new(1),
            zdo_seq: AtomicU8::new(1),
            state_path,
        })
    }

    pub fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().expect("controller state poisoned")
    }

    fn adapter(&self) -> Result<&Adapter> {
        self.adapter.as_ref().ok_or_else(|| anyhow!("no coordinator adapter connected"))
    }

    pub fn definition_for(&self, dev: &DeviceRecord) -> Option<Arc<Definition>> {
        if dev.is_coordinator() || dev.interview_state() != interview::SUCCESSFUL {
            return None;
        }
        self.registry.find_device(dev)
    }

    /// Persists state and database periodically.
    pub fn spawn_persistence(self: &Arc<Self>) {
        let this = self.clone();
        tokio::spawn(async move {
            let mut tick = tokio::time::interval(Duration::from_secs(10));
            loop {
                tick.tick().await;
                this.persist();
            }
        });
    }

    pub fn persist(&self) {
        let mut inner = self.lock();
        if inner.state_dirty {
            inner.state_dirty = false;
            if let Err(e) = crate::state::save(&self.state_path, &inner.state, &inner.state_timestamps) {
                tracing::error!("Failed to write state: {e:#}");
            }
        }
        if inner.db_dirty {
            inner.db_dirty = false;
            if let Err(e) = inner.db.save() {
                tracing::error!("Failed to write database: {e}");
            }
        }
    }

    // --- sending ---------------------------------------------------------------------------

    fn register(&self, key: PendingKey) -> oneshot::Receiver<Response> {
        let (tx, rx) = oneshot::channel();
        self.pending.lock().expect("poisoned").insert(key, tx);
        rx
    }

    async fn wait(&self, key: PendingKey, rx: oneshot::Receiver<Response>, what: &str) -> Result<Response> {
        let result = tokio::time::timeout(RESPONSE_TIMEOUT, rx).await;
        self.pending.lock().expect("poisoned").remove(&key);
        match result {
            Ok(Ok(r)) => Ok(r),
            Ok(Err(_)) => bail!("{what}: request cancelled"),
            Err(_) => bail!("{what}: timeout after {}s", RESPONSE_TIMEOUT.as_secs()),
        }
    }

    async fn zdo_request(&self, nwk: u16, cluster: u16, build: impl FnOnce(u8) -> Vec<u8>) -> Result<Vec<u8>> {
        let seq = self.zdo_seq.fetch_add(1, Ordering::Relaxed);
        let key = PendingKey::Zdo { nwk, cluster: cluster | 0x8000, seq };
        let rx = self.register(key.clone());
        self.adapter()?.send_unicast(nwk, zdo::PROFILE, cluster, 0, 0, &build(seq)).await?;
        match self.wait(key, rx, &format!("ZDO {cluster:#06x} to {nwk:#06x}")).await? {
            Response::Zdo(d) => Ok(d),
            Response::Zcl(_) => unreachable!("zdo key"),
        }
    }

    /// Directory of configuration.yaml, database, state, backups.
    pub fn data_dir(&self) -> std::path::PathBuf {
        self.state_path.parent().map(std::path::Path::to_path_buf).unwrap_or_default()
    }

    /// herdsman `endpoint.commandResponse`: a cluster specific server -> client command (with the
    /// sequence number of the request it answers), no default response requested.
    pub async fn send_zcl_response(&self, nwk: u16, endpoint: u8, cluster: u16, command: u8, tsn: Option<u8>, payload: Vec<u8>) -> Result<()> {
        let seq = tsn.unwrap_or_else(|| self.zcl_seq.fetch_add(1, Ordering::Relaxed));
        let f = Frame {
            header: zcl::Header { cluster_specific: true, manufacturer_code: None, server_to_client: true, disable_default_response: true, seq, command },
            payload,
        };
        self.adapter()?.send_unicast(nwk, HA_PROFILE, cluster, COORDINATOR_ENDPOINT, endpoint, &f.encode()).await
    }

    /// A default response (success) to a client -> server command.
    pub async fn send_default_response(&self, nwk: u16, endpoint: u8, cluster: u16, command: u8, tsn: u8) -> Result<()> {
        let f = Frame {
            header: zcl::Header {
                cluster_specific: false,
                manufacturer_code: None,
                server_to_client: true,
                disable_default_response: true,
                seq: tsn,
                command: cmd::DEFAULT_RSP,
            },
            payload: vec![command, 0x00],
        };
        self.adapter()?.send_unicast(nwk, HA_PROFILE, cluster, COORDINATOR_ENDPOINT, endpoint, &f.encode()).await
    }

    /// Sends a ZCL frame and optionally waits for the matching response (same sequence number).
    #[allow(clippy::too_many_arguments)]
    async fn zcl_request(
        &self,
        nwk: u16,
        endpoint: u8,
        cluster: u16,
        cluster_specific: bool,
        command: u8,
        manufacturer_code: Option<u16>,
        payload: Vec<u8>,
        wait: bool,
    ) -> Result<Option<Frame>> {
        let seq = self.zcl_seq.fetch_add(1, Ordering::Relaxed);
        let mut frame = Frame::request(cluster_specific, command, seq, manufacturer_code, payload);
        // ask for a default response so command delivery can be confirmed
        frame.header.disable_default_response = !(wait && cluster_specific);
        let key = PendingKey::Zcl { nwk, seq };
        let rx = wait.then(|| self.register(key.clone()));
        self.adapter()?.send_unicast(nwk, HA_PROFILE, cluster, COORDINATOR_ENDPOINT, endpoint, &frame.encode()).await?;
        let Some(rx) = rx else { return Ok(None) };
        match self.wait(key, rx, &format!("ZCL {} to {nwk:#06x}", zcl::cluster_name(cluster))).await? {
            Response::Zcl(f) => {
                if f.header.command == cmd::DEFAULT_RSP && f.payload.get(1).is_some_and(|s| *s != 0) {
                    bail!("{} command failed with status {:#04x}", zcl::cluster_name(cluster), f.payload[1]);
                }
                Ok(Some(f))
            }
            Response::Zdo(_) => unreachable!("zcl key"),
        }
    }

    fn device_snapshot(&self, ieee: &str) -> Result<DeviceRecord> {
        self.lock().db.by_ieee(ieee).cloned().ok_or_else(|| anyhow!("device {ieee} not found"))
    }

    /// Executes one action produced by a converter / configure / poll.
    pub fn execute<'a>(self: &'a Arc<Self>, ieee: &'a str, action: &'a Action) -> Pin<Box<dyn Future<Output = Result<()>> + Send + 'a>> {
        Box::pin(async move {
            match action {
                Action::Optional(inner) => {
                    if let Err(e) = self.execute(ieee, inner).await {
                        tracing::debug!("{ieee}: optional step failed: {e:#}");
                    }
                    Ok(())
                }
                Action::Delayed { ms, action } => {
                    let (this, ieee, action, ms) = (self.clone(), ieee.to_string(), (**action).clone(), *ms);
                    tokio::spawn(async move {
                        tokio::time::sleep(Duration::from_millis(ms)).await;
                        if let Err(e) = this.execute(&ieee, &action).await {
                            tracing::warn!("{ieee}: delayed step failed: {e:#}");
                        }
                    });
                    Ok(())
                }
                Action::SetDeviceField { field, value, only_if } => {
                    let mut inner = self.lock();
                    let d = inner.db.by_ieee_mut(ieee).ok_or_else(|| anyhow!("device {ieee} not found"))?;
                    if field == "powerSource" {
                        let current = d.power_source.clone().unwrap_or_else(|| "Unknown".into());
                        if only_if.as_ref().is_none_or(|o| o.as_str() == Some(current.as_str())) {
                            d.power_source = value.as_str().map(String::from);
                        }
                    } else {
                        let current = d.extra.get(field).cloned().unwrap_or(Json::Null);
                        if only_if.as_ref().is_none_or(|o| *o == current) {
                            d.extra.insert(field.clone(), value.clone());
                        }
                    }
                    inner.db_dirty = true;
                    Ok(())
                }
                _ => self.execute_zcl(ieee, action).await,
            }
        })
    }

    async fn execute_zcl(self: &Arc<Self>, ieee: &str, action: &Action) -> Result<()> {
        let dev = self.device_snapshot(ieee)?;
        let (cluster_name, endpoint) = match action {
            Action::Command { cluster, endpoint, .. }
            | Action::Read { cluster, endpoint, .. }
            | Action::Write { cluster, endpoint, .. }
            | Action::Bind { cluster, endpoint }
            | Action::ConfigureReporting { cluster, endpoint, .. }
            | Action::SaveAttributes { cluster, endpoint, .. } => (cluster.clone(), *endpoint),
            Action::SetDeviceField { .. } | Action::Delayed { .. } | Action::Optional(_) => unreachable!("handled by execute"),
        };
        let def = self.definition_for(&dev);
        let clusters = def.as_deref().map(Definition::clusters).unwrap_or_default();
        let cluster = clusters.resolve_cluster(&cluster_name).ok_or_else(|| anyhow!("unknown cluster '{cluster_name}'"))?;
        let endpoint = endpoint
            .or_else(|| dev.endpoint_with_input_cluster(cluster))
            .or_else(|| dev.ep_list.first().copied())
            .unwrap_or(1);
        let nwk = dev.nwk_addr;
        match action {
            Action::Command { command, cluster_specific, payload, manufacturer_code, disable_response, .. } => {
                self.zcl_request(nwk, endpoint, cluster, *cluster_specific, *command, *manufacturer_code, payload.clone(), !disable_response)
                    .await?;
            }
            Action::SaveAttributes { data, .. } => {
                let mut inner = self.lock();
                if let Some(d) = inner.db.by_ieee_mut(ieee) {
                    d.endpoint_mut(endpoint).cache_attributes(&cluster_name, data);
                }
                inner.db_dirty = true;
            }
            Action::Read { attributes, manufacturer_code, .. } => {
                let resolved = attributes
                    .iter()
                    .map(|a| clusters.resolve_attribute(cluster, a).ok_or_else(|| anyhow!("unknown attribute '{a}'")))
                    .collect::<Result<Vec<_>>>()?;
                let ids: Vec<u16> = resolved.iter().map(|r| r.0).collect();
                let manufacturer_code = manufacturer_code.or_else(|| resolved.iter().find_map(|r| r.2));
                let rsp = self.zcl_request(nwk, endpoint, cluster, false, cmd::READ, manufacturer_code, zcl::encode_read(&ids), true).await?;
                if let Some(f) = rsp {
                    // read responses are processed as messages by the incoming path; report failures here
                    let failed: Vec<_> = zcl::parse_read_response(&f.payload)
                        .into_iter()
                        .filter_map(|(id, r)| r.err().map(|s| format!("{}={s:#04x}", clusters.attribute_name(cluster, id, manufacturer_code))))
                        .collect();
                    if !failed.is_empty() && failed.len() == ids.len() {
                        bail!("read {cluster_name} failed: {}", failed.join(", "));
                    }
                }
            }
            Action::Write { attributes, manufacturer_code, disable_response, .. } => {
                let mut attribute_manufacturer = None;
                let attrs = attributes
                    .iter()
                    .map(|(name, dt, value)| {
                        let (id, known_type, manuf) = clusters.resolve_attribute(cluster, name).ok_or_else(|| anyhow!("unknown attribute '{name}'"))?;
                        attribute_manufacturer = attribute_manufacturer.or(manuf);
                        let dt = dt.or(known_type).ok_or_else(|| anyhow!("data type of attribute '{name}' unknown"))?;
                        Ok((id, dt, value.clone()))
                    })
                    .collect::<Result<Vec<_>>>()?;
                let command = if *disable_response { cmd::WRITE_NO_RSP } else { cmd::WRITE };
                let manufacturer_code = manufacturer_code.or(attribute_manufacturer);
                let rsp = self
                    .zcl_request(nwk, endpoint, cluster, false, command, manufacturer_code, zcl::encode_write(&attrs)?, !disable_response)
                    .await?;
                if let Some(f) = rsp
                    && f.header.command == cmd::WRITE_RSP
                    && let Some(s) = zcl::parse_status_records(&f.payload).into_iter().find(|s| *s != 0)
                {
                    bail!("write {cluster_name} failed with status {s:#04x}");
                }
            }
            Action::Bind { .. } => {
                let coordinator = zcl::ieee_from_string(&self.network.ieee).unwrap_or_default();
                let rsp = self
                    .zdo_request(nwk, zdo::cluster::BIND_REQ, |seq| zdo::bind_req(seq, dev.ieee(), endpoint, cluster, coordinator, COORDINATOR_ENDPOINT))
                    .await?;
                zdo::parse_status_rsp(&rsp).context("bind")?;
                let mut inner = self.lock();
                if let Some(d) = inner.db.by_ieee_mut(ieee) {
                    let bind = json!({"cluster": cluster, "type": "endpoint", "deviceIeeeAddress": self.network.ieee, "endpointID": COORDINATOR_ENDPOINT});
                    let ep = d.endpoint_mut(endpoint);
                    if !ep.binds.contains(&bind) {
                        ep.binds.push(bind);
                    }
                }
                inner.db_dirty = true;
            }
            Action::ConfigureReporting { attribute, min, max, change, .. } => {
                let (id, dt, manuf) = clusters.resolve_attribute(cluster, attribute).ok_or_else(|| anyhow!("unknown attribute '{attribute}'"))?;
                let dt = dt.ok_or_else(|| anyhow!("data type of attribute '{attribute}' unknown"))?;
                let payload = zcl::encode_configure_reporting(id, dt, *min, *max, change)?;
                let rsp = self.zcl_request(nwk, endpoint, cluster, false, cmd::CONFIGURE_REPORTING, manuf, payload, true).await?;
                if let Some(f) = rsp
                    && let Some(s) = zcl::parse_status_records(&f.payload).into_iter().find(|s| *s != 0)
                {
                    bail!("configure reporting {cluster_name}/{attribute} failed with status {s:#04x}");
                }
                let mut inner = self.lock();
                if let Some(d) = inner.db.by_ieee_mut(ieee) {
                    let ep = d.endpoint_mut(endpoint);
                    ep.configured_reportings.retain(|r| r["cluster"] != json!(cluster) || r["attrId"] != json!(id));
                    ep.configured_reportings.push(json!({"cluster": cluster, "attrId": id, "minRepIntval": min, "maxRepIntval": max, "repChange": change}));
                }
                inner.db_dirty = true;
            }
            Action::SetDeviceField { .. } | Action::Delayed { .. } | Action::Optional(_) => unreachable!("handled by execute"),
        }
        Ok(())
    }

    // --- incoming --------------------------------------------------------------------------

    pub fn spawn_event_loop(self: &Arc<Self>, mut events: mpsc::Receiver<AdapterEvent>) {
        let this = self.clone();
        tokio::spawn(async move {
            while let Some(event) = events.recv().await {
                this.handle_event(event);
            }
            tracing::error!("Adapter event stream ended");
        });
    }

    fn handle_event(self: &Arc<Self>, event: AdapterEvent) {
        match event {
            AdapterEvent::Message { sender, profile, cluster, src_endpoint, data, lqi, .. } => {
                if profile == zdo::PROFILE {
                    self.handle_zdo(sender, cluster, data);
                } else {
                    self.handle_zcl(sender, cluster, src_endpoint, lqi, &data);
                }
            }
            AdapterEvent::DeviceJoined { nwk, ieee } => self.on_device_joined(nwk, &ieee, false),
            AdapterEvent::DeviceLeft { ieee } => self.on_device_left(&ieee),
            AdapterEvent::NetworkDown => tracing::error!("Adapter reports network down"),
        }
    }

    fn handle_zdo(self: &Arc<Self>, sender: u16, cluster: u16, data: Vec<u8>) {
        if cluster == zdo::cluster::DEVICE_ANNOUNCE {
            match zdo::parse_device_announce(&data) {
                Ok(a) => self.on_device_joined(a.nwk, &zcl::ieee_to_string(a.ieee), true),
                Err(e) => tracing::debug!("Bad device announce: {e}"),
            }
            return;
        }
        if cluster & 0x8000 != 0
            && let Some(seq) = zdo::response_seq(&data)
            && let Some(tx) = self.pending.lock().expect("poisoned").remove(&PendingKey::Zdo { nwk: sender, cluster, seq })
        {
            let _ = tx.send(Response::Zdo(data));
        }
    }

    fn handle_zcl(self: &Arc<Self>, sender: u16, cluster: u16, endpoint: u8, lqi: u8, data: &[u8]) {
        let frame = match Frame::parse(data) {
            Ok(f) => f,
            Err(e) => return tracing::debug!("Invalid ZCL frame from {sender:#06x}: {e}"),
        };
        let h = frame.header.clone();
        let is_response = !h.cluster_specific
            && matches!(h.command, cmd::READ_RSP | cmd::WRITE_RSP | cmd::CONFIGURE_REPORTING_RSP | cmd::DEFAULT_RSP);
        if is_response && let Some(tx) = self.pending.lock().expect("poisoned").remove(&PendingKey::Zcl { nwk: sender, seq: h.seq }) {
            let _ = tx.send(Response::Zcl(frame.clone()));
        }

        let Some(dev) = self.lock().db.by_nwk(sender).cloned() else {
            return tracing::debug!("ZCL message from unknown device {sender:#06x}");
        };
        let ieee = dev.ieee_addr.clone();
        let def = self.definition_for(&dev);
        let clusters = def.as_deref().map(Definition::clusters).unwrap_or_default();
        let manuf = h.manufacturer_code;
        let cluster_name = clusters.cluster_name(cluster);
        let (msg_type, msg_data): (String, Payload) = if h.cluster_specific {
            let (name, data) = parse_cluster_command(cluster, &h, &frame.payload);
            (format!("command{}", capitalize(&name)), data)
        } else {
            match h.command {
                cmd::REPORT => ("attributeReport".into(), clusters.named_data(cluster, manuf, zcl::parse_report(&frame.payload))),
                cmd::READ_RSP => (
                    "readResponse".into(),
                    clusters.named_data(
                        cluster,
                        manuf,
                        zcl::parse_read_response(&frame.payload).into_iter().filter_map(|(id, r)| r.ok().map(|v| (id, v))),
                    ),
                ),
                _ => return,
            }
        };

        // OTA requests are answered with their response commands (zigbee-herdsman sends no default
        // response for commands that have a response)
        let ota_request = h.cluster_specific && !h.server_to_client && cluster == crate::ota::CLUSTER;
        if ota_request {
            let frame = crate::ota::Frame { endpoint, tsn: h.seq, command: h.command, payload: frame.payload.clone() };
            crate::ota::on_device_command(self, &ieee, frame);
        }

        // default response, as zigbee-herdsman does
        if !h.disable_default_response && (h.cluster_specific || h.command == cmd::REPORT) && !(ota_request && crate::ota::cmd::has_response(h.command)) {
            let this = self.clone();
            let mut payload = vec![h.command, 0x00];
            if h.cluster_specific && cluster == IAS_ZONE && h.command == 0x01 {
                payload.clear(); // the enroll response below acknowledges the enroll request
            }
            if !payload.is_empty() {
                tokio::spawn(async move {
                    let f = Frame {
                        header: zcl::Header {
                            cluster_specific: false,
                            manufacturer_code: h.manufacturer_code,
                            server_to_client: !h.server_to_client,
                            disable_default_response: true,
                            seq: h.seq,
                            command: cmd::DEFAULT_RSP,
                        },
                        payload,
                    };
                    if let Ok(a) = this.adapter() {
                        let _ = a.send_unicast(sender, HA_PROFILE, cluster, COORDINATOR_ENDPOINT, endpoint, &f.encode()).await;
                    }
                });
            }
        }

        // IAS zone enroll request -> enroll response
        if h.cluster_specific && cluster == IAS_ZONE && h.command == 0x01 {
            let this = self.clone();
            tokio::spawn(async move {
                if let Err(e) = this.zcl_request(sender, endpoint, IAS_ZONE, true, 0x00, None, vec![0x00, IAS_ZONE_ID], false).await {
                    tracing::warn!("IAS enroll response failed: {e}");
                }
            });
        }

        let msg = ZclMessage { cluster: cluster_name, msg_type, endpoint, data: msg_data, linkquality: lqi };
        self.process_message(&ieee, msg);
        crate::availability::on_last_seen(self, &ieee);
    }

    /// Caches attributes, runs `fromZigbee` converters and publishes the new state.
    fn process_message(self: &Arc<Self>, ieee: &str, msg: ZclMessage) {
        let mut inner = self.lock();
        let Some(dev) = inner.db.by_ieee_mut(ieee) else { return };
        dev.last_seen = Some(now_ms());
        if msg.msg_type == "attributeReport" || msg.msg_type == "readResponse" {
            dev.endpoint_mut(msg.endpoint).cache_attributes(&msg.cluster, &msg.data);
        }
        inner.db_dirty = true;
        let dev = inner.db.by_ieee(ieee).cloned().expect("exists");
        let Some(def) = self.definition_for(&dev) else {
            tracing::debug!("{ieee}: {} {} {:?} (no definition)", msg.cluster, msg.msg_type, msg.data);
            return;
        };
        let options = inner.config.device(ieee).options;
        let state = inner.state.get(ieee).cloned().unwrap_or_default();
        let empty = Payload::new();
        let meta = Meta { model: &def.model, device: &dev, options: &options, state: &state, message: &empty };
        let payload = self.registry.convert_from_zigbee(&def, &msg, &meta);
        let responses = self.registry.respond(&def, &msg, &meta);
        if !responses.is_empty() {
            let (this, ieee) = (self.clone(), ieee.to_string());
            tokio::spawn(async move {
                for a in &responses {
                    if let Err(e) = this.execute(&ieee, a).await {
                        tracing::error!("Failed to respond to '{ieee}': {e:#}");
                    }
                }
            });
        }
        tracing::debug!("{ieee}: {} {} {:?} -> {:?}", msg.cluster, msg.msg_type, msg.data, payload);
        if payload.is_empty() {
            return;
        }
        let mut payload = payload;
        payload.insert("linkquality".into(), json!(msg.linkquality));
        drop(inner);
        self.publish_state(ieee, payload);
    }

    /// Merges `update` into the cached state and publishes the full state (zigbee2mqtt `cache_state`).
    pub fn publish_state(&self, ieee: &str, update: Payload) {
        let (topic, message, retain) = {
            let mut inner = self.lock();
            let now = now_ms();
            let timestamps = inner.state_timestamps.entry(ieee.to_string()).or_default();
            for key in update.keys() {
                timestamps.insert(key.clone(), now);
            }
            let state = inner.state.entry(ieee.to_string()).or_default();
            state.extend(update);
            let mut message = state.clone();
            inner.state_dirty = true;
            let settings = inner.config.device(ieee);
            let last_seen = inner.config.settings.advanced.last_seen.clone();
            if let Some(ts) = inner.db.by_ieee(ieee).and_then(|d| d.last_seen)
                && let Some(v) = format_last_seen(ts, &last_seen) {
                    message.insert("last_seen".into(), v);
                }
            (inner.config.friendly_name(ieee), message, settings.retain.unwrap_or(false))
        };
        self.bus.publish(&topic, Json::Object(message).to_string(), retain);
    }

    /// Device states sent to a newly connected WebSocket client.
    pub fn all_states(&self) -> Vec<(String, Json)> {
        let inner = self.lock();
        let last_seen = inner.config.settings.advanced.last_seen.clone();
        inner
            .db
            .devices
            .iter()
            .filter(|d| !d.is_coordinator())
            .map(|d| {
                let mut s = inner.state.get(&d.ieee_addr).cloned().unwrap_or_default();
                if let Some(v) = d.last_seen.and_then(|ts| format_last_seen(ts, &last_seen)) {
                    s.insert("last_seen".into(), v);
                }
                (inner.config.friendly_name(&d.ieee_addr), Json::Object(s))
            })
            .collect()
    }

    // --- join / leave / interview ----------------------------------------------------------

    fn on_device_joined(self: &Arc<Self>, nwk: u16, ieee: &str, announce: bool) {
        let (is_new, needs_interview) = {
            let mut inner = self.lock();
            let next_id = inner.db.next_id();
            let is_new = inner.db.by_ieee(ieee).is_none();
            if is_new {
                inner.db.devices.push(DeviceRecord {
                    id: next_id,
                    device_type: "Unknown".into(),
                    ieee_addr: ieee.to_string(),
                    nwk_addr: nwk,
                    interview_state: Some(interview::PENDING.into()),
                    last_seen: Some(now_ms()),
                    ..Default::default()
                });
                if let Err(e) = inner.config.ensure_device(ieee) {
                    tracing::error!("Failed to add {ieee} to configuration.yaml: {e}");
                }
                inner.last_joined = Some(ieee.to_string());
            }
            let dev = inner.db.by_ieee_mut(ieee).expect("exists");
            dev.nwk_addr = nwk;
            dev.last_seen = Some(now_ms());
            let needs = dev.interview_state() != interview::SUCCESSFUL && !inner.interviewing.contains(ieee);
            inner.db_dirty = true;
            (is_new, needs)
        };
        let name = self.lock().config.friendly_name(ieee);
        if is_new {
            tracing::info!("Device '{name}' joined");
            self.bus.event("device_joined", json!({"friendly_name": name, "ieee_address": ieee}));
        } else if announce {
            tracing::info!("Device '{name}' announced itself");
            self.bus.event("device_announce", json!({"friendly_name": name, "ieee_address": ieee}));
        }
        crate::bridge::publish_devices(self);
        crate::availability::on_last_seen(self, ieee);
        if announce {
            crate::availability::on_announce(self, ieee);
            crate::ota::on_announce(self, ieee);
        }
        if needs_interview {
            let this = self.clone();
            let ieee = ieee.to_string();
            tokio::spawn(async move { this.interview(&ieee).await });
        }
    }

    fn on_device_left(&self, ieee: &str) {
        let name = {
            let mut inner = self.lock();
            if inner.db.by_ieee(ieee).is_none() {
                return;
            }
            inner.db.remove(ieee);
            inner.state.remove(ieee);
            inner.state_timestamps.remove(ieee);
            inner.db_dirty = true;
            inner.config.friendly_name(ieee)
        };
        crate::availability::clear_timer(self, ieee);
        tracing::info!("Device '{name}' left the network");
        self.bus.event("device_leave", json!({"ieee_address": ieee, "friendly_name": name}));
        crate::bridge::publish_devices(self);
    }

    pub async fn interview(self: &Arc<Self>, ieee: &str) {
        {
            let mut inner = self.lock();
            if !inner.interviewing.insert(ieee.to_string()) {
                return;
            }
            if let Some(d) = inner.db.by_ieee_mut(ieee) {
                d.interview_state = Some(interview::IN_PROGRESS.into());
            }
        }
        let name = self.lock().config.friendly_name(ieee);
        tracing::info!("Starting interview of '{name}'");
        self.bus.event("device_interview", json!({"friendly_name": name, "status": "started", "ieee_address": ieee}));
        crate::bridge::publish_devices(self);

        let result = match self.do_interview(ieee).await {
            Err(e) if self.interview_quirks(ieee) => {
                tracing::debug!("Interview of '{name}' completed because of quirks ('{e:#}')");
                Ok(())
            }
            other => other,
        };
        let definition = {
            let mut inner = self.lock();
            inner.interviewing.remove(ieee);
            let Some(d) = inner.db.by_ieee_mut(ieee) else { return };
            match &result {
                Ok(()) => {
                    d.interview_state = Some(interview::SUCCESSFUL.into());
                    d.interview_completed = true;
                }
                Err(_) => {
                    d.interview_state = Some(interview::FAILED.into());
                    d.interview_completed = false;
                }
            }
            let d = d.clone();
            inner.db_dirty = true;
            let def = self.definition_for(&d);
            if let (Some(def), Some(dev)) = (&def, inner.db.by_ieee_mut(ieee))
                && let Some(t) = &def.device_type
            {
                dev.device_type = t.clone();
            }
            def
        };
        self.persist();
        match result {
            Ok(()) => {
                let supported = definition.is_some();
                tracing::info!(
                    "Successfully interviewed '{name}', device has {}",
                    definition.as_ref().map_or("no definition (not supported)".into(), |d| format!("model '{}'", d.model))
                );
                self.bus.event(
                    "device_interview",
                    json!({"friendly_name": name, "status": "successful", "ieee_address": ieee, "supported": supported,
                           "definition": definition.as_ref().map(|d| d.payload(self.lock().db.by_ieee(ieee)))}),
                );
                crate::bridge::publish_devices(self);
                if let Some(def) = definition {
                    self.configure(ieee, &def).await;
                    self.start_polls(ieee, &def);
                }
            }
            Err(e) => {
                tracing::error!("Failed to interview '{name}': {e:#}");
                self.bus.event("device_interview", json!({"friendly_name": name, "status": "failed", "ieee_address": ieee}));
                crate::bridge::publish_devices(self);
            }
        }
    }

    /// zigbee-herdsman `interviewQuirks`: Tuya and Xiaomi/Aqara end devices often fail parts of
    /// the interview but work once their modelID (reported by the device itself) is known.
    fn interview_quirks(&self, ieee: &str) -> bool {
        let mut inner = self.lock();
        let Some(d) = inner.db.by_ieee_mut(ieee) else { return false };
        let basic = |a: &str| d.endpoints.values().find_map(|e| e.cached_attribute("genBasic", a)).and_then(Json::as_str).map(String::from);
        if d.model_id.is_none() {
            d.model_id = basic("modelId");
        }
        if d.manuf_name.is_none() {
            d.manuf_name = basic("manufacturerName");
        }
        let model = d.model_id.clone().unwrap_or_default();
        let manuf = d.manuf_name.clone().unwrap_or_default();
        let re_ts = model.starts_with("TS") && model[2..].chars().all(|c| c.is_ascii_digit());
        let re_tz = (manuf.starts_with("_TZ") && manuf[3..].contains('_')) || manuf.starts_with("_TYZB01_");
        let matched = if manuf == "HOBEIAN" || (d.model_id.is_some() && re_ts && re_tz) {
            d.power_source.get_or_insert_with(|| "Battery".into());
            true
        } else if model.starts_with("lumi.") && model.len() > 5 {
            if d.device_type == "Unknown" {
                d.device_type = "EndDevice".into();
            }
            d.manuf_id.get_or_insert(4151);
            d.manuf_name.get_or_insert_with(|| "LUMI".into());
            d.power_source.get_or_insert_with(|| "Battery".into());
            true
        } else {
            ["3RWS18BZ", "MULTI-MECI--EA01", "MOT003", "C-ZB-SEDC", "C-ZB-SEMO", "CS-T9C-A0-BG", "SNZB-01"].contains(&model.as_str())
        };
        if matched {
            inner.db_dirty = true;
        }
        matched
    }

    async fn do_interview(self: &Arc<Self>, ieee: &str) -> Result<()> {
        let nwk = self.device_snapshot(ieee)?.nwk_addr;
        let mut last_err = None;
        let mut node = None;
        for _ in 0..3 {
            match self.zdo_request(nwk, zdo::cluster::NODE_DESCRIPTOR_REQ, |s| zdo::node_descriptor_req(s, nwk)).await {
                Ok(rsp) => {
                    node = Some(zdo::parse_node_descriptor_rsp(&rsp)?);
                    break;
                }
                Err(e) => last_err = Some(e),
            }
        }
        let node = node.ok_or_else(|| last_err.unwrap_or_else(|| anyhow!("node descriptor")))?;
        if node.manufacturer_code == 4619 && node.device_type() == "EndDevice" {
            // zigbee-herdsman: give Tuya end devices some time to pair, otherwise they leave
            tracing::debug!("Interview - detected Tuya end device, waiting 10 seconds...");
            tokio::time::sleep(Duration::from_secs(10)).await;
        }
        let eps = zdo::parse_active_ep_rsp(&self.zdo_request(nwk, zdo::cluster::ACTIVE_EP_REQ, |s| zdo::active_ep_req(s, nwk)).await?)?;
        let mut endpoints = vec![];
        for ep in &eps {
            let rsp = self.zdo_request(nwk, zdo::cluster::SIMPLE_DESCRIPTOR_REQ, |s| zdo::simple_descriptor_req(s, nwk, *ep)).await?;
            endpoints.push(zdo::parse_simple_descriptor_rsp(&rsp)?);
        }
        {
            let mut inner = self.lock();
            let d = inner.db.by_ieee_mut(ieee).ok_or_else(|| anyhow!("device removed during interview"))?;
            d.device_type = node.device_type().into();
            d.manuf_id = Some(node.manufacturer_code);
            d.ep_list = eps.clone();
            for sd in &endpoints {
                let ep = d.endpoint_mut(sd.endpoint);
                *ep = EndpointRecord {
                    prof_id: Some(sd.profile_id),
                    ep_id: sd.endpoint,
                    dev_id: Some(sd.device_id),
                    in_cluster_list: sd.input_clusters.clone(),
                    out_cluster_list: sd.output_clusters.clone(),
                    ..std::mem::take(ep)
                };
            }
        }

        // Basic cluster
        let basic_ep = endpoints.iter().find(|e| e.input_clusters.contains(&0x0000)).or(endpoints.first()).map_or(1, |e| e.endpoint);
        for attrs in [&["manufacturerName", "modelId", "powerSource"][..], &["zclVersion", "appVersion", "stackVersion", "hwVersion", "dateCode", "swBuildId"][..]] {
            let action = Action::Read {
                endpoint: Some(basic_ep),
                cluster: "genBasic".into(),
                attributes: attrs.iter().map(|a| (*a).to_string()).collect(),
                manufacturer_code: None,
            };
            if let Err(e) = self.execute(ieee, &action).await {
                tracing::debug!("{ieee}: reading {attrs:?} failed: {e}");
            }
        }
        {
            let mut inner = self.lock();
            let d = inner.db.by_ieee_mut(ieee).ok_or_else(|| anyhow!("device removed during interview"))?;
            let cache = d.endpoint(basic_ep).cloned().unwrap_or_default();
            let get = |a: &str| cache.cached_attribute("genBasic", a).cloned();
            d.model_id = get("modelId").and_then(|v| v.as_str().map(String::from));
            d.manuf_name = get("manufacturerName").and_then(|v| v.as_str().map(String::from));
            d.power_source = get("powerSource").and_then(|v| v.as_u64()).map(|v| power_source(v).to_string());
            d.zcl_version = get("zclVersion").and_then(|v| v.as_u64());
            d.app_version = get("appVersion").and_then(|v| v.as_u64());
            d.stack_version = get("stackVersion").and_then(|v| v.as_u64());
            d.hw_version = get("hwVersion").and_then(|v| v.as_u64());
            d.date_code = get("dateCode").and_then(|v| v.as_str().map(String::from));
            d.sw_build_id = get("swBuildId").and_then(|v| v.as_str().map(String::from));
            if d.model_id.is_none() {
                bail!("device did not report its modelId");
            }
        }

        // IAS zone enrollment
        if let Some(ep) = endpoints.iter().find(|e| e.input_clusters.contains(&IAS_ZONE)).map(|e| e.endpoint) {
            let write = Action::Write {
                endpoint: Some(ep),
                cluster: "ssIasZone".into(),
                attributes: vec![("iasCieAddr".into(), None, json!(self.network.ieee))],
                manufacturer_code: None,
                disable_response: false,
            };
            self.execute(ieee, &write).await.context("IAS CIE address")?;
            self.zcl_request(nwk, ep, IAS_ZONE, true, 0x00, None, vec![0x00, IAS_ZONE_ID], false).await.context("IAS enroll")?;
        }
        Ok(())
    }

    /// Runs the definition's configure steps (zigbee2mqtt `configure` extension).
    pub async fn configure(self: &Arc<Self>, ieee: &str, def: &Definition) {
        if def.configure.is_empty() {
            return;
        }
        let name = self.lock().config.friendly_name(ieee);
        tracing::info!("Configuring '{name}'");
        let mut failed = 0;
        for action in &def.configure {
            if let Err(e) = self.execute(ieee, action).await {
                failed += 1;
                tracing::warn!("Configure step of '{name}' failed: {e:#}");
            }
        }
        {
            let mut inner = self.lock();
            if let Some(d) = inner.db.by_ieee_mut(ieee) {
                d.meta.insert("configured".into(), json!(1));
            }
            inner.db_dirty = true;
        }
        if failed == 0 {
            tracing::info!("Successfully configured '{name}'");
        } else {
            tracing::warn!("Configured '{name}' with {failed} failed step(s)");
        }
        crate::bridge::publish_devices(self);
    }

    /// herdsman `m.poll()`; the interval option is read when the polls start.
    pub fn start_polls(self: &Arc<Self>, ieee: &str, def: &Definition) {
        let options = self.lock().config.device(ieee).options;
        for poll in &def.poll {
            let Some(secs) = poll.interval(&options) else {
                tracing::debug!("Not polling {ieee}, poll interval is <= 0");
                continue;
            };
            let this = self.clone();
            let ieee = ieee.to_string();
            let poll = poll.clone();
            tokio::spawn(async move {
                let mut tick = tokio::time::interval(Duration::from_secs(secs));
                tick.tick().await; // first tick is immediate
                loop {
                    tick.tick().await;
                    if this.lock().db.by_ieee(&ieee).is_none() {
                        break;
                    }
                    for a in &poll.actions {
                        if let Err(e) = this.execute(&ieee, a).await {
                            tracing::debug!("Poll of {ieee} failed: {e}");
                        }
                    }
                }
            });
        }
    }

    /// Starts polls and pending configures for devices loaded from the database.
    pub fn start_devices(self: &Arc<Self>) {
        let devices: Vec<DeviceRecord> = self.lock().db.devices.clone();
        for d in devices {
            let Some(def) = self.definition_for(&d) else { continue };
            self.start_polls(&d.ieee_addr, &def);
            if !d.meta.contains_key("configured") && self.adapter.is_some() {
                let this = self.clone();
                tokio::spawn(async move { this.configure(&d.ieee_addr, &def).await });
            }
        }
    }

    // --- set / get -------------------------------------------------------------------------

    /// zigbee2mqtt `publish.ts` for `/set`: the whole message is given to the converters as
    /// `meta.message`, state / brightness go first (last when turning off), a converter handling
    /// several keys (e.g. `light_onoff_brightness`) runs once, failures of one key are reported
    /// without stopping the others and the optimistic state is published once at the end.
    pub async fn set(self: &Arc<Self>, ieee: &str, values: Map<String, Json>) -> Result<()> {
        let dev = self.device_snapshot(ieee)?;
        let def = self.definition_for(&dev).ok_or_else(|| anyhow!("device '{ieee}' is not supported"))?;
        let (options, state) = {
            let inner = self.lock();
            (inner.config.device(ieee).options, inner.state.get(ieee).cloned().unwrap_or_default())
        };
        let off = values.get("state").and_then(Json::as_str).is_some_and(|s| s.eq_ignore_ascii_case("off"));
        let is_state = |k: &str| ["state", "brightness", "brightness_percent"].contains(&k);
        let mut entries: Vec<(&String, &Json)> = values.iter().collect();
        entries.sort_by_key(|(k, _)| is_state(k) == off);
        let mut used = vec![];
        let mut to_publish = Payload::new();
        let mut errors = vec![];
        for (key, value) in entries {
            let Some(index) = self.registry.find_converter(&def, key) else {
                let e = format!("No converter available for '{key}' ({value})");
                tracing::error!("{e}");
                errors.push(e);
                continue;
            };
            if used.contains(&index) {
                continue;
            }
            let meta = Meta { model: &def.model, device: &dev, options: &options, state: &state, message: &values };
            let result = match self.registry.run_set(&def, index, key, value, &meta) {
                Ok(r) => r,
                Err(e) => {
                    let e = format!("Publish 'set' '{key}' failed: '{e:#}'");
                    tracing::error!("{e}");
                    errors.push(e);
                    used.push(index);
                    continue;
                }
            };
            let mut failed = false;
            for action in &result.actions {
                if let Err(e) = self.execute(ieee, action).await {
                    let e = format!("Publish 'set' '{key}' failed: '{e:#}'");
                    tracing::error!("{e}");
                    errors.push(e);
                    failed = true;
                    break;
                }
            }
            if !failed && options.get("optimistic").and_then(Json::as_bool).unwrap_or(true) {
                to_publish.extend(result.state);
            }
            used.push(index);
        }
        if !to_publish.is_empty() {
            self.publish_state(ieee, to_publish);
        }
        if errors.is_empty() { Ok(()) } else { bail!("{}", errors.join("; ")) }
    }

    pub async fn get(self: &Arc<Self>, ieee: &str, keys: Vec<String>) -> Result<()> {
        let dev = self.device_snapshot(ieee)?;
        let def = self.definition_for(&dev).ok_or_else(|| anyhow!("device '{ieee}' is not supported"))?;
        let message: Payload = keys.iter().map(|k| (k.clone(), Json::String(String::new()))).collect();
        let mut used = vec![];
        for key in &keys {
            let (options, state) = {
                let inner = self.lock();
                (inner.config.device(ieee).options, inner.state.get(ieee).cloned().unwrap_or_default())
            };
            if let Some(index) = self.registry.find_converter(&def, key) {
                if used.contains(&index) {
                    continue;
                }
                used.push(index);
            }
            let meta = Meta { model: &def.model, device: &dev, options: &options, state: &state, message: &message };
            for action in self.registry.convert_get(&def, key, &meta)? {
                self.execute(ieee, &action).await?;
            }
        }
        Ok(())
    }

    // --- bridge operations -----------------------------------------------------------------

    pub async fn permit_join(self: &Arc<Self>, seconds: u64) -> Result<()> {
        let secs = u8::try_from(seconds.min(254)).expect("clamped");
        self.adapter()?.permit_join(secs).await?;
        let end = (secs > 0).then(|| now_ms() + i64::from(secs) * 1000);
        self.lock().permit_join_end = end;
        tracing::info!("{}", if secs > 0 { format!("Zigbee: allowing new devices to join for {secs}s") } else { "Zigbee: disabling joining new devices".into() });
        crate::bridge::publish_info(self);
        if secs > 0 {
            let this = self.clone();
            tokio::spawn(async move {
                tokio::time::sleep(Duration::from_secs(secs.into())).await;
                let expired = {
                    let mut inner = this.lock();
                    let expired = inner.permit_join_end.is_some_and(|e| e <= now_ms());
                    if expired {
                        inner.permit_join_end = None;
                    }
                    expired
                };
                if expired {
                    if let Ok(a) = this.adapter() {
                        let _ = a.permit_join(0).await;
                    }
                    crate::bridge::publish_info(&this);
                }
            });
        }
        Ok(())
    }

    pub async fn remove_device(&self, ieee: &str, force: bool) -> Result<()> {
        let dev = self.device_snapshot(ieee)?;
        if !force {
            self.zdo_request(dev.nwk_addr, zdo::cluster::MGMT_LEAVE_REQ, |s| zdo::mgmt_leave_req(s, dev.ieee(), false))
                .await
                .and_then(|r| zdo::parse_status_rsp(&r))
                .context("device did not confirm leaving the network (use force to remove anyway)")?;
        }
        crate::availability::clear_timer(self, ieee);
        let mut inner = self.lock();
        inner.db.remove(ieee);
        inner.state.remove(ieee);
        inner.state_timestamps.remove(ieee);
        inner.config.remove_device(ieee)?;
        inner.db_dirty = true;
        inner.state_dirty = true;
        Ok(())
    }

    pub fn last_joined(&self) -> Option<String> {
        self.lock().last_joined.clone()
    }
}

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or_else(String::new, |f| f.to_uppercase().collect::<String>() + c.as_str())
}

/// Decodes the cluster specific commands the supported devices send.
const TUYA: u16 = 0xef00;

fn parse_cluster_command(cluster: u16, h: &zcl::Header, payload: &[u8]) -> (String, Payload) {
    let mut r = zcl::Reader::new(payload);
    let mut data = Payload::new();
    let name = match (cluster, h.server_to_client, h.command) {
        (IAS_ZONE, true, 0x00) => {
            data.insert("zonestatus".into(), json!(r.u16().unwrap_or_default()));
            data.insert("extendedstatus".into(), json!(r.u8().unwrap_or_default()));
            data.insert("zoneID".into(), json!(r.u8().unwrap_or_default()));
            data.insert("delay".into(), json!(r.u16().unwrap_or_default()));
            "statusChangeNotification".to_string()
        }
        (IAS_ZONE, true, 0x01) => {
            data.insert("zonetype".into(), json!(r.u16().unwrap_or_default()));
            data.insert("manucode".into(), json!(r.u16().unwrap_or_default()));
            "enrollReq".to_string()
        }
        // manuSpecificTuya (commands sent by the device are herdsman `commandsResponse`)
        (TUYA, true, id @ (0x01 | 0x02 | 0x06)) => {
            data = crate::devices::tuya::parse_datapoints(payload);
            match id {
                0x01 => "dataResponse",
                0x02 => "dataReport",
                _ => "activeStatusReport",
            }
            .into()
        }
        (TUYA, true, 0x11) => "mcuVersionResponse".into(),
        (TUYA, true, 0x24) => "mcuSyncTime".into(),
        (TUYA, true, 0x25) => "mcuGatewayConnectionStatus".into(),
        (0x0006, false, 0x00) => "off".into(),
        (0x0006, false, 0x01) => "on".into(),
        (0x0006, false, 0x02) => "toggle".into(),
        (_, _, id) => {
            data.insert("raw".into(), json!(payload));
            id.to_string()
        }
    };
    (name, data)
}

fn format_last_seen(ts: i64, mode: &str) -> Option<Json> {
    let dt = chrono::DateTime::from_timestamp_millis(ts)?;
    match mode {
        "ISO_8601" => Some(json!(dt.to_rfc3339_opts(chrono::SecondsFormat::Millis, true))),
        "ISO_8601_local" => Some(json!(dt.with_timezone(&chrono::Local).to_rfc3339_opts(chrono::SecondsFormat::Millis, false))),
        "epoch" => Some(json!(ts)),
        _ => None,
    }
}
