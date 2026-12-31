//! Opening the network, joining, rejoining and leaving.

use std::time::Duration;

use tokio::time::Instant;
use zigbee_primitives::{Ieee, NodeId};

use super::delivery::Listening;
use super::{HostEvent, Joined, Mesh, MeshEvent, Scheduled};
use crate::device::{DeviceState, SimDevice};

/// Between a join and the device's announce.
const ANNOUNCE_DELAY: Duration = Duration::from_millis(30);
/// Between a device leaving and the host hearing of it.
const LEAVE_DELAY: Duration = Duration::from_millis(5);
/// The distance of one assigned network address to the next.
const NWK_STEP: NodeId = 0x1111;

fn open(until: Option<Instant>) -> bool {
    until.is_some_and(|t| Instant::now() < t)
}

fn deadline(seconds: u8) -> Option<Instant> {
    (seconds > 0).then(|| Instant::now() + Duration::from_secs(u64::from(seconds)))
}

impl Mesh {
    /// The coordinator itself accepts joins.
    pub fn permit_open(&self) -> bool {
        open(self.permit_until)
    }

    /// The routers that accept joins without the coordinator.
    pub fn open_routers(&self) -> Vec<Ieee> {
        let open = self.joined.iter().filter(|(_, j)| open(j.permit_until));
        open.map(|(i, _)| *i).collect()
    }

    /// The routers in the network.
    pub fn routers(&self) -> Vec<Ieee> {
        let router = |i: &&Ieee| self.devices.get(i).is_some_and(|d| d.router);
        self.joined.keys().filter(router).copied().collect()
    }

    /// Open (seconds > 0) or close the coordinator; devices in pairing mode join.
    pub fn permit(&mut self, seconds: u8) {
        self.permit_until = deadline(seconds);
        self.schedule_joins();
    }

    /// Open or close one router (a Mgmt_Permit_Joining_req).
    pub fn permit_router(&mut self, ieee: Ieee, seconds: u8) {
        let router = self.devices.get(&ieee).is_some_and(|d| d.router);
        if let Some(j) = self.joined.get_mut(&ieee).filter(|_| router) {
            j.permit_until = deadline(seconds);
        }
        self.schedule_joins();
    }

    /// Where `device` can join: the router it is in range of, or else the coordinator or any
    /// open router. The inner `None` is the coordinator.
    fn entrance(&self, device: &SimDevice) -> Option<Option<Ieee>> {
        let router = |ieee: Ieee| {
            let j = self.joined.get(&ieee)?;
            (j.powered && (open(j.permit_until))).then_some(Some(ieee))
        };
        match device.parent {
            Some(parent) => router(parent),
            None if self.permit_open() => Some(None),
            None => self.open_routers().into_iter().find_map(router),
        }
    }

    /// The trust center gives `device` the network key.
    fn admits(&self, device: &SimDevice) -> bool {
        if !self.up || !self.allow_joins {
            return false;
        }
        match device.install_code_key {
            Some(key) => self.join_keys.get(&device.ieee) == Some(&key),
            None => !self.install_code_only && self.well_known_ok,
        }
    }

    /// The devices in pairing mode look for an open network.
    pub fn schedule_joins(&mut self) {
        if !self.permit_open() && self.open_routers().is_empty() {
            return;
        }
        let waiting: Vec<Ieee> = (self.devices.values())
            .filter(|d| d.pairing && !self.joined.contains_key(&d.ieee))
            .map(|d| d.ieee)
            .collect();
        for ieee in waiting {
            self.schedule(self.join_delay, Scheduled::Join(ieee));
        }
    }

    fn assign_nwk(&mut self) -> NodeId {
        let nwk = self.next_nwk;
        // neither the coordinator's address nor one of the reserved ones
        self.next_nwk = match nwk.wrapping_add(NWK_STEP) {
            0 | 0xFFF8.. => 0x0001,
            next => next,
        };
        nwk
    }

    pub fn join(&mut self, ieee: Ieee) {
        let Some(device) = self.devices.get(&ieee) else {
            return;
        };
        if !self.up || self.joined.contains_key(&ieee) {
            return;
        }
        let Some(parent) = self.entrance(device) else {
            return;
        };
        if !self.admits(device) {
            if !self.allow_joins {
                self.deny(ieee, parent);
            }
            return;
        }
        let nwk = self.assign_nwk();
        let joined = Joined {
            nwk,
            parent,
            powered: true,
            listening: Listening::Always,
            held: Vec::new(),
            permit_until: None,
            state: DeviceState::default(),
        };
        self.joined.insert(ieee, joined);
        tracing::info!(%ieee, nwk = format!("{nwk:#06x}"), "sim: device joined");
        self.announce_join(ieee, false);
    }

    /// The trust center's policy refuses `ieee`, which reached the network through `parent`
    /// (`None`: the coordinator): the host hears of it, and the device stays out.
    fn deny(&mut self, ieee: Ieee, parent: Option<Ieee>) {
        let event = MeshEvent::Denied {
            nwk: self.next_nwk,
            ieee,
            parent: parent.and_then(|p| self.nwk_of(p)).unwrap_or(0),
        };
        tracing::info!(%ieee, "sim: the trust center denied the join");
        self.tell(Duration::ZERO, HostEvent::Mesh(event));
    }

    /// The host hears of a join, then of the device's announce.
    fn announce_join(&mut self, ieee: Ieee, rejoin: bool) {
        let (Some(device), Some(j)) = (self.devices.get(&ieee), self.joined.get(&ieee)) else {
            return;
        };
        let nwk = j.nwk;
        let event = MeshEvent::Joined {
            nwk,
            ieee,
            parent: j.parent.and_then(|p| self.nwk_of(p)).unwrap_or(0),
            end_device: (!device.router).then_some(device.sleepy),
            key_exchange: !device.legacy && !rejoin,
            rejoin,
        };
        let announce = device.announce(nwk);
        self.tell(Duration::ZERO, HostEvent::Mesh(event));
        self.deliver(
            ieee,
            super::Addressing::Broadcast(0xFFFD),
            announce,
            ANNOUNCE_DELAY,
        );
    }

    /// The device lost its parent and comes back with a new network address.
    pub fn rejoin(&mut self, ieee: Ieee) {
        if !self.up || !self.joined.contains_key(&ieee) {
            return;
        }
        let nwk = self.assign_nwk();
        if let Some(j) = self.joined.get_mut(&ieee) {
            j.nwk = nwk;
            j.powered = true;
        }
        self.announce_join(ieee, true);
    }

    /// Switch a device off, or on again: it announces itself with its old address.
    pub fn power(&mut self, ieee: Ieee, on: bool) {
        let Some(j) = self.joined.get_mut(&ieee) else {
            return;
        };
        let was = std::mem::replace(&mut j.powered, on);
        j.held.clear();
        if on && !was {
            let nwk = j.nwk;
            if let Some(announce) = self.devices.get(&ieee).map(|d| d.announce(nwk)) {
                self.deliver(
                    ieee,
                    super::Addressing::Broadcast(0xFFFD),
                    announce,
                    ANNOUNCE_DELAY,
                );
            }
        }
    }

    pub fn leave_device(&mut self, ieee: Ieee) {
        if let Some(j) = self.joined.remove(&ieee) {
            let left = MeshEvent::Left { nwk: j.nwk, ieee };
            self.tell(LEAVE_DELAY, HostEvent::Mesh(left));
        }
    }
}
