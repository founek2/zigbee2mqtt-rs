//! Device management requested through the bridge API: remove, rename, options.

use anyhow::Context;
use serde_json::{Map, Value as Json};

use super::App;
use crate::AppEvent;
use protocol::types::Ieee;
use zigbee::{Changed, CoreError, CoreResult};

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
            self.zigbee.leave_network(&dev).await.context(
                "device did not confirm leaving the network (use force to remove anyway)",
            )?;
        }
        let friendly_name = self.friendly_name(ieee);
        self.forget(ieee);
        if !how.keep_config {
            self.lock().config.remove_device(ieee)?;
        }
        self.emit(AppEvent::DeviceRemoved {
            ieee,
            friendly_name,
        });
        self.emit(Changed::Devices);
        // the settings in `bridge/info` (`devices`, `blocklist`) changed
        self.emit(Changed::Info);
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
        self.emit(AppEvent::DeviceRenamed {
            ieee,
            from: from.clone(),
            homeassistant_rename,
        });
        self.emit(Changed::Devices);
        // republish the state under the new name
        self.publish_state(ieee, Map::new());
        Ok(from)
    }

    /// `bridge/request/options`: changes the settings in configuration.yaml. Returns whether a
    /// changed setting takes effect only after a restart (zigbee2mqtt's `requiresRestart`, for
    /// changed values only); [`crate::config::Config::restart_required`] stays set until the restart.
    pub async fn apply_options(&self, options: &Map<String, Json>) -> CoreResult<bool> {
        // referenced files (`'!secret mqtt_password'`) are read before locking
        let unread = self.read(|v| v.config.unread_refs(options));
        let files = crate::config::read_ref_files(unread).await?;
        let changed = {
            let mut inner = self.lock();
            inner.config.add_ref_files(files);
            inner.config.apply_options(options)?
        };
        self.emit(Changed::Info);
        if changed.paths.iter().any(|c| c.starts_with("devices")) {
            self.emit(Changed::Devices);
        }
        Ok(changed.restart)
    }

    /// Changes device options in configuration.yaml (zigbee2mqtt `device/options`) and tells the
    /// device's definition (herdsman-converters' `deviceOptionsChanged`). An `icon`
    /// given as a base64 image is saved in `device_icons/` and the option is its path.
    pub async fn set_device_options(
        &self,
        ieee: Ieee,
        options: &Map<String, Json>,
    ) -> CoreResult<EntityOptions> {
        let icon = options.get("icon").and_then(Json::as_str);
        let saved = match icon.and_then(crate::device_icon::match_base64) {
            Some(icon) => {
                let data_dir = self.zigbee.data_dir();
                let setting = crate::device_icon::save(data_dir, &icon)
                    .await
                    .map_err(|e| CoreError::Other(e.into()))?;
                tracing::debug!("Saved base64 image as file to '{setting}'");
                Some(setting)
            }
            None => None,
        };
        let options = &match saved {
            Some(setting) => {
                let mut options = options.clone();
                options.insert("icon".into(), Json::String(setting));
                std::borrow::Cow::Owned(options)
            }
            None => std::borrow::Cow::Borrowed(options),
        };
        let change = {
            let mut inner = self.lock();
            let from = Json::Object(inner.config.device(ieee).options.clone());
            let restart = inner.config.set_device_options(ieee, options)?.restart;
            let to = Json::Object(inner.config.device(ieee).options.clone());
            EntityOptions { from, to, restart }
        };
        self.emit(Changed::Info);
        self.emit(Changed::Devices);
        let options = |o: &Json| o.as_object().cloned().unwrap_or_default();
        let options_change = devices::OptionsChange {
            from: options(&change.from),
            to: options(&change.to),
        };
        self.zigbee.device_options_changed(ieee, &options_change);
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
