//! zigbee2mqtt's `configure` extension: runs a definition's configure steps once per device,
//! retrying on the device's next messages when they fail.

use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use serde_json::json;

use super::{Controller, ControllerEvent};
use crate::database::Change;
use crate::devices::Definition;
use crate::types::DeviceType;

/// zigbee2mqtt gives up after this many failed configures of a device (until a restart).
const MAX_ATTEMPTS: u8 = 3;

/// Why a configure runs: zigbee2mqtt `configure(device, event, force)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfigureTrigger {
    /// Startup: end devices are likely sleeping and wait for their next message.
    Started,
    /// The device was heard from or interviewed, so it is awake.
    ZigbeeEvent,
    /// Its firmware or bindings changed (`eventBus.emitReconfigure`): `configured` is forgotten,
    /// end devices are configured on their next message.
    Reconfigure,
    /// `bridge/request/device/configure`: runs regardless of `configured`, attempts and type.
    Request,
}

/// Book-keeping of the configure extension (`configuring`, `attempts`).
#[derive(Default)]
pub(super) struct Configuring {
    running: std::collections::HashSet<String>,
    attempts: std::collections::HashMap<String, u8>,
}

impl Configuring {
    pub(super) fn forget(&mut self, ieee: &str) {
        self.running.remove(ieee);
        self.attempts.remove(ieee);
    }
}

impl Controller {
    /// Runs the definition's configure steps if `trigger` calls for it, stopping at the first
    /// failure. `configured` is recorded only when every step succeeded; a failure counts as
    /// an attempt and the configure runs again on the device's next message.
    pub async fn configure(self: &Arc<Self>, ieee: &str, trigger: ConfigureTrigger) -> Result<()> {
        let Some((def, name)) = self.start_configure(ieee, trigger) else {
            return Ok(());
        };
        tracing::info!("Configuring '{name}'");
        let result = self.run_configure(ieee, &def).await;
        let mut inner = self.lock();
        inner.configuring.running.remove(ieee);
        match &result {
            Ok(()) => {
                inner.db.update(ieee, Change::Structural, |d| {
                    d.meta.insert("configured".into(), json!(1))
                });
                drop(inner);
                tracing::info!("Successfully configured '{name}'");
                self.emit(ControllerEvent::DevicesChanged);
            }
            Err(e) => {
                let attempt = inner
                    .configuring
                    .attempts
                    .entry(ieee.to_string())
                    .or_default();
                *attempt = attempt.saturating_add(1);
                tracing::error!("Failed to configure '{name}', attempt {attempt} ({e:#})");
            }
        }
        result
    }

    /// [`Controller::configure`] in the background, when the device is heard from. Most
    /// messages come from configured devices, so this checks before spawning.
    pub(super) fn configure_when_seen(self: &Arc<Self>, ieee: &str) {
        let pending = self.read(|v| {
            v.db.by_ieee(ieee)
                .is_some_and(|d| d.is_interviewed() && !d.meta.contains_key("configured"))
        });
        if pending {
            self.spawn_configure(ieee, ConfigureTrigger::ZigbeeEvent);
        }
    }

    /// zigbee2mqtt `eventBus.emitReconfigure`: forgets `configured` and configures again (end
    /// devices on their next message).
    pub fn reconfigure(self: &Arc<Self>, ieee: &str) {
        self.update_device(ieee, Change::Structural, |d| d.meta.remove("configured"));
        self.spawn_configure(ieee, ConfigureTrigger::Reconfigure);
    }

    /// Startup: configures the routers that are not configured yet, one every 10 seconds so
    /// the coordinator is not flooded.
    pub(super) fn configure_on_start(self: &Arc<Self>) {
        if self.adapter.is_none() {
            return;
        }
        let pending: Vec<String> = self
            .devices()
            .into_iter()
            .filter(|d| {
                d.device_type != DeviceType::EndDevice && !d.meta.contains_key("configured")
            })
            .map(|d| d.ieee_addr)
            .collect();
        if pending.is_empty() {
            return;
        }
        let this = self.clone();
        tokio::spawn(async move {
            for ieee in pending {
                tokio::time::sleep(Duration::from_secs(10)).await;
                // failures are logged and counted as attempts
                let _ = this.configure(&ieee, ConfigureTrigger::Started).await;
            }
        });
    }

    pub(super) fn spawn_configure(self: &Arc<Self>, ieee: &str, trigger: ConfigureTrigger) {
        let (this, ieee) = (self.clone(), ieee.to_string());
        tokio::spawn(async move {
            // failures are logged and counted as attempts
            let _ = this.configure(&ieee, trigger).await;
        });
    }

    /// The checks of zigbee2mqtt's `configure`; marks the device as being configured.
    fn start_configure(
        &self,
        ieee: &str,
        trigger: ConfigureTrigger,
    ) -> Option<(Arc<Definition>, String)> {
        let force = trigger == ConfigureTrigger::Request;
        let mut inner = self.lock();
        let dev = inner.db.by_ieee(ieee)?;
        let def = self
            .definition_for(dev)
            .filter(|d| !d.configure.is_empty())?;
        if !force {
            let disabled = inner.config.device(ieee).disabled == Some(true);
            let asleep = dev.device_type == DeviceType::EndDevice
                && trigger != ConfigureTrigger::ZigbeeEvent;
            if disabled || !dev.is_interviewed() || dev.meta.contains_key("configured") || asleep {
                return None;
            }
        }
        let attempts = inner.configuring.attempts.get(ieee).copied().unwrap_or(0);
        if inner.configuring.running.contains(ieee) || (attempts >= MAX_ATTEMPTS && !force) {
            return None;
        }
        inner.configuring.running.insert(ieee.to_string());
        Some((def, inner.config.friendly_name(ieee)))
    }

