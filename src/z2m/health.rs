//! `bridge/health` (zigbee2mqtt's health extension): process, OS, MQTT and per device figures,
//! published every `health.interval` minutes. Process and OS figures come from `/proc` (Linux).

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use serde_json::{Map, Value as Json, json};

use super::Bridge;
use crate::util::now_ms;

/// Message / leave counters per device, since the start.
#[derive(Default)]
pub(super) struct HealthStats {
    devices: HashMap<String, DeviceStats>,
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
    pub(super) fn message(&mut self, ieee: &str) {
        self.devices.entry(ieee.to_string()).or_default().messages += 1;
    }

    pub(super) fn left(&mut self, ieee: &str) {
        self.devices
            .entry(ieee.to_string())
            .or_default()
            .leave_count += 1;
    }

    /// Counts a changed network address of a device seen before.
    pub(super) fn network_address(&mut self, ieee: &str, nwk: u16) {
        let s = self.devices.entry(ieee.to_string()).or_default();
        if s.nwk.is_some_and(|old| old != nwk) {
            s.network_address_changes += 1;
        }
        s.nwk = Some(nwk);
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
                    ieee.clone(),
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

/// `key: value kB` lines of `/proc/meminfo` / `/proc/self/status`, in kB.
fn kb_field(text: &str, key: &str) -> Option<f64> {
    text.lines()
        .find_map(|l| l.strip_prefix(key)?.strip_prefix(':'))
        .and_then(|v| v.split_whitespace().next()?.parse().ok())
}

/// `(total, available)` memory in kB.
fn system_memory_kb() -> Option<(f64, f64)> {
    let text = std::fs::read_to_string("/proc/meminfo").ok()?;
    Some((
        kb_field(&text, "MemTotal")?,
        kb_field(&text, "MemAvailable")?,
    ))
}

/// Total memory in MB (`bridge/info` `os.memory_mb`).
pub(super) fn total_memory_mb() -> u64 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "rounded MB"
    )]
    system_memory_kb().map_or(0, |(total, _)| (total / 1024.0).round() as u64)
}

/// CPU model and count like zigbee2mqtt's `bridge/info` `os.cpus` (`<model> (x<n>)`).
pub(super) fn cpus() -> String {
    let Ok(text) = std::fs::read_to_string("/proc/cpuinfo") else {
        return String::new();
    };
    let value = |key: &str| {
        text.lines().find_map(|l| {
            let (k, v) = l.split_once(':')?;
            (k.trim() == key).then(|| v.trim().to_string())
        })
    };
    let count = text.lines().filter(|l| l.starts_with("processor")).count();
    let model = value("model name")
        .or_else(|| value("Model"))
        .or_else(|| value("Hardware"))
        .unwrap_or_default();
    format!("{model} (x{count})")
}

fn load_average() -> Vec<f64> {
    std::fs::read_to_string("/proc/loadavg")
        .ok()
        .map(|t| {
            t.split_whitespace()
                .take(3)
                .filter_map(|v| v.parse().ok())
                .collect()
        })
        .unwrap_or_else(|| vec![0.0, 0.0, 0.0])
}

impl Bridge {
    /// The `bridge/health` payload.
    pub fn health_json(&self) -> Json {
        let uptime = self.started.elapsed().as_secs_f64();
        let rss_kb = std::fs::read_to_string("/proc/self/status")
            .ok()
            .and_then(|t| kb_field(&t, "VmRSS"))
            .unwrap_or_default();
        let (total_kb, available_kb) = system_memory_kb().unwrap_or_default();
        let percent = |kb: f64| {
            if total_kb > 0.0 {
                round2(kb / total_kb * 100.0)
            } else {
                0.0
            }
        };
        let (connected, published, received) = self.bus.mqtt_stats().snapshot();
        // network address changes are noticed here, from the database
        let addresses: Vec<(String, u16)> = self.controller.read(|v| {
            v.db.devices()
                .iter()
                .filter(|d| !d.is_coordinator())
                .map(|d| (d.ieee_addr.clone(), d.nwk_addr))
                .collect()
        });
        let devices = {
            let mut stats = self.health.lock().expect("poisoned");
            for (ieee, nwk) in &addresses {
                stats.network_address(ieee, *nwk);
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
                "load_average": load_average(),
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

    /// Publishes `bridge/health` now and then every `health.interval` minutes.
    pub(super) fn spawn_health(self: &Arc<Self>) {
        let minutes = self
            .controller
            .read(|v| v.config.settings.health.interval)
            .max(1.0);
        let this = self.clone();
        tokio::spawn(async move {
            let mut tick = tokio::time::interval(Duration::from_secs_f64(minutes * 60.0));
            loop {
                tick.tick().await;
                this.bus
                    .publish("bridge/health", this.health_json().to_string(), true);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_counters() {
        let mut s = HealthStats::default();
        s.message("0x1");
        s.message("0x1");
        s.left("0x1");
        s.network_address("0x1", 0x1234);
        s.network_address("0x1", 0x1234);
        s.network_address("0x1", 0x4321);
        s.network_address("0x2", 0x0001);
        let d = s.devices_json(4.0);
        assert_eq!(
            d["0x1"],
            json!({"messages": 2, "messages_per_sec": 0.5, "leave_count": 1, "network_address_changes": 1})
        );
        assert!(
            !d.contains_key("0x2"),
            "devices without activity are left out"
        );
    }

    #[test]
    fn proc_fields() {
        let text = "MemTotal:        8000000 kB\nMemAvailable:    2000000 kB\n";
        assert_eq!(kb_field(text, "MemTotal"), Some(8_000_000.0));
        assert_eq!(kb_field(text, "MemAvailable"), Some(2_000_000.0));
        assert_eq!(kb_field(text, "Missing"), None);
    }
}
