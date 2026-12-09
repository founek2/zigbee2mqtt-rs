//! Device management requested through the bridge API: remove, rename, options.

use anyhow::Context;
use serde_json::{Map, Value as Json};

use super::App;
use crate::core::{ControllerEvent, CoreResult};
use crate::types::Ieee;

/// How [`App::remove_device`] removes a device.
#[derive(Debug, Clone, Copy, Default)]
pub struct RemoveDevice {
    /// Forget it without asking it to leave.
    pub force: bool,
    /// Add it to `blocklist`.
    pub block: bool,
    /// Keep its settings in `configuration.yaml`.
    pub keep_config: bool,
}

impl App {
    /// zigbee2mqtt `device/remove`: blocks the device (`block`), asks it to leave (unless
    /// `force`), then forgets it, and its settings unless `keep_config`.
    pub async fn remove_device(&self, ieee: Ieee, how: RemoveDevice) -> CoreResult<()> {
        let dev = self.zigbee.device_snapshot(ieee)?;
        if how.block {
            self.lock().config.block_device(ieee)?;
        }
        if !how.force {
            self.zigbee
                .request_leave(dev.nwk_addr, ieee)
                .await
                .context(
                    "device did not confirm leaving the network (use force to remove anyway)",
                )?;
        }
        let friendly_name = self.friendly_name(ieee);
        self.forget(ieee);
        if !how.keep_config {
            self.lock().config.remove_device(ieee)?;
        }
        self.emit(ControllerEvent::DeviceRemoved {
            ieee,
            friendly_name,
        });
        self.emit(ControllerEvent::DevicesChanged);
        // the settings in `bridge/info` (`devices`, `blocklist`) changed
        self.emit(ControllerEvent::InfoChanged);
        Ok(())
    }

    /// Changes the friendly name, returns the old one.
    pub fn rename_device(
        &self,
        ieee: Ieee,
        to: &str,
        homeassistant_rename: bool,
    ) -> CoreResult<String> {
        let from = {
            let mut inner = self.lock();
            let from = inner.config.friendly_name(ieee);
            inner.config.rename_device(ieee, to)?;
            from
        };
        self.emit(ControllerEvent::DeviceRenamed {
            ieee,
            from: from.clone(),
            homeassistant_rename,
        });
        self.emit(ControllerEvent::DevicesChanged);
        // republish the state under the new name
        self.publish_state(ieee, Map::new());
        Ok(from)
    }

    /// `bridge/request/options`: changes the settings in configuration.yaml. Returns whether a
    /// changed setting takes effect only after a restart (zigbee2mqtt's `requiresRestart`, for
    /// changed values only); [`Config::restart_required`] stays set until the restart.
    pub async fn apply_options(&self, options: &Map<String, Json>) -> CoreResult<bool> {
        // referenced files (`'!secret mqtt_password'`) are read before locking
        let unread = self.read(|v| v.config.unread_refs(options));
        let files = crate::config::read_ref_files(unread).await?;
        let changed = {
            let mut inner = self.lock();
            inner.config.add_ref_files(files);
            inner.config.apply_options(options)?
        };
        self.emit(ControllerEvent::InfoChanged);
        if changed.paths.iter().any(|c| c.starts_with("devices")) {
            self.emit(ControllerEvent::DevicesChanged);
        }
        Ok(changed.restart)
    }

    /// Changes device options in configuration.yaml (zigbee2mqtt `device/options`) and restarts
    /// the device's polls with them (herdsman-converters' `deviceOptionsChanged`).
    pub fn set_device_options(
        &self,
        ieee: Ieee,
        options: &Map<String, Json>,
    ) -> CoreResult<EntityOptions> {
        let change = {
            let mut inner = self.lock();
            let from = Json::Object(inner.config.device(ieee).options.clone());
            let restart = inner.config.set_device_options(ieee, options)?.restart;
            let to = Json::Object(inner.config.device(ieee).options.clone());
            EntityOptions { from, to, restart }
        };
        self.emit(ControllerEvent::InfoChanged);
        self.emit(ControllerEvent::DevicesChanged);
        let z = &self.zigbee;
        if let Some(def) = z.device(ieee).and_then(|d| z.definition_for(&d)) {
            z.start_polls(ieee, &def);
        }
        Ok(change)
    }
}

/// Options of a device or group before and after `device/options` / `group/options`.
pub struct EntityOptions {
    pub from: Json,
    pub to: Json,
    /// a changed option takes effect only after a restart
    pub restart: bool,
}
