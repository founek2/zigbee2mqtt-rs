//! zigbee-herdsman `Controller.backup` (the coordinator backup) / `coordinatorCheck`.

use std::collections::HashSet;
use std::path::PathBuf;

use super::{CoreResult, Zigbee};
use protocol::types::{DeviceType, Ieee};

impl Zigbee {
    /// `coordinator_backup.json` in the data directory.
    pub fn backup_file(&self) -> PathBuf {
        adapter::backup_path(&self.data_dir)
    }

    pub fn data_dir(&self) -> &std::path::Path {
        &self.data_dir
    }

    /// Writes the coordinator backup (when a coordinator is connected); errors are logged.
    pub async fn write_coordinator_backup(&self) {
        let Ok(link) = self.link() else {
            return;
        };
        let path = self.backup_file();
        let backup = link.backup(self.ieees_in_database()).await;
        let written = match backup.and_then(|b| b.file(&path)) {
            Ok(file) => file.write_async().await.map_err(anyhow::Error::from),
            Err(e) => Err(e),
        };
        match written {
            Ok(()) => tracing::info!("Coordinator backup written to {}", path.display()),
            Err(e) => tracing::error!("Failed to write coordinator backup: {e:#}"),
        }
    }

    /// herdsman `getDeviceIeeeAddresses`: every device of the database.
    fn ieees_in_database(&self) -> Vec<Ieee> {
        self.devices().iter().map(|d| d.ieee_addr).collect()
    }

    /// herdsman `coordinatorCheck()`: the routers of the database the coordinator doesn't know
    /// (missing from its backup), as `(IEEE address, friendly name)`.
    pub async fn coordinator_check(&self) -> CoreResult<Vec<(Ieee, String)>> {
        let backup = self.link()?.backup(self.ieees_in_database()).await?;
        let known: HashSet<Ieee> = backup
            .devices
            .iter()
            .map(adapter::backup::BackupDevice::ieee_addr)
            .collect();
        let host = self.host();
        Ok(self
            .devices()
            .into_iter()
            .filter(|d| d.device_type == DeviceType::Router && !known.contains(&d.ieee_addr))
            .map(|d| (d.ieee_addr, host.friendly_name(d.ieee_addr)))
            .collect())
    }
}
