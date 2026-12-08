//! zigbee-herdsman `Controller.backup` / `coordinatorCheck`.

use std::collections::HashSet;
use std::path::PathBuf;

use anyhow::Result;

use super::Controller;
use crate::types::{DeviceType, Ieee};

impl Controller {
    /// `coordinator_backup.json` in the data directory.
    pub fn backup_file(&self) -> PathBuf {
        crate::adapter::backup_path(&self.data_dir)
    }

    pub fn data_dir(&self) -> &std::path::Path {
        &self.data_dir
    }

    /// Writes the coordinator backup (when a coordinator is connected); errors are logged.
    pub async fn write_coordinator_backup(&self) {
        let Some(adapter) = self.adapter() else {
            return;
        };
        let path = self.backup_file();
        let written = match adapter.backup().await.and_then(|b| b.file(&path)) {
            Ok(file) => file.write_async().await.map_err(anyhow::Error::from),
            Err(e) => Err(e),
        };
        match written {
            Ok(()) => tracing::info!("Coordinator backup written to {}", path.display()),
            Err(e) => tracing::error!("Failed to write coordinator backup: {e:#}"),
        }
    }

    /// herdsman `backup()`: the database saved, then the coordinator backup.
    pub async fn backup(&self) {
        self.persist().await;
        self.write_coordinator_backup().await;
    }

    /// herdsman `coordinatorCheck()`: the routers of the database the coordinator doesn't know
    /// (missing from its backup), as `(IEEE address, friendly name)`.
    pub async fn coordinator_check(&self) -> Result<Vec<(Ieee, String)>> {
        let backup = self.require_adapter()?.backup().await?;
        let known: HashSet<Ieee> = backup
            .devices
            .iter()
            .map(crate::adapter::backup::BackupDevice::ieee_addr)
            .collect();
        Ok(self
            .devices()
            .into_iter()
            .filter(|d| d.device_type == DeviceType::Router && !known.contains(&d.ieee_addr))
            .map(|d| {
                let name = self.read(|v| v.config.friendly_name(d.ieee_addr));
                (d.ieee_addr, name)
            })
            .collect())
    }
}
