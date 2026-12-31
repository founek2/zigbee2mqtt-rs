//! The simulated network every NCP front-end shares: the stored network, the devices and where
//! they are in it, joins and leaves. A front-end (EZSP, ZNP, deCONZ) turns host commands into
//! calls here and [`HostEvent`]s into its own protocol's frames.

mod coordinator;
mod delivery;
mod join;
mod queue;
mod tables;

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::Notify;
use tokio::time::Instant;
use zigbee_primitives::{ExtPanId, Ieee, Key, NodeId, PanId};

use crate::device::{DeviceState, Outgoing, SimDevice, Task};
use crate::fault::FaultRule;
use crate::ncp::{ReportTiming, SimConfig, SimNeighbor};
pub(crate) use coordinator::CoordinatorEndpoint;
use delivery::{Held, Listening};
use queue::Queue;

/// The network the NCP has stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimNetwork {
    /// Channel.
    pub channel: u8,
    /// PAN id.
    pub pan_id: PanId,
    /// Extended PAN id.
    pub extended_pan_id: ExtPanId,
    /// Network update id.
    pub nwk_update_id: u8,
    /// Channels the network may use.
    pub channel_mask: u32,
    /// Network key.
    pub network_key: Key,
    /// Key sequence number.
    pub key_sequence: u8,
    /// The trust center's key material: EmberZNet's hashed link key root,
    /// Z-Stack's link key seed, or zero.
    pub tc_root: Key,
    /// Outgoing network frame counter.
    pub frame_counter: u32,
}

/// How an APS frame is addressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Addressing {
    /// To one node.
    Unicast,
    /// To a group.
    Group(u16),
    /// To a broadcast address (0xFFFC to 0xFFFF).
    Broadcast(u16),
}

/// How sending a frame ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Delivery {
    /// Acknowledged, or sent to many.
    Done,
    /// Nobody acknowledged it.
    NoAck,
    /// The sleeping child it was for never polled.
    Expired,
}

/// What a front-end needs to tell the host how a frame it sent ended.
#[derive(Debug, Clone)]
pub(crate) enum Confirm {
    Ezsp {
        kind: u8,
        destination: NodeId,
        aps: zigbee_ezsp::ApsFrame,
        tag: u16,
    },
    Znp {
        endpoint: u8,
        trans_id: u8,
    },
    Deconz(Box<zigbee_deconz::ApsConfirm>),
    /// The host isn't told (a ZDO frame of Z-Stack).
    None,
}

/// Something that happened on the simulated network.
#[derive(Debug, Clone)]
pub(crate) enum MeshEvent {
    /// A device joined.
    Joined {
        nwk: NodeId,
        ieee: Ieee,
        /// The router it joined through (0: the coordinator).
        parent: NodeId,
        /// An end device (sleepy or not) rather than a router.
        end_device: Option<bool>,
        /// It asks for a unique link key (not a legacy device).
        key_exchange: bool,
        /// It came back with the network key it has.
        rejoin: bool,
    },
    /// The trust center's policy refused a device that reached the network through `parent`
    /// (0: the coordinator).
    Denied {
        nwk: NodeId,
        ieee: Ieee,
        parent: NodeId,
    },
    /// A device left.
    Left { nwk: NodeId, ieee: Ieee },
    /// A frame reached the coordinator.
    Incoming {
        nwk: NodeId,
        ieee: Ieee,
        lqi: u8,
        rssi: i8,
        aps_seq: u8,
        to: Addressing,
        out: Outgoing,
    },
    /// Sending a frame ended.
    Sent {
        confirm: Confirm,
        delivery: Delivery,
    },
}

/// Something for the host.
#[derive(Debug)]
pub(crate) enum HostEvent {
    Mesh(MeshEvent),
    Ezsp(zigbee_ezsp::Callback),
    Znp(zigbee_znp::Indication),
    Deconz(crate::deconz::Pending),
    /// The coordinator itself fails ([`NcpFault`](crate::NcpFault)).
    Ncp(crate::NcpFault),
}

/// Work for later.
#[derive(Debug)]
pub(crate) enum Scheduled {
    Join(Ieee),
    /// The trust center removes a device.
    Remove(Ieee),
    /// A device does something on its own.
    Task(Ieee, Task),
    /// A sleeping device asks its parent for frames.
    Poll(Ieee),
    /// The parent gives up on a frame for a sleeping device.
    Expire(Ieee, u64),
    /// A frame of another device arrives.
    Arrive {
        to: Ieee,
        addressing: Addressing,
        out: Outgoing,
    },
    Host(HostEvent),
}

/// A device in the network.
pub(crate) struct Joined {
    pub nwk: NodeId,
    /// The router it hangs on, `None` for the coordinator.
    pub parent: Option<Ieee>,
    pub powered: bool,
    pub listening: Listening,
    pub held: Vec<Held>,
    /// A router opened for joining on its own.
    pub permit_until: Option<Instant>,
    pub state: DeviceState,
}

