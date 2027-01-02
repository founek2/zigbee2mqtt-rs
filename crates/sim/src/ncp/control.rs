//! What a test does to the simulated world.

use std::time::Duration;

use zigbee_primitives::Ieee;
use zigbee_zcl::{Direction, Value};

use super::Simulator;
use crate::device::{Context, DeviceState, Outgoing, Reaction, SimDevice, Target, TuyaValue};
use crate::fault::{FaultRule, NcpFault};
use crate::mesh::HostEvent;

impl Simulator {
    /// Opt in to the synthetic Ember 8.0.2 build and saved network record fixtures.
    pub fn enable_ember_rehearsal(&self) {
        let mut state = self.lock();
        let crate::ncp::Front::Ezsp(front) = &mut state.front else {
            panic!("expected EZSP fixture")
        };
        front.enable_rehearsal();
    }

    /// Populate a synthetic application key slot without a host command.
    pub fn seed_ember_key_slot(&self, index: u8, device: Ieee) {
        let mut state = self.lock();
        let crate::ncp::Front::Ezsp(front) = &mut state.front else {
            panic!("expected EZSP fixture")
        };
        front.key_table.insert(
            u16::from(index),
            (device, zigbee_primitives::Key::default()),
        );
    }

    /// Do something to a device; returns how many frames it sends because of it.
    fn operate(
        &self,
        ieee: Ieee,
        f: impl FnOnce(&mut SimDevice, &mut DeviceState, &Context) -> Reaction,
    ) -> usize {
        self.lock().mesh.operate(ieee, f)
    }

    /// Add a device (it joins the next time the network opens, or now if it is open).
    pub fn add_device(&self, device: SimDevice) {
        let mesh = &mut self.lock().mesh;
        mesh.devices.insert(device.ieee, device);
        mesh.schedule_joins();
    }

    /// Set a device attribute, reporting it if the device was configured to.
    /// Returns how many reports were sent.
    pub fn set_attribute(
        &self,
        ieee: Ieee,
        endpoint: u8,
        cluster: u16,
        attribute: u16,
        value: Value,
    ) -> usize {
        let key = (endpoint, cluster, attribute);
        self.operate(ieee, |d, state, cx| d.set_attribute(state, cx, key, value))
    }

    /// The present value of a device's attribute (of a dimming lamp, the level it is at now).
    pub fn attribute(
        &self,
        ieee: Ieee,
        endpoint: u8,
        cluster: u16,
        attribute: u16,
    ) -> Option<Value> {
        let mut value = None;
        self.operate(ieee, |d, state, cx| {
            d.settle(state, cx.now);
            let servers = d.endpoint(endpoint).map(|e| &e.servers);
            value = servers.and_then(|s| s.get(&cluster)?.get(&attribute).cloned());
            Reaction::default()
        });
        value
    }

    /// Report an attribute now, whatever its reporting configuration says. Returns how many
    /// reports were sent: one for each binding.
    pub fn send_report(&self, ieee: Ieee, endpoint: u8, cluster: u16, attribute: u16) -> usize {
        let key = (endpoint, cluster, attribute);
        self.operate(ieee, |d, state, cx| {
            d.settle(state, cx.now);
            d.send_report(state, cx, key)
        })
    }

    /// A device sends a command of one of its client clusters to everything that is bound to it
    /// (a button press). Returns how many frames that were.
    pub fn send_command(
        &self,
        ieee: Ieee,
        endpoint: u8,
        cluster: u16,
        command: u8,
        payload: Vec<u8>,
    ) -> usize {
        let command = (Direction::ClientToServer, command, payload);
        self.operate(ieee, |d, state, cx| {
            d.send_command(state, cx, (endpoint, cluster), command)
        })
    }

    /// A device sends the coordinator a frame of your own.
    pub fn send_from(&self, ieee: Ieee, out: Outgoing) {
        let mesh = &mut self.lock().mesh;
        mesh.transmit(ieee, Target::Coordinator, out, Duration::ZERO);
    }

