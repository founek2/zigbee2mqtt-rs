//! Simulated coordinators (`crates/sim`) for the adapter's tests and the end-to-end tests of
//! the layers above.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use tokio::io::DuplexStream;
use zigbee_primitives::Ieee as SimIeee;
use zigbee_sim::{SimConfig, SimDevice, SimNcp, Simulator};

/// A simulator playing `ncp` with the coordinator address `ieee` and `devices` in range.
pub fn simulator(ncp: SimNcp, ieee: u64, devices: Vec<SimDevice>) -> Simulator {
    Simulator::new(SimConfig {
        ncp,
        ieee: SimIeee(ieee),
        devices,
        join_delay: Duration::from_millis(50),
        reply_delay: Duration::from_millis(5),
        ..Default::default()
    })
}

/// The host end of a new connection to `sim` (as if the dongle was plugged in again: the
/// simulator keeps its stored network).
pub fn connect(sim: &Simulator) -> DuplexStream {
    let (host, ncp) = tokio::io::duplex(4096);
    let sim = sim.clone();
    tokio::spawn(async move {
        let _ = sim.serve(ncp).await;
    });
    host
}

/// A new empty directory (unique within the test run).
pub fn temp_dir(name: &str) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("z2m-rs-sim-{}-{n}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a test directory in the temporary directory");
    dir
}

