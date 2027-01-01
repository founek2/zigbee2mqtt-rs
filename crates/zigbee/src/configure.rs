//! zigbee2mqtt's `configure` extension: runs a definition's configure steps once per device,
//! retrying on the device's next messages when they fail.

use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use serde_json::json;

use super::{Changed, CoreResult, Zigbee};
use devices::Definition;
use model::database::{Change, DeviceRecord};
use protocol::types::{DeviceType, Ieee};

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
                let version = def.version();
                inner.db.update(ieee, Change::Structural, |d| {
                    d.meta.insert("configured".into(), json!(version))
                });
                drop(inner);
                tracing::info!("Successfully configured '{name}' (definition v{version})");
                self.changed(Changed::Devices);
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
        let Some(dev) = self.device(ieee) else { return };
        let pending = dev.interview_ended()
            && self
                .definition_for(&dev)
                .is_some_and(|def| needs_configure(&dev, &def));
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
        if !self.has_adapter() {
            return;
        }
        let pending: Vec<Ieee> = self
            .devices()
            .into_iter()
            .filter(|d| {
                d.device_type != DeviceType::EndDevice
                    && self
                        .definition_for(d)
                        .is_some_and(|def| needs_configure(d, &def))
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
            if disabled || !dev.interview_ended() || !needs_configure(dev, &def) || asleep {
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

/// zigbee2mqtt's `shouldReconfigure`: never configured, or configured with another version of a
/// definition whose version isn't the default `0.0.0` (older zigbee2mqtt stored a hash of the
/// configure function, ours stored `1`: those aren't configured again for `0.0.0`).
fn needs_configure(dev: &DeviceRecord, def: &Definition) -> bool {
    match dev.meta.get("configured") {
        None => true,
        Some(configured) => {
            let version = def.version();
            version != "0.0.0" && configured.as_str() != Some(version)
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::ConfigureTrigger::{self, Reconfigure, Request, Started, ZigbeeEvent};
    use crate::Zigbee;
    use crate::test_support::{TestHost, test_core};
    use devices::Payload;
    use protocol::types::Ieee;

    /// A SONOFF SNZB-02DR2: its configure binds and sets up reporting.
    const IEEE: Ieee = Ieee(0xa4c1_380f_2d12_ffff);

    /// Without an adapter every configure step fails, like a sleeping device that does not
    /// answer.
    fn core(
        name: &str,
        device_type: &str,
        meta: &str,
        disabled: bool,
    ) -> (Arc<Zigbee>, Arc<TestHost>) {
        core_of(
            name,
            ("SNZB-02DR2", "SUCCESSFUL"),
            device_type,
            meta,
            disabled,
        )
    }

    /// [`core`] with the device's modelID and interview state.
    fn core_of(
        name: &str,
        (model_id, interview): (&str, &str),
        device_type: &str,
        meta: &str,
        disabled: bool,
    ) -> (Arc<Zigbee>, Arc<TestHost>) {
        let record: serde_json::Value = serde_json::from_str(&format!(
            r#"{{"id":2,"type":"{device_type}","ieeeAddr":"{IEEE}","nwkAddr":27563,"manufName":"SONOFF","modelId":"{model_id}","epList":[1],"endpoints":{{}},"interviewCompleted":true,"interviewState":"{interview}","meta":{meta}}}"#
        ))
        .unwrap();
        let (z, host) = test_core(&format!("configure-{name}"), &[record]);
        host.set_options(IEEE, Payload::new(), disabled);
        (z, host)
    }

    fn attempts(z: &Zigbee) -> u8 {
        z.lock().session.configure_attempts(IEEE)
    }

    fn configured(z: &Zigbee) -> bool {
        z.device(IEEE)
            .is_some_and(|d| d.meta.contains_key("configured"))
    }

    /// Whether the configure ran (and so failed, without an adapter).
    async fn ran(z: &Arc<Zigbee>, trigger: ConfigureTrigger) -> bool {
        Zigbee::configure(z, IEEE, trigger).await.is_err()
    }

    /// zigbee2mqtt: a failed configure is not recorded as `configured` and counts as an
    /// attempt; after 3 attempts only a forced (request) configure runs.
    #[tokio::test]
    async fn failures_count_attempts_up_to_three() {
        let (c, _host) = core("attempts", "EndDevice", "{}", false);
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
        assert!(!c.lock().session.knows(IEEE));
    }

    /// zigbee2mqtt: end devices are configured only on a Zigbee event (they are awake), not
    /// on startup or a reconfigure.
    #[tokio::test]
    async fn end_devices_wait_for_a_zigbee_event() {
        let (c, _host) = core("end-device", "EndDevice", "{}", false);
        assert!(!ran(&c, Started).await);
        assert!(!ran(&c, Reconfigure).await);
        assert_eq!(attempts(&c), 0);
        assert!(ran(&c, ZigbeeEvent).await);

        let (c, _host) = core("router", "Router", "{}", false);
        assert!(ran(&c, Started).await);
        assert!(ran(&c, Reconfigure).await);
        assert_eq!(attempts(&c), 2);
    }

    /// A configured or disabled device is configured again only by a request; a reconfigure
    /// forgets `configured`.
    #[tokio::test]
    async fn configured_and_disabled_devices_are_skipped() {
        let (c, _host) = core("configured", "EndDevice", r#"{"configured":1}"#, false);
        assert!(!ran(&c, ZigbeeEvent).await);
        assert_eq!(attempts(&c), 0);
        assert!(ran(&c, Request).await);
        assert!(
            configured(&c),
            "a failed request keeps the old `configured`"
        );
        c.reconfigure(IEEE);
        assert!(!configured(&c));

        let (c, _host) = core("disabled", "EndDevice", "{}", true);
        assert!(!ran(&c, ZigbeeEvent).await);
        assert_eq!(attempts(&c), 0);
        assert!(ran(&c, Request).await);
        assert!(!configured(&c));
    }

    /// zigbee2mqtt `shouldReconfigure`: a definition with a version of its own (SNZB-05P:
    /// 0.0.1) is configured again when the stored `configured` differs, including the `1` older
    /// zigbee2mqtt-rs stored; a `0.0.0` definition (SNZB-02DR2) is not.
    #[tokio::test]
    async fn a_new_definition_version_configures_again() {
        let versioned = ("SNZB-05P", "SUCCESSFUL");
        for (meta, runs) in [
            (r#"{"configured":1}"#, true),
            (r#"{"configured":"0.0.0"}"#, true),
            (r#"{"configured":"0.0.1"}"#, false),
        ] {
            let (c, _host) = core_of("version", versioned, "Router", meta, false);
            assert_eq!(ran(&c, ZigbeeEvent).await, runs, "{meta}");
        }
        let (c, _host) = core("unversioned", "Router", r#"{"configured":1}"#, false);
        assert!(!ran(&c, ZigbeeEvent).await);
    }

    /// zigbee2mqtt `Device.interviewed`: a device whose interview failed is configured too.
    #[tokio::test]
    async fn a_failed_interview_is_configured() {
        let failed = ("SNZB-02DR2", "FAILED");
        let (c, _host) = core_of("failed-interview", failed, "Router", "{}", false);
        assert!(ran(&c, ZigbeeEvent).await);
        let pending = ("SNZB-02DR2", "PENDING");
        let (c, _host) = core_of("pending-interview", pending, "Router", "{}", false);
        assert!(!ran(&c, ZigbeeEvent).await);
    }
}