    /// herdsman-converters `configure()` throws at the first failing step.
    async fn run_configure(self: &Arc<Self>, ieee: &str, def: &Definition) -> Result<()> {
        for action in &def.configure {
            self.execute(ieee, action).await?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::ConfigureTrigger::{self, Reconfigure, Request, Started, ZigbeeEvent};
    use crate::adapter::NetworkInfo;
    use crate::config::Config;
    use crate::database::Database;
    use crate::devices::Registry;
    use crate::herdsman::Controller;

    /// A SONOFF SNZB-02DR2: its configure binds and sets up reporting.
    const IEEE: &str = "0xa4c1380f2d12ffff";

    /// Without an adapter every configure step fails, like a sleeping device that does not
    /// answer.
    fn controller(name: &str, device_type: &str, meta: &str, disabled: bool) -> Arc<Controller> {
        let dir =
            std::env::temp_dir().join(format!("z2m-rs-configure-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let yaml = format!(
            "homeassistant: false\ndevices:\n  '{IEEE}':\n    friendly_name: sensor\n    disabled: {disabled}\n"
        );
        std::fs::write(dir.join("configuration.yaml"), yaml).unwrap();
        let record = format!(
            r#"{{"id":2,"type":"{device_type}","ieeeAddr":"{IEEE}","nwkAddr":27563,"manufName":"SONOFF","modelId":"SNZB-02DR2","epList":[1],"endpoints":{{}},"interviewCompleted":true,"interviewState":"SUCCESSFUL","meta":{meta}}}"#
        );
        std::fs::write(dir.join("database.db"), record).unwrap();
        let network = NetworkInfo {
            pan_id: 0x1a62,
            extended_pan_id: "0xdddddddddddddddd".into(),
            channel: 11,
            ieee: "0x00124b0011223344".into(),
            firmware: "test".into(),
            coordinator_type: "zStack3x0",
        };
        let config = Config::load(&dir.join("configuration.yaml")).unwrap();
        let db = Database::load(&dir.join("database.db")).unwrap();
        let registry = Registry::bundled_for_tests();
        Arc::new(Controller::new(None, network, registry, config, db, &dir))
    }

    fn attempts(c: &Controller) -> u8 {
        c.lock()
            .configuring
            .attempts
            .get(IEEE)
            .copied()
            .unwrap_or(0)
    }

    fn configured(c: &Controller) -> bool {
        c.device(IEEE)
            .is_some_and(|d| d.meta.contains_key("configured"))
    }

    /// Whether the configure ran (and so failed, without an adapter).
    async fn ran(c: &Arc<Controller>, trigger: ConfigureTrigger) -> bool {
        c.configure(IEEE, trigger).await.is_err()
    }

    /// zigbee2mqtt: a failed configure is not recorded as `configured` and counts as an
    /// attempt; after 3 attempts only a forced (request) configure runs.
    #[tokio::test]
    async fn failures_count_attempts_up_to_three() {
        let c = controller("attempts", "EndDevice", "{}", false);
        for n in 1..=3 {
            assert!(ran(&c, ZigbeeEvent).await, "attempt {n} runs");
            assert_eq!(attempts(&c), n);
        }
        assert!(!ran(&c, ZigbeeEvent).await, "gave up after 3 attempts");
        assert_eq!(attempts(&c), 3);
        assert!(ran(&c, Request).await, "a request is forced");
        assert_eq!(attempts(&c), 4);
        assert!(!configured(&c));

        let mut inner = c.lock();
        c.forget_device(&mut inner, IEEE);
        assert!(inner.configuring.attempts.is_empty());
    }

    /// zigbee2mqtt: end devices are configured only on a Zigbee event (they are awake), not
    /// on startup or a reconfigure.
    #[tokio::test]
    async fn end_devices_wait_for_a_zigbee_event() {
        let c = controller("end-device", "EndDevice", "{}", false);
        assert!(!ran(&c, Started).await);
        assert!(!ran(&c, Reconfigure).await);
        assert_eq!(attempts(&c), 0);
        assert!(ran(&c, ZigbeeEvent).await);

        let c = controller("router", "Router", "{}", false);
        assert!(ran(&c, Started).await);
        assert!(ran(&c, Reconfigure).await);
        assert_eq!(attempts(&c), 2);
    }

    /// A configured or disabled device is configured again only by a request; a reconfigure
    /// forgets `configured`.
    #[tokio::test]
    async fn configured_and_disabled_devices_are_skipped() {
        let c = controller("configured", "EndDevice", r#"{"configured":1}"#, false);
        assert!(!ran(&c, ZigbeeEvent).await);
        assert_eq!(attempts(&c), 0);
        assert!(ran(&c, Request).await);
        assert!(
            configured(&c),
            "a failed request keeps the old `configured`"
        );
        c.reconfigure(IEEE);
        assert!(!configured(&c));

        let c = controller("disabled", "EndDevice", "{}", true);
        assert!(!ran(&c, ZigbeeEvent).await);
        assert_eq!(attempts(&c), 0);
        assert!(ran(&c, Request).await);
        assert!(!configured(&c));
    }
}
