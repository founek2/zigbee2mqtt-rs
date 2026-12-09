//! `bridge/health` (zigbee2mqtt's health extension): process, OS, MQTT and per device figures,
//! published every `health.interval` minutes. Process and OS figures come from [`crate::sysinfo`].

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use serde_json::{Map, Value as Json, json};

use super::Bridge;
use crate::sysinfo;
use crate::types::Ieee;
use crate::util::now_ms;

/// Message / leave counters per device, since the start.
#[derive(Default)]
pub(super) struct HealthStats {
    devices: HashMap<Ieee, DeviceStats>,
}

#[derive(Default)]
struct DeviceStats {
    messages: u64,
    leave_count: u64,
    network_address_changes: u64,
    /// last known network address
    nwk: Option<u16>,
}

impl HealthStats {
    pub(super) fn message(&mut self, ieee: Ieee) {
        self.devices.entry(ieee).or_default().messages += 1;
    }

    pub(super) fn left(&mut self, ieee: Ieee) {
        self.devices.entry(ieee).or_default().leave_count += 1;
    }

    /// Counts a changed network address of a device seen before.
    pub(super) fn network_address(&mut self, ieee: Ieee, nwk: u16) {
        let s = self.devices.entry(ieee).or_default();
        if s.nwk.is_some_and(|old| old != nwk) {
            s.network_address_changes += 1;
        }
        s.nwk = Some(nwk);
    }

    /// zigbee2mqtt `clearStats`: the counters start from 0. The known network addresses stay,
    /// so a change is still noticed.
    fn reset(&mut self) {
        for s in self.devices.values_mut() {
            *s = DeviceStats {
                nwk: s.nwk,
                ..DeviceStats::default()
            };
        }
    }

    fn devices_json(&self, uptime_sec: f64) -> Map<String, Json> {
        self.devices
            .iter()
            .filter(|(_, s)| s.messages > 0 || s.leave_count > 0 || s.network_address_changes > 0)
            .map(|(ieee, s)| {
                #[expect(
                    clippy::cast_precision_loss,
                    reason = "message counts are far below 2^52"
                )]
                let per_sec = if uptime_sec > 0.0 {
                    round2(s.messages as f64 / uptime_sec)
                } else {
                    0.0
                };
                (
                    ieee.to_string(),
                    json!({
                        "messages": s.messages,
                        "messages_per_sec": per_sec,
                        "leave_count": s.leave_count,
                        "network_address_changes": s.network_address_changes,
                    }),
                )
            })
            .collect()
    }
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

impl Bridge {
    /// The `bridge/health` payload.
    pub fn health_json(&self) -> Json {
        let uptime = self.started.elapsed().as_secs_f64();
        let rss_kb = sysinfo::process_rss_kb().unwrap_or_default();
        let (total_kb, available_kb) = sysinfo::system_memory_kb().unwrap_or_default();
        let percent = |kb: f64| {
            if total_kb > 0.0 {
                round2(kb / total_kb * 100.0)
            } else {
                0.0
            }
        };
        let (connected, published, received) = self.bus.mqtt_stats().snapshot();
        // network address changes are noticed here, from the database
        let addresses: Vec<(Ieee, u16)> = self.app.zigbee().read(|v| {
            v.db.devices()
                .filter(|d| !d.is_coordinator())
                .map(|d| (d.ieee_addr, d.nwk_addr))
                .collect()
        });
        let devices = {
            let mut stats = self.health.lock();
            for (ieee, nwk) in &addresses {
                stats.network_address(*ieee, *nwk);
            }
            stats.devices_json(uptime)
        };
        json!({
            "healthy": true,
            "response_time": now_ms(),
            "process": {
                "uptime_sec": uptime.round(),
                "memory_used_mb": round2(rss_kb / 1024.0),
                "memory_percent": percent(rss_kb),
            },
            "os": {
                "load_average": sysinfo::load_average(),
                "memory_used_mb": round2((total_kb - available_kb) / 1024.0),
                "memory_percent": percent(total_kb - available_kb),
            },
            "mqtt": {
                "connected": connected,
                "queued": 0,
                "published": published,
                "received": received,
            },
            "devices": devices,
        })
    }

    /// zigbee2mqtt `checkHealth`: the `bridge/health` payload; with `health.reset_on_check` (read
    /// now) the counters start from 0 afterwards.
    fn check_health(&self) -> Json {
        let health = self.health_json();
        if self.app.settings().borrow().health.reset_on_check {
            self.health.lock().reset();
            self.bus.mqtt_stats().reset_counts();
        }
        health
    }

    /// Publishes `bridge/health` now and then every `health.interval` minutes.
    pub(super) fn spawn_health(self: &Arc<Self>) {
        let minutes = self
            .app
            .read(|v| v.config.settings().health.interval)
            .max(1.0);
        let this = self.clone();
        self.tasks.spawn(async move {
            let mut tick = tokio::time::interval(Duration::from_secs_f64(minutes * 60.0));
            loop {
                tick.tick().await;
                // retained with QoS 1 and written with `JSON.stringify`, like zigbee2mqtt
                let health = this.check_health().to_string();
                this.bus.publish_verbatim("bridge/health", health, true, 1);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_counters() {
        let (a, b) = (Ieee(0x0012_4b00_0000_0001), Ieee(0x0012_4b00_0000_0002));
        let mut s = HealthStats::default();
        s.message(a);
        s.message(a);
        s.left(a);
        s.network_address(a, 0x1234);
        s.network_address(a, 0x1234);
        s.network_address(a, 0x4321);
        s.network_address(b, 0x0001);
        let d = s.devices_json(4.0);
        assert_eq!(
            d["0x00124b0000000001"],
            json!({"messages": 2, "messages_per_sec": 0.5, "leave_count": 1, "network_address_changes": 1})
        );
        assert!(
            !d.contains_key("0x00124b0000000002"),
            "devices without activity are left out"
        );
    }

    /// zigbee2mqtt `health.ts`: `if (settings.get().health.reset_on_check) this.clearStats()`
    /// after each check, read when checking.
    #[tokio::test]
    async fn reset_on_check_clears_the_counters_after_a_check() {
        let (bridge, bus, dir) = super::super::bridge::test_support::test_bridge(
            "health-reset",
            "homeassistant: false\n",
        );
        let a = Ieee(0x0012_4b00_0000_0001);
        let messages = |health: &Json| health["devices"]["0x00124b0000000001"]["messages"].clone();
        bridge.health.lock().message(a);
        bus.mqtt_stats().count_published();
        assert_eq!(messages(&bridge.check_health()), 1);
        assert_eq!(
            messages(&bridge.check_health()),
            1,
            "kept without reset_on_check"
        );
        let options = json!({"health": {"reset_on_check": true}});
        let restart = bridge
            .app
            .apply_options(options.as_object().unwrap())
            .await
            .unwrap();
        assert!(!restart, "health.reset_on_check is live");
        let health = bridge.check_health();
        assert_eq!(messages(&health), 1);
        assert_eq!(health["mqtt"]["published"], 1);
        let health = bridge.check_health();
        assert_eq!(health["devices"], json!({}), "counted again from 0");
        assert_eq!(health["mqtt"]["published"], 0);
        let _ = std::fs::remove_dir_all(dir);
    }
}
