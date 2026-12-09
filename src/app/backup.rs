//! zigbee-herdsman `Controller.backup`.

use super::App;

impl App {
    /// herdsman `backup()`: the database saved, then the coordinator backup.
    pub async fn backup(&self) {
        self.persist().await;
        self.zigbee.write_coordinator_backup().await;
    }
}
