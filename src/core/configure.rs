//! zigbee2mqtt's `configure` extension: runs a definition's configure steps once per device,
//! retrying on the device's next messages when they fail.

use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use serde_json::json;

use super::{ControllerEvent, CoreResult, Zigbee};
use crate::database::Change;
use crate::devices::Definition;
use crate::types::{DeviceType, Ieee};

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

impl Zigbee {
    /// Runs the definition's configure steps if `trigger` calls for it, stopping at the first
    /// failure. `configured` is recorded only when every step succeeded; a failure counts as
    /// an attempt and the configure runs again on the device's next message.
    pub async fn configure(
        self: &Arc<Self>,
        ieee: Ieee,
        trigger: ConfigureTrigger,
    ) -> CoreResult<()> {
        let Some((def, name)) = self.start_configure(ieee, trigger) else {
            return Ok(());
        };
        tracing::info!("Configuring '{name}'");
        let result = self.run_configure(ieee, &def).await;
        let mut inner = self.lock();
        let attempts = inner.session.end_configure(ieee, result.is_ok());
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
                tracing::error!("Failed to configure '{name}', attempt {attempts} ({e:#})");
            }
        }
        Ok(result?)
    }

    /// [`Zigbee::configure`] in the background, when the device is heard from. Most
    /// messages come from configured devices, so this checks before spawning.
    pub(super) fn configure_when_seen(self: &Arc<Self>, ieee: Ieee) {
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
    pub fn reconfigure(self: &Arc<Self>, ieee: Ieee) {
        self.update_device(ieee, Change::Structural, |d| d.meta.remove("configured"));
        self.spawn_configure(ieee, ConfigureTrigger::Reconfigure);
    }

    /// Startup: configures the routers that are not configured yet, one every 10 seconds so
    /// the coordinator is not flooded.
    pub(super) fn configure_on_start(self: &Arc<Self>) {
        if self.adapter.is_none() {
            return;
        }
        let pending: Vec<Ieee> = self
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
        self.tasks.spawn(async move {
            for ieee in pending {
                tokio::time::sleep(Duration::from_secs(10)).await;
                // failures are logged and counted as attempts
                let _ = this.configure(ieee, ConfigureTrigger::Started).await;
            }
        });
    }

    pub(super) fn spawn_configure(self: &Arc<Self>, ieee: Ieee, trigger: ConfigureTrigger) {
        let this = self.clone();
        self.tasks.spawn(async move {
            // failures are logged and counted as attempts
            let _ = this.configure(ieee, trigger).await;
        });
    }

    /// The checks of zigbee2mqtt's `configure`; marks the device as being configured.
    fn start_configure(
        &self,
        ieee: Ieee,
        trigger: ConfigureTrigger,
    ) -> Option<(Arc<Definition>, String)> {
        let force = trigger == ConfigureTrigger::Request;
        // the host isn't asked under the lock
        let host = self.host();
        let (disabled, name) = (
            host.device_options(ieee).disabled(),
            host.friendly_name(ieee),
        );
        let mut inner = self.lock();
        let dev = inner.db.by_ieee(ieee)?;
        let def = self
            .definition_for(dev)
            .filter(|d| !d.configure.is_empty())?;
        if !force {
            let asleep = dev.device_type == DeviceType::EndDevice
                && trigger != ConfigureTrigger::ZigbeeEvent;
            if disabled || !dev.is_interviewed() || dev.meta.contains_key("configured") || asleep {
                return None;
            }
        }
        if !inner.session.start_configure(ieee, MAX_ATTEMPTS, force) {
            return None;
        }
        Some((def, name))
    }

    /// herdsman-converters `configure()` throws at the first failing step.
    async fn run_configure(self: &Arc<Self>, ieee: Ieee, def: &Definition) -> Result<()> {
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
    use crate::app::{App, test_support};
    use crate::core::Zigbee;
    use crate::types::Ieee;

    /// A SONOFF SNZB-02DR2: its configure binds and sets up reporting.
    const IEEE: Ieee = Ieee(0xa4c1_380f_2d12_ffff);

    /// Without an adapter every configure step fails, like a sleeping device that does not
    /// answer.
    fn controller(name: &str, device_type: &str, meta: &str, disabled: bool) -> Arc<App> {
        let yaml = format!(
            "homeassistant: false\ndevices:\n  '{IEEE}':\n    friendly_name: sensor\n    disabled: {disabled}\n"
        );
        let record: serde_json::Value = serde_json::from_str(&format!(
            r#"{{"id":2,"type":"{device_type}","ieeeAddr":"{IEEE}","nwkAddr":27563,"manufName":"SONOFF","modelId":"SNZB-02DR2","epList":[1],"endpoints":{{}},"interviewCompleted":true,"interviewState":"SUCCESSFUL","meta":{meta}}}"#
        ))
        .unwrap();
        test_support::controller_with(&format!("configure-{name}"), &yaml, &[record])
    }

    fn attempts(c: &App) -> u8 {
        c.zigbee().lock().session.configure_attempts(IEEE)
    }

    fn configured(c: &App) -> bool {
        c.zigbee()
            .device(IEEE)
            .is_some_and(|d| d.meta.contains_key("configured"))
    }

    /// Whether the configure ran (and so failed, without an adapter).
    async fn ran(c: &Arc<App>, trigger: ConfigureTrigger) -> bool {
        Zigbee::configure(c.zigbee(), IEEE, trigger).await.is_err()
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

        c.forget(IEEE);
        assert!(!c.zigbee().lock().session.knows(IEEE));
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
        c.zigbee().reconfigure(IEEE);
        assert!(!configured(&c));

        let c = controller("disabled", "EndDevice", "{}", true);
        assert!(!ran(&c, ZigbeeEvent).await);
        assert_eq!(attempts(&c), 0);
        assert!(ran(&c, Request).await);
        assert!(!configured(&c));
    }
}
