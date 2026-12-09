//! `passlist` / `blocklist`: devices that may not join are asked to leave when they join
//! (zigbee-herdsman `onDeviceJoined` with zigbee2mqtt's `acceptJoiningDeviceHandler`) and
//! are removed from the network at start (zigbee2mqtt `Zigbee.start`).

use std::sync::Arc;

use anyhow::Context;

use super::{Controller, RemoveDevice};
use crate::types::Ieee;

impl Controller {
    /// Whether a new device (joined or announced) is accepted; a rejected one is asked to leave
    /// without rejoining (in the background) and is not added.
    pub(super) fn accept_joining(self: &Arc<Self>, nwk: u16, ieee: Ieee) -> bool {
        if self.read(|v| v.config.settings().accepts_joining(ieee)) {
            return true;
        }
        tracing::debug!("Device '{ieee}' rejected by handler, removing it");
        let this = self.clone();
        tokio::spawn(async move {
            if let Err(e) = this.request_leave(nwk, ieee).await {
                tracing::error!("Failed to remove rejected device: {e:#}");
            }
        });
        false
    }

    /// zigbee2mqtt `Zigbee.start`: with a passlist, every device not on it is removed from the
    /// network, else every device on the blocklist (their settings are kept).
    pub async fn remove_unwelcome_devices(&self) {
        let (passlist, blocklist) = self.read(|v| {
            let s = &v.config.settings();
            (s.passlist.clone(), s.blocklist.clone())
        });
        let mut unwelcome = vec![];
        if passlist.is_empty() {
            for entry in blocklist {
                // compared as strings, like zigbee2mqtt
                let device = Ieee::parse_exact(&entry).and_then(|ieee| self.device(ieee));
                match device {
                    Some(d) if d.is_coordinator() => {}
                    Some(d) => {
                        tracing::warn!(
                            "Device on blocklist currently on the network ({entry}), removing..."
                        );
                        unwelcome.push(d.ieee_addr);
                    }
                    None => tracing::debug!(
                        "Ignoring blocklist device {entry}, not currently on the network"
                    ),
                }
            }
        } else {
            for d in self.devices() {
                if !d.is_coordinator() && !passlist.contains(&d.ieee_addr.to_string()) {
                    tracing::warn!(
                        "Device not on passlist currently on the network ({}), removing...",
                        d.ieee_addr
                    );
                    unwelcome.push(d.ieee_addr);
                }
            }
        }
        let how = RemoveDevice {
            keep_config: true,
            ..RemoveDevice::default()
        };
        for ieee in unwelcome {
            if let Err(e) = self
                .remove_device(ieee, how)
                .await
                .with_context(|| format!("Failed to remove {ieee}"))
            {
                tracing::error!("{e:#}");
            }
        }
    }
}
