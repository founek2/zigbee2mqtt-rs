//! Actions computed per device: [`DeviceActions`] and simulated brightness moves.

use std::sync::Arc;

use super::Action;
use crate::database::DeviceRecord;

/// A simulated brightness move: every `interval_ms` the stored brightness of `endpoint` changes
/// by `delta` in the stored direction (up / down, changed by later move commands) and is
/// published, until the move is stopped (herdsman's `setInterval` in `fz.command_move`).
#[derive(Debug, Clone, PartialEq)]
pub struct BrightnessMove {
    pub endpoint: u8,
    pub delta: f64,
    pub interval_ms: u64,
    /// State keys, with the endpoint postfix when the definition has one.
    pub brightness_key: String,
    pub delta_key: String,
    /// The [`Action::Timer`] key that schedules the next step.
    pub timer_key: String,
}

/// The function of an [`Action::ForDevice`]. Equal only to itself.
#[derive(Clone)]
pub struct DeviceActions(pub DeviceActionsFn);

/// `|device| actions`
pub type DeviceActionsFn = Arc<dyn Fn(&DeviceRecord) -> Vec<Action> + Send + Sync>;

impl std::fmt::Debug for DeviceActions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("DeviceActions(..)")
    }
}

impl PartialEq for DeviceActions {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