pub(crate) struct Mesh {
    pub join_delay: Duration,
    pub reply_delay: Duration,
    pub timing: ReportTiming,
    pub factory_ieee: Ieee,
    pub ieee_override: Option<Ieee>,
    pub devices: BTreeMap<Ieee, SimDevice>,
    pub joined: BTreeMap<Ieee, Joined>,
    pub network: Option<SimNetwork>,
    pub up: bool,
    pub permit_until: Option<Instant>,
    /// The trust center admits joins.
    pub allow_joins: bool,
    /// Only devices with an install code key may join.
    pub install_code_only: bool,
    /// The well-known key is accepted for joins.
    pub well_known_ok: bool,
    /// Install code keys by device.
    pub join_keys: HashMap<Ieee, Key>,
    /// Other networks in range.
    pub neighbors: Vec<SimNeighbor>,
    /// Application endpoints the host registered.
    pub endpoints: Vec<CoordinatorEndpoint>,
    /// Groups the coordinator's endpoints are in: (group, endpoint).
    pub groups: Vec<(u16, u8)>,
    /// Every unicast a device received from the coordinator, in order.
    pub received: Vec<(Ieee, Outgoing)>,
    /// Every group frame and broadcast the coordinator sent, in order.
    pub multicasts: Vec<(Addressing, Outgoing)>,
    pub faults: Vec<FaultRule>,
    next_nwk: NodeId,
    aps_seq: u8,
    next_held: u64,
    queue: Queue<Scheduled>,
    /// The host connection being served; an older one ends.
    connection: u64,
    pub wake: Arc<Notify>,
}

impl Mesh {
    pub fn new(config: &SimConfig) -> Mesh {
        Mesh {
            join_delay: config.join_delay,
            reply_delay: config.reply_delay,
            timing: config.reports,
            factory_ieee: config.ieee,
            ieee_override: None,
            devices: config.devices.iter().map(|d| (d.ieee, d.clone())).collect(),
            joined: BTreeMap::new(),
            network: None,
            up: false,
            permit_until: None,
            allow_joins: false,
            install_code_only: false,
            well_known_ok: false,
            join_keys: HashMap::new(),
            neighbors: config.neighbors.clone(),
            endpoints: Vec::new(),
            groups: Vec::new(),
            received: Vec::new(),
            multicasts: Vec::new(),
            faults: Vec::new(),
            next_nwk: 0x1A2B,
            aps_seq: 0,
            next_held: 0,
            queue: Queue::new(),
            connection: 0,
            wake: Arc::new(Notify::new()),
        }
    }

    pub fn ieee(&self) -> Ieee {
        self.ieee_override.unwrap_or(self.factory_ieee)
    }

    pub fn schedule(&mut self, delay: Duration, what: Scheduled) {
        self.queue.push(Instant::now() + delay, what);
        self.wake.notify_waiters();
    }

    /// Tell the host something after `delay`.
    pub fn tell(&mut self, delay: Duration, event: HostEvent) {
        self.schedule(delay, Scheduled::Host(event));
    }

    /// A host connected: what was meant for the one before is lost. Returns the connection's
    /// number for [`Mesh::next_due`].
    pub fn connect(&mut self) -> u64 {
        while self.run_due(Instant::now()).is_some() {}
        self.forget_host();
        self.disconnect();
        self.connection
    }

    /// End the host connection being served.
    pub fn disconnect(&mut self) {
        self.connection += 1;
        self.wake.notify_waiters();
    }

    pub fn is_connected(&self, connection: u64) -> bool {
        self.connection == connection
    }

    /// Frames on their way to the host, and those waiting for a sleeping device.
    fn forget_host(&mut self) {
        self.queue.retain(|s| !matches!(s, Scheduled::Host(_)));
        for j in self.joined.values_mut() {
            j.held.clear();
        }
    }

    /// When the next scheduled thing is due.
    pub fn next_at(&self) -> Option<Instant> {
        self.queue.next_at()
    }

    /// Do what is due in the network, up to the next thing the host gets to see.
    pub fn run_due(&mut self, now: Instant) -> Option<HostEvent> {
        while let Some(what) = self.queue.pop_due(now) {
            match what {
                Scheduled::Host(event) => return Some(event),
                Scheduled::Join(ieee) => self.join(ieee),
                Scheduled::Remove(ieee) => self.leave_device(ieee),
                Scheduled::Task(ieee, task) => self.run_task(ieee, task),
                Scheduled::Poll(ieee) => self.poll(ieee),
                Scheduled::Expire(ieee, id) => self.expire(ieee, id),
                Scheduled::Arrive {
                    to,
                    addressing,
                    out,
                } => self.arrive(to, addressing, out),
            }
        }
        None
    }

    pub fn next_aps_seq(&mut self) -> u8 {
        self.aps_seq = self.aps_seq.wrapping_add(1);
        self.aps_seq
    }

    /// The stack restarted: the stored network stays, the rest is gone.
    pub fn reset(&mut self) {
        self.up = false;
        self.permit_until = None;
        self.allow_joins = false;
        self.install_code_only = false;
        self.well_known_ok = false;
        self.join_keys.clear();
        self.endpoints.clear();
        self.groups.clear();
        self.forget_host();
    }

    pub fn nwk_of(&self, ieee: Ieee) -> Option<NodeId> {
        self.joined.get(&ieee).map(|j| j.nwk)
    }

    pub fn ieee_of(&self, nwk: NodeId) -> Option<Ieee> {
        let found = self.joined.iter().find(|(_, j)| j.nwk == nwk);
        found.map(|(i, _)| *i)
    }

    /// Form (or restore) a network.
    pub fn form(&mut self, network: SimNetwork) {
        self.network = Some(network);
        self.up = true;
    }

    /// Leave the stored network; every device is gone with it.
    pub fn leave(&mut self) -> bool {
        self.up = false;
        self.joined.clear();
        self.network.take().is_some()
    }

    /// The coordinator's outgoing frame counter moves on.
    pub fn count_frame(&mut self) {
        if let Some(n) = self.network.as_mut() {
            n.frame_counter = n.frame_counter.wrapping_add(1);
        }
    }
}
