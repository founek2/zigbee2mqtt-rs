//! Joins, announces and leaves: zigbee-herdsman's `onDeviceJoined`, `onDeviceAnnounce` and
//! `onDeviceLeave`.

use std::sync::Arc;

use super::super::{Changed, CoreEvent, Inner, Zigbee};
use devices::DeviceEvent;
use model::database::{Change, DeviceRecord, InterviewState};
use model::util::now_ms;
use protocol::types::{DeviceType, Ieee};

/// What hearing of a known device at an address changed.
struct Seen {
    /// Its network address changed.
    moved: bool,
    /// Its interview is pending or failed, and none runs.
    needs_interview: bool,
}

impl Zigbee {
    /// herdsman `onDeviceJoined`: zigbee2mqtt's join filter (`acceptJoiningDeviceHandler`) is
    /// asked on every join, a known device's included; an unknown device is created, and one
    /// whose interview is pending or failed is interviewed.
    pub(super) fn on_device_joined(self: &Arc<Self>, nwk: u16, ieee: Ieee) {
        if !self.accept_joining(nwk, ieee) {
            return;
        }
        let (is_new, seen) = {
            let mut inner = self.lock();
            let is_new = inner.db.by_ieee(ieee).is_none();
            if is_new {
                let id = inner.db.next_id();
                inner.db.add(DeviceRecord {
                    id,
                    device_type: DeviceType::Unknown,
                    ieee_addr: ieee,
                    nwk_addr: nwk,
                    interview_state: Some(InterviewState::Pending),
                    last_seen: Some(now_ms()),
                    ..Default::default()
                });
                inner.session.joined(ieee);
                inner.session.reset_transient(ieee);
            }
            (is_new, seen_at(&mut inner, ieee, nwk))
        };
        let Some(seen) = seen else { return };
        self.implicit_checkin(ieee);
        if is_new {
            let host = self.host();
            host.device_joined(ieee);
            tracing::info!("Device '{}' joined", host.friendly_name(ieee));
            self.emit(CoreEvent::DeviceJoined { ieee });
            self.run_on_event(ieee, DeviceEvent::Joined);
        }
        self.changed(Changed::Devices);
        self.emit(CoreEvent::DeviceSeen { ieee });
        if seen.needs_interview {
            let this = self.clone();
            self.tasks.spawn(async move {
                // logs and announces its failure; one may run already (a join and an announce)
                let _ = this.interview(ieee, false).await;
            });
        }
    }

    /// herdsman `onDeviceAnnounce`: only a known device's announce counts (its address, last
    /// seen, the implicit check-in); devices are created by joins alone, and an announce starts
    /// no interview.
    pub(super) fn on_device_announce(self: &Arc<Self>, nwk: u16, ieee: Ieee) {
        let seen = {
            let mut inner = self.lock();
            let seen = seen_at(&mut inner, ieee, nwk);
            if seen.is_some() {
                inner.session.reset_transient(ieee);
            }
            seen
        };
        let Some(seen) = seen else {
            tracing::debug!("Device announce is from unknown device '{ieee}:{nwk}'");
            return;
        };
        self.implicit_checkin(ieee);
        tracing::debug!(
            "Device '{}' announced itself",
            self.host().friendly_name(ieee)
        );
        if seen.moved {
            self.run_on_event(ieee, DeviceEvent::NetworkAddressChanged);
        }
        self.run_on_event(ieee, DeviceEvent::Announce);
        self.emit(CoreEvent::DeviceAnnounced { ieee });
        self.changed(Changed::Devices);
        self.emit(CoreEvent::DeviceSeen { ieee });
    }

    /// Whether a joining device is accepted (zigbee2mqtt's `acceptJoiningDeviceHandler`); a
    /// rejected one is asked to leave without rejoining (in the background), and nothing else
    /// changes.
    fn accept_joining(self: &Arc<Self>, nwk: u16, ieee: Ieee) -> bool {
        if self.host().accepts_joining(ieee) {
            return true;
        }
        tracing::debug!("Device '{ieee}' rejected by handler, removing it");
        let this = self.clone();
        self.tasks.spawn(async move {
            if let Err(e) = this.request_leave(nwk, ieee).await {
                tracing::error!("Failed to remove rejected device: {e:#}");
            }
        });
        false
    }

    pub(crate) fn on_device_left(&self, ieee: Ieee) {
        if self.device(ieee).is_none() {
            return;
        }
        let host = self.host();
        let friendly_name = host.friendly_name(ieee);
        // the application forgets it, the core's part included
        host.device_left(ieee);
        tracing::info!("Device '{friendly_name}' left the network");
        self.emit(CoreEvent::DeviceLeft {
            ieee,
            friendly_name,
        });
        self.changed(Changed::Devices);
    }
}

/// The known device `ieee` was heard at `nwk`: its address (herdsman saves a new one right away,
/// not `lastSeen`) and last seen; `None` for an unknown device.
fn seen_at(inner: &mut Inner, ieee: Ieee, nwk: u16) -> Option<Seen> {
    let moved = inner.db.by_ieee(ieee)?.nwk_addr != nwk;
    let change = if moved {
        Change::Structural
    } else {
        Change::Volatile
    };
    let interviewing = inner.session.is_interviewing(ieee);
    let interviewed = inner.db.update(ieee, change, |dev| {
        dev.nwk_addr = nwk;
        dev.last_seen = Some(now_ms());
        dev.is_interviewed()
    })?;
    Some(Seen {
        moved,
        needs_interview: !interviewed && !interviewing,
    })
}
