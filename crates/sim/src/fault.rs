//! Things that go wrong, on request of a test.

use std::time::Duration;

use zigbee_primitives::Ieee;
use zigbee_zcl::{Frame, FrameType};

use crate::device::Outgoing;

/// What goes wrong with a frame the coordinator sends to a device.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    /// The device never gets it: nobody acknowledges it.
    Lost,
    /// The device gets it and acts on it, but its answer is lost.
    NoAnswer,
    /// The device's answer takes this much longer.
    Delay(Duration),
    /// The device refuses the request with this ZCL or ZDO status.
    Status(u8),
    /// The coordinator's stack is busy and refuses to send it.
    Busy,
}

/// What goes wrong with the coordinator itself, on its serial line.
/// [`Simulator::fail`](crate::Simulator::fail) makes it happen. `Reset`, `Error` and `Hang` are
/// the EmberZNet NCP's, `SlowAnswer` Z-Stack's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NcpFault {
    /// The NCP reboots on its own: it sends an RSTACK with this reset code (`RESET_WATCHDOG`
    /// 0x03, ...) that nobody asked for, and forgets the protocol version it negotiated. It talks
    /// again once the host resets it. Its network stays, as in its NVM3.
    Reset(u8),
    /// The NCP sends an ASH ERROR frame with this code
    /// (`ERROR_EXCEEDED_MAXIMUM_ACK_TIMEOUT_COUNT` 0x51, ...) and ignores everything until the
    /// host resets it.
    Error(u8),
    /// The NCP stops answering while its port stays open (its radio or firmware hangs): it
    /// takes what the host writes and sends nothing, not even an acknowledgement.
    Hang,
    /// Z-Stack answers this command (MT subsystem and command ID) only after `delay`, from now
    /// on: `startupFromApp` and `bdbStartCommissioning` answer once the stack has started,
    /// which takes seconds on some firmware.
    SlowAnswer {
        subsystem: u8,
        id: u8,
        delay: Duration,
    },
}

/// Which frames a [`Fault`] hits: [`Fault::to`] a device, narrowed to a cluster or a command,
/// once unless told otherwise. [`Simulator::inject`](crate::Simulator::inject) puts it in place.
#[derive(Debug, Clone)]
pub struct FaultRule {
    fault: Fault,
    device: Ieee,
    cluster: Option<u16>,
    command: Option<(FrameType, u8)>,
    skip: usize,
    times: usize,
}

impl Fault {
    /// The next frame to `device` meets this fault.
    pub fn to(self, device: Ieee) -> FaultRule {
        FaultRule {
            fault: self,
            device,
            cluster: None,
            command: None,
            skip: 0,
            times: 1,
        }
    }
}

impl FaultRule {
    /// Only frames of this cluster (a ZDO request is a cluster too).
    pub fn cluster(mut self, cluster: u16) -> Self {
        self.cluster = Some(cluster);
        self
    }

    /// Only this command of the cluster.
    pub fn command(mut self, command: u8) -> Self {
        self.command = Some((FrameType::Cluster, command));
        self
    }

    /// Only this global command (0x00: read attributes).
    pub fn global_command(mut self, command: u8) -> Self {
        self.command = Some((FrameType::Global, command));
        self
    }

    /// Let this many matching frames through first.
    pub fn after(mut self, frames: usize) -> Self {
        self.skip = frames;
        self
    }

    /// Hit this many matching frames.
    pub fn times(mut self, times: usize) -> Self {
        self.times = times;
        self
    }

    /// Hit every matching frame until [`Simulator::clear_faults`](crate::Simulator::clear_faults).
    pub fn always(self) -> Self {
        self.times(usize::MAX)
    }

    pub(crate) fn matches(&self, device: Ieee, out: &Outgoing) -> bool {
        let command =
            || Frame::parse(&out.payload).map(|f| (f.header.frame_type, f.header.command));
        self.device == device
            && self.cluster.is_none_or(|c| c == out.cluster)
            && self.command.is_none_or(|c| command() == Ok(c))
    }

    pub(crate) fn is_busy(&self) -> bool {
        self.fault == Fault::Busy
    }

    /// A matching frame: the fault, unless the rule lets this one through.
    pub(crate) fn take(&mut self) -> Option<Fault> {
        if self.skip > 0 {
            self.skip -= 1;
            return None;
        }
        self.times = self.times.saturating_sub(1);
        Some(self.fault)
    }

    pub(crate) fn is_spent(&self) -> bool {
        self.times == 0
    }
}