/// Polls `f` every 10 ms for up to `seconds`.
pub async fn wait_for<T>(seconds: u64, mut f: impl FnMut() -> Option<T>) -> Option<T> {
    for _ in 0..seconds * 100 {
        if let Some(v) = f() {
            return Some(v);
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    None
}

/// Opens the network of `adapter` and waits until the device `ieee` of `sim` joined; its network
/// address.
pub async fn joined(adapter: &dyn crate::Adapter, sim: &Simulator, ieee: u64) -> u16 {
    let open = adapter.permit_join(60, crate::JoinScope::Network).await;
    open.expect("the network opens");
    wait_for(5, || {
        let joined = sim.snapshot().joined;
        joined
            .iter()
            .find(|(i, _)| i.0 == ieee)
            .map(|(_, nwk)| *nwk)
    })
    .await
    .expect("the device joins")
}

/// zigbee-herdsman's `permitJoin(time, 0)` against `permitJoin(time)`: opening the whole network
/// opens the router `router` too (a Mgmt_Permit_Joining_req broadcast); opening it through the
/// coordinator opens the coordinator alone, broadcasts nothing, and `newcomer` joins through it.
pub async fn permit_join_scopes(
    adapter: &dyn crate::Adapter,
    sim: &Simulator,
    router: u64,
    newcomer: u64,
) {
    sim.add_device(SimDevice::plug(SimIeee(router)));
    joined(adapter, sim, router).await;
    // the broadcast reaches the routers already in the network
    let open = adapter.permit_join(60, crate::JoinScope::Network).await;
    open.expect("the network opens");
    let router_open = wait_for(5, || {
        (sim.snapshot().open_routers == [SimIeee(router)]).then_some(())
    });
    router_open
        .await
        .expect("the whole network opens the router");
    let close = adapter.permit_join(0, crate::JoinScope::Network).await;
    close.expect("joining closes");

    let open = adapter.permit_join(60, crate::JoinScope::Coordinator).await;
    open.expect("the coordinator opens");
    let s = sim.snapshot();
    assert!(s.permit_join, "the coordinator is open");
    assert_eq!(s.open_routers, [], "nothing was broadcast");
    sim.add_device(SimDevice::plug(SimIeee(newcomer)));
    let joins = wait_for(5, || {
        let joined = sim.snapshot().joined;
        joined.iter().any(|(i, _)| i.0 == newcomer).then_some(())
    });
    joins
        .await
        .expect("the newcomer joins through the coordinator");
    assert_eq!(sim.snapshot().open_routers, [], "the router stays closed");
}

/// The next message `wanted` takes, within `within`.
pub async fn next_message(
    events: &mut tokio::sync::mpsc::Receiver<crate::AdapterEvent>,
    within: Duration,
    wanted: impl Fn(&crate::AdapterEvent) -> bool,
) -> Option<crate::AdapterEvent> {
    tokio::time::timeout(within, async {
        loop {
            let event = events.recv().await.expect("the adapter runs");
            if wanted(&event) {
                return event;
            }
        }
    })
    .await
    .ok()
}

/// A Z-Stack 3.x.0 coordinator.
pub mod znp {
    use std::path::Path;
    use std::time::Duration;

    use tokio::sync::mpsc;
    use zigbee_sim::{SimDevice, SimNcp, Simulator};
    use zigbee_znp::client::ClientConfig;

    use crate::znp::{StartOptions, ZnpAdapter};
    use crate::{AdapterEvent, NetworkConfig};

    /// The simulated coordinator's IEEE address.
    pub const COORDINATOR: u64 = 0x0012_4b00_1122_3344;

    /// The network the tests configure.
    pub fn network() -> NetworkConfig {
        NetworkConfig {
            pan_id: 0x1a62,
            ext_pan_id: [1, 2, 3, 4, 5, 6, 7, 8],
            network_key: [7; 16],
            channel: 15,
        }
    }

    /// A coordinator with `devices` in range.
    pub fn simulator(devices: Vec<SimDevice>) -> Simulator {
        super::simulator(SimNcp::Znp { product: 1 }, COORDINATOR, devices)
    }

    /// The adapter started on `sim` with short timeouts.
    pub async fn start(
        sim: &Simulator,
        network: NetworkConfig,
        backup: &Path,
    ) -> (ZnpAdapter, mpsc::Receiver<AdapterEvent>) {
        try_start(sim, network, backup)
            .await
            .expect("adapter starts")
    }

    /// [`start`], or why it didn't start.
    pub async fn try_start(
        sim: &Simulator,
        network: NetworkConfig,
        backup: &Path,
    ) -> anyhow::Result<(ZnpAdapter, mpsc::Receiver<AdapterEvent>)> {
        let client = ClientConfig {
            response_timeout: Duration::from_secs(2),
            skip_bootloader: false,
            bootloader_delay: Duration::ZERO,
            ..Default::default()
        };
        let options = StartOptions {
            client,
            nib_settle_delay: Duration::from_millis(50),
        };
        ZnpAdapter::start_with(super::connect(sim), "sim", options, network, backup).await
    }
}

/// An EmberZNet 7.4.4 NCP (EZSP v13).
pub mod ezsp {
    use std::path::Path;

    use tokio::sync::mpsc;
    use zigbee_sim::{SimDevice, SimNcp, Simulator};

    use crate::ezsp::{EzspAdapter, StreamTransport};
    use crate::{AdapterEvent, NetworkConfig};

    /// The NCP's factory EUI64.
    pub const NCP_IEEE: u64 = 0x0102_0304_0506_0708;

    /// The network the tests configure.
    pub fn network() -> NetworkConfig {
        NetworkConfig {
            pan_id: 0x1a62,
            ext_pan_id: [0xdd; 8],
            network_key: [7; 16],
            channel: 11,
        }
    }

    /// An NCP with `devices` in range.
    pub fn simulator(devices: Vec<SimDevice>) -> Simulator {
        simulator_with(13, devices)
    }

    /// [`simulator`] speaking another EZSP version.
    pub fn simulator_with(protocol: u8, devices: Vec<SimDevice>) -> Simulator {
        super::simulator(SimNcp::Ezsp { protocol }, NCP_IEEE, devices)
    }

    /// The adapter started on `sim`.
    pub async fn start(
        sim: &Simulator,
        network: NetworkConfig,
        backup: &Path,
    ) -> (EzspAdapter, mpsc::Receiver<AdapterEvent>) {
        try_start(sim, network, backup)
            .await
            .expect("adapter starts")
    }

    /// [`start`], or why it didn't start.
    pub async fn try_start(
        sim: &Simulator,
        network: NetworkConfig,
        backup: &Path,
    ) -> anyhow::Result<(EzspAdapter, mpsc::Receiver<AdapterEvent>)> {
        EzspAdapter::start_with(
            StreamTransport::new(super::connect(sim)),
            "sim",
            network,
            backup,
        )
        .await
    }
}

/// A ConBee II (deCONZ firmware 0x26780700).
pub mod deconz {
    use std::path::Path;

    use protocol::pace::Pace;
    use tokio::sync::mpsc;
    use zigbee_sim::{SimDevice, SimNcp, Simulator};

    use crate::deconz::DeconzAdapter;
    use crate::{AdapterEvent, NetworkConfig};

    /// The stick's factory IEEE address (dresden elektronik's OUI).
    pub const COORDINATOR: u64 = 0x0021_2eff_ff01_0203;

    /// The network the tests configure.
    pub fn network() -> NetworkConfig {
        NetworkConfig {
            pan_id: 0x1a62,
            ext_pan_id: [0xdd, 0xdd, 0xdd, 0xdd, 0xdd, 0xdd, 0xdd, 0x01],
            network_key: [7; 16],
            channel: 20,
        }
    }

    /// A stick with `devices` in range, as shipped: a coordinator without a network.
    pub fn simulator(devices: Vec<SimDevice>) -> Simulator {
        simulator_with(COORDINATOR, devices)
    }

    /// [`simulator`] with the factory IEEE address `ieee`.
    pub fn simulator_with(ieee: u64, devices: Vec<SimDevice>) -> Simulator {
        super::simulator(SimNcp::Deconz, ieee, devices)
    }

    /// The adapter started on `sim`.
    pub async fn start(
        sim: &Simulator,
        network: NetworkConfig,
        backup: &Path,
    ) -> (DeconzAdapter, mpsc::Receiver<AdapterEvent>) {
        try_start(sim, network, backup)
            .await
            .expect("adapter starts")
    }

    /// [`start`], or why it didn't start.
    pub async fn try_start(
        sim: &Simulator,
        network: NetworkConfig,
        backup: &Path,
    ) -> anyhow::Result<(DeconzAdapter, mpsc::Receiver<AdapterEvent>)> {
        DeconzAdapter::start_with(super::connect(sim), "sim", network, Pace::default(), backup)
            .await
    }
}
