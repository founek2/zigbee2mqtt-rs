//! SONOFF devices.

mod power;
mod remote_source;
mod sensors;
mod switch;

use super::*;

/// A device with its own IEEE address (the duplicate-message store is per device endpoint).
fn sonoff_device(model_id: &str, ieee: &str) -> DeviceRecord {
    DeviceRecord {
        ieee_addr: ieee.into(),
        ..device(model_id)
    }
}
