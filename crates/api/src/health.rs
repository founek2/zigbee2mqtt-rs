//! `bridge/health` (zigbee2mqtt's health extension): process, OS, MQTT and per device figures,
//! published every `health.interval` minutes. Process and OS figures come from [`crate::sysinfo`].

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use std::time::Instant;

use serde::Serialize;

use super::Bridge;
use crate::bus::{Body, Scope};
use crate::sysinfo;
use app::config::Delivery;
use model::util::now_ms;
use protocol::types::Ieee;

/// Message / leave counters per device, since the start or the last reset (zigbee2mqtt's
/// `eventBus.stats.devices`).
#[derive(Default)]
pub(super) struct HealthStats {
    devices: HashMap<Ieee, DeviceStats>,
}

#[derive(Default)]
struct DeviceStats {
    messages: u64,
    /// the first message counted (`lastSeenChanges.first`)
    first: Option<Instant>,
    leave_count: u64,
    network_address_changes: u64,
    /// last known network address
    nwk: Option<u16>,
}

/// `bridge/health`, in zigbee2mqtt's key order (it writes it with `JSON.stringify`).
#[derive(Debug, Serialize)]
pub(super) struct Health {
    response_time: i64,
    os: OsHealth,
    process: ProcessHealth,
    mqtt: MqttHealth,
    devices: BTreeMap<String, DeviceHealth>,
}

#[derive(Debug, Serialize)]
struct OsHealth {
    load_average: Vec<f64>,
    memory_used_mb: f64,
    memory_percent: f64,
}

#[derive(Debug, Serialize)]
struct ProcessHealth {
    uptime_sec: f64,
    memory_used_mb: f64,
    memory_percent: f64,
}

#[derive(Debug, Serialize)]
struct MqttHealth {
    connected: bool,
    queued: u64,
    published: u64,
    received: u64,
}

#[derive(Debug, PartialEq, Serialize)]
struct DeviceHealth {
    messages: u64,
    messages_per_sec: f64,
    leave_count: u64,
    network_address_changes: u64,
}

impl HealthStats {
    pub(super) fn message(&mut self, ieee: Ieee) {
        let s = self.devices.entry(ieee).or_default();
        s.messages += 1;
        s.first.get_or_insert_with(Instant::now);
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

    /// The devices with something counted; messages per second since the first message.
    fn devices(&self, now: Instant) -> BTreeMap<String, DeviceHealth> {
        self.devices
            .iter()
            .filter(|(_, s)| s.messages > 0 || s.leave_count > 0 || s.network_address_changes > 0)
            .map(|(ieee, s)| {
                let elapsed = s.first.map(|first| now.duration_since(first).as_secs_f64());
                #[expect(
                    clippy::cast_precision_loss,
                    reason = "message counts are far below 2^52"
                )]
                let per_sec = match elapsed {
                    Some(secs) if secs > 0.0 => round4(s.messages as f64 / secs),
                    _ => 0.0,
                };
                let health = DeviceHealth {
                    messages: s.messages,
                    messages_per_sec: per_sec,
                    leave_count: s.leave_count,
                    network_address_changes: s.network_address_changes,
                };
                (ieee.to_string(), health)
            })
            .collect()
    }
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn round4(v: f64) -> f64 {
    (v * 10_000.0).round() / 10_000.0
}

impl Bridge {
    /// Counts the network addresses in the database that changed since the last call.
    fn note_network_addresses(&self) {
        let addresses: Vec<(Ieee, u16)> = self.app.zigbee().read(|v| {
            v.db.devices()
                .filter(|d| !d.is_coordinator())
                .map(|d| (d.ieee_addr, d.nwk_addr))
                .collect()
        });
        let mut stats = self.health.lock();
        for (ieee, nwk) in addresses {
            stats.network_address(ieee, nwk);
        }
    }