    /// A device sends a group a frame of your own. The coordinator hears it if the host put the
    /// coordinator into the group.
    pub fn send_to_group(&self, ieee: Ieee, group: u16, out: Outgoing) {
        let mesh = &mut self.lock().mesh;
        mesh.transmit(ieee, Target::Group(group), out, Duration::ZERO);
    }

    /// The status of a device's IAS zone changes (bit 0: alarm 1). Returns whether it told the
    /// coordinator, which it does once it is enrolled.
    pub fn set_zone_status(&self, ieee: Ieee, status: u16) -> bool {
        self.operate(ieee, |d, state, _| d.set_zone_status(state, status)) > 0
    }

    /// A Tuya datapoint changes on the device, which reports it.
    pub fn set_datapoint(&self, ieee: Ieee, dp: u8, value: TuyaValue) {
        self.operate(ieee, |d, state, cx| d.set_datapoint(state, cx, dp, value));
    }

    /// The Tuya datapoint `dp` of a device.
    pub fn datapoint(&self, ieee: Ieee, dp: u8) -> Option<TuyaValue> {
        let s = self.lock();
        s.mesh.devices.get(&ieee)?.datapoints.get(&dp).cloned()
    }

    /// A device with Poll Control asks the coordinator for work now. Returns whether it did:
    /// the cluster has to be bound.
    pub fn check_in(&self, ieee: Ieee) -> bool {
        self.operate(ieee, |d, state, cx| d.check_in_now(state, cx)) > 0
    }

    /// The device goes to sleep. Its parent keeps frames for it 7.68 s; the device gets them
    /// when it sends something, at its [long poll](SimDevice::long_poll) or with
    /// [`wake`](Simulator::wake).
    pub fn sleep(&self, ieee: Ieee) {
        self.lock().mesh.sleep(ieee);
    }

    /// The device wakes up, gets the frames that wait for it and stays awake.
    pub fn wake(&self, ieee: Ieee) {
        self.lock().mesh.wake(ieee, None);
    }

    /// The device loses power: it hears and sends nothing. So do the devices behind a router.
    pub fn power_off(&self, ieee: Ieee) {
        self.lock().mesh.power(ieee, false);
    }

    /// The device gets power again and announces itself.
    pub fn power_on(&self, ieee: Ieee) {
        self.lock().mesh.power(ieee, true);
    }

    /// The device comes back to the network with a new network address.
    pub fn rejoin(&self, ieee: Ieee) {
        self.lock().mesh.rejoin(ieee);
    }

    /// A device leaves the network by itself.
    pub fn leave(&self, ieee: Ieee) {
        self.lock().mesh.leave_device(ieee);
    }

    /// Make something go wrong, see [`Fault`](crate::Fault).
    pub fn inject(&self, rule: FaultRule) {
        self.lock().mesh.faults.push(rule);
    }

    /// Nothing goes wrong anymore.
    pub fn clear_faults(&self) {
        self.lock().mesh.faults.clear();
    }

    /// Make the coordinator itself fail, see [`NcpFault`].
    pub fn fail(&self, fault: NcpFault) {
        let mut s = self.lock();
        if let NcpFault::SlowAnswer {
            subsystem,
            id,
            delay,
        } = fault
        {
            // a setting of Z-Stack's, whether the host is connected or not
            if let crate::ncp::Front::Znp(front) = &mut s.front {
                front.slow_answer(subsystem, id, delay);
            }
            return;
        }
        s.mesh.tell(Duration::ZERO, HostEvent::Ncp(fault));
    }

    /// Pull the coordinator out: the host's port closes. Its network survives.
    pub fn disconnect(&self) {
        self.lock().mesh.disconnect();
    }

    /// The coordinator sends `frames` frames of its own (link status, routing, broadcasts): its
    /// outgoing NWK frame counter moves on.
    pub fn advance_frame_counter(&self, frames: u32) {
        if let Some(n) = self.lock().mesh.network.as_mut() {
            n.frame_counter = n.frame_counter.wrapping_add(frames);
        }
    }
}
