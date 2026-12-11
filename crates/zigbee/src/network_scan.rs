//! The network scan behind zigbee2mqtt's network map: the neighbor (and routing) tables of the
//! coordinator and every router.

use std::collections::HashMap;
use std::time::Duration;

use anyhow::Result;

use super::Zigbee;
use protocol::types::{DeviceType, Ieee};
use protocol::zdo::{Neighbor, Route};

/// The tables read from one router / the coordinator.
pub struct Scan {
    pub ieee: Ieee,
    pub nwk: u16,
    pub neighbors: Option<Vec<Neighbor>>,
    pub routes: Option<Vec<Route>>,
}

/// The result of [`Zigbee::scan_network`].
pub struct NetworkScan {
    pub scans: Vec<Scan>,
    /// The tables (`lqi`, `routingTable`) that couldn't be read, by IEEE address.
    pub failed: HashMap<Ieee, Vec<&'static str>>,
}

impl Zigbee {
    /// Reads the neighbor (and with `with_routes` the routing) table of the coordinator and each
    /// enabled router, like zigbee2mqtt: one request at a time, a pause between devices, one retry.
    pub async fn scan_network(&self, with_routes: bool) -> NetworkScan {
        tracing::info!("Starting network scan (includeRoutes '{with_routes}')");
        let mut scan = NetworkScan {
            scans: vec![],
            failed: HashMap::new(),
        };
        for d in self.devices() {
            // zigbee2mqtt `d.type !== "GreenPower" && d.type !== "EndDevice"`
            if matches!(
                d.device_type,
                DeviceType::EndDevice | DeviceType::GreenPower
            ) || self.host().device_options(d.ieee_addr).disabled()
            {
                continue;
            }
            let name = self.display_name(&d);
            tokio::time::sleep(Duration::from_secs(1)).await;
            let fails = scan.failed.entry(d.ieee_addr).or_default();
            let neighbors = match retry(|| self.lqi_table(d.nwk_addr)).await {
                Ok(n) => Some(n),
                Err(e) => {
                    tracing::error!("Failed to scan LQI table of '{name}': {e:#}");
                    fails.push("lqi");
                    None
                }
            };
            let routes = if with_routes {
                match retry(|| self.routing_table(d.nwk_addr)).await {
                    Ok(r) => Some(r),
                    Err(e) => {
                        tracing::error!("Failed to scan routing table of '{name}': {e:#}");
                        fails.push("routingTable");
                        None
                    }
                }
            } else {
                None
            };
            scan.scans.push(Scan {
                ieee: d.ieee_addr,
                nwk: d.nwk_addr,
                neighbors,
                routes,
            });
        }
        tracing::info!("Network scan finished");
        scan
    }
}

/// One retry after a second, like zigbee2mqtt.
async fn retry<T, E, F: Future<Output = Result<T, E>>>(f: impl Fn() -> F) -> Result<T, E> {
    match f().await {
        Ok(v) => Ok(v),
        Err(_) => {
            tokio::time::sleep(Duration::from_secs(1)).await;
            f().await
        }
    }
}