    /// The `bridge/health` payload (zigbee2mqtt `checkHealth`).
    fn health(&self) -> Health {
        let uptime = self.started.elapsed().as_secs_f64();
        let rss_kb = sysinfo::process_rss_kb().unwrap_or_default();
        let (total_kb, available_kb) = sysinfo::system_memory_kb().unwrap_or_default();
        let percent = |kb: f64| {
            if total_kb > 0.0 {
                round4(kb / total_kb * 100.0)
            } else {
                0.0
            }
        };
        let (connected, published, received) = self.bus.mqtt_stats().snapshot();
        self.note_network_addresses();
        let devices = self.health.lock().devices(Instant::now());
        Health {
            response_time: now_ms(),
            os: OsHealth {
                load_average: sysinfo::load_average(),
                memory_used_mb: round2((total_kb - available_kb) / 1024.0),
                memory_percent: percent(total_kb - available_kb),
            },
            process: ProcessHealth {
                uptime_sec: uptime.floor(),
                memory_used_mb: round2(rss_kb / 1024.0),
                memory_percent: percent(rss_kb),
            },
            mqtt: MqttHealth {
                connected,
                queued: 0,
                published,
                received,
            },
            devices,
        }
    }

    /// zigbee2mqtt `checkHealth`: the `bridge/health` payload; with `health.reset_on_check` (read
    /// now) the counters start from 0 afterwards.
    fn check_health(&self) -> Health {
        let health = self.health();
        if self.app.settings().borrow().health.reset_on_check {
            self.health.lock().reset();
            self.bus.mqtt_stats().reset_counts();
        }
        health
    }

    /// Publishes `bridge/health` every `health.interval` minutes, the first time after one interval
    /// (zigbee2mqtt's `setInterval`).
    pub(super) fn spawn_health(self: &Arc<Self>) {
        let minutes = self
            .app
            .read(|v| v.config.settings().health.interval)
            .max(1.0);
        // those of the start, so that a change before the first message counts
        self.note_network_addresses();
        let this = self.clone();
        self.tasks.spawn(async move {
            // zigbee2mqtt's `setInterval(.., interval * 60 * 1000)`
            let every = protocol::js::timer_delay(minutes * 60_000.0);
            let mut tick = tokio::time::interval_at(tokio::time::Instant::now() + every, every);
            loop {
                tick.tick().await;
                // retained with QoS 1 and written with `JSON.stringify`, like zigbee2mqtt
                let health = serde_json::to_string(&this.check_health());
                let health = health.expect("bridge/health serializes");
                let (health, delivery) = (Body::verbatim(health), Delivery::retained(1));
                (this.bus).publish_with("bridge/health", health, delivery, Scope::All);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use serde_json::{Value as Json, json};

    use super::*;
    use model::database::Change;

    /// zigbee2mqtt health.ts: a `setInterval` of `health.interval` minutes (10 by default), so
    /// nothing at the start, where there is no connection to the broker yet. What happens before
    /// the first message is counted in it.
    #[tokio::test(start_paused = true)]
    async fn the_first_message_comes_after_one_interval() {
        let ieee = Ieee(0x0012_4b00_0000_0001);
        let record = json!({
            "id": 2, "type": "EndDevice", "ieeeAddr": ieee, "nwkAddr": 0x1234, "epList": [1],
            "endpoints": {}, "interviewCompleted": true, "meta": {}
        });
        let (bridge, bus, dir) = super::super::bridge::test_support::test_bridge_with(
            "health-first",
            "homeassistant:\n  enabled: false\n",
            &[record],
        );
        let mut rx = bus.subscribe();
        bridge.spawn_health();
        let mut after = async |secs: u64| {
            tokio::time::sleep(Duration::from_secs(secs)).await;
            std::iter::from_fn(|| rx.try_recv().ok())
                .filter(|p| p.topic == "bridge/health")
                .map(|p| serde_json::from_str(&p.payload).unwrap())
                .collect::<Vec<Json>>()
        };
        let zigbee = bridge.app.zigbee();
        zigbee.update_device(ieee, Change::Structural, |d| d.nwk_addr = 0x4321);
        assert_eq!(after(599).await.len(), 0);
        let first = after(2).await;
        assert_eq!(first.len(), 1);
        let device = &first[0]["devices"]["0x00124b0000000001"];
        assert_eq!(device["network_address_changes"], 1);
        assert_eq!(after(598).await.len(), 0);
        assert_eq!(after(2).await.len(), 1);
        let _ = std::fs::remove_dir_all(dir);
    }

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
        // messages per second since the first message (zigbee2mqtt `lastSeenChanges.first`)
        let first = Instant::now();
        s.devices.get_mut(&a).unwrap().first = Some(first);
        let d = s.devices(first + Duration::from_secs(3));
        assert_eq!(
            serde_json::to_value(&d["0x00124b0000000001"]).unwrap(),
            json!({"messages": 2, "messages_per_sec": 0.6667, "leave_count": 1, "network_address_changes": 1})
        );
        assert!(
            !d.contains_key("0x00124b0000000002"),
            "devices without activity are left out"
        );
    }

    /// zigbee2mqtt health.ts `checkHealth`: written with `JSON.stringify`, so in its key order,
    /// without a `healthy` key.
    #[tokio::test]
    async fn health_keys_in_zigbee2mqtts_order() {
        let (bridge, _bus, dir) = super::super::bridge::test_support::test_bridge(
            "health-order",
            "homeassistant:\n  enabled: false\n",
        );
        let text = serde_json::to_string(&bridge.health()).unwrap();
        let health: Json = serde_json::from_str(&text).unwrap();
        assert!(health["response_time"].as_i64().unwrap() > 0);
        // read from /proc: other systems report 0
        if cfg!(target_os = "linux") {
            assert!(health["process"]["memory_used_mb"].as_f64().unwrap() > 0.0);
        }
        assert_eq!(health["mqtt"]["connected"], false);
        assert_eq!(health["devices"], json!({}));
        let keys = |v: &Json| v.as_object().unwrap().keys().cloned().collect::<Vec<_>>();
        assert_eq!(
            keys(&health),
            ["response_time", "os", "process", "mqtt", "devices"]
        );
        assert_eq!(
            keys(&health["os"]),
            ["load_average", "memory_used_mb", "memory_percent"]
        );
        assert_eq!(
            keys(&health["process"]),
            ["uptime_sec", "memory_used_mb", "memory_percent"]
        );
        assert_eq!(
            keys(&health["mqtt"]),
            ["connected", "queued", "published", "received"]
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    /// zigbee2mqtt `health.ts`: `if (settings.get().health.reset_on_check) this.clearStats()`
    /// after each check, read when checking.
    #[tokio::test]
    async fn reset_on_check_clears_the_counters_after_a_check() {
        let (bridge, bus, dir) = super::super::bridge::test_support::test_bridge(
            "health-reset",
            "homeassistant:\n  enabled: false\n",
        );
        let a = Ieee(0x0012_4b00_0000_0001);
        let check = || serde_json::to_value(bridge.check_health()).unwrap();
        let messages = |health: &Json| health["devices"]["0x00124b0000000001"]["messages"].clone();
        bridge.health.lock().message(a);
        bus.mqtt_stats().count_published();
        assert_eq!(messages(&check()), 1);
        assert_eq!(messages(&check()), 1, "kept without reset_on_check");
        let options = json!({"health": {"reset_on_check": true}});
        let restart = bridge
            .app
            .apply_options(options.as_object().unwrap())
            .await
            .unwrap();
        assert!(!restart, "health.reset_on_check is live");
        let health = check();
        assert_eq!(messages(&health), 1);
        assert_eq!(health["mqtt"]["published"], 1);
        let health = check();
        assert_eq!(health["devices"], json!({}), "counted again from 0");
        assert_eq!(health["mqtt"]["published"], 0);
        let _ = std::fs::remove_dir_all(dir);
    }
}
