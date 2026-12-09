//! A device's availability settings and zigbee2mqtt's checks of a device.

use serde_json::Value as Json;

use crate::app::ExtensionCx;
use crate::database::DeviceRecord;
use crate::devices::{Action, Fields, ZclAction};
use crate::util::now_ms;
use protocol::types::DeviceType;

pub(super) const MINUTE_MS: f64 = 60_000.0;

/// Per device settings: `devices.<ieee>.availability` (false / true / object) over
/// `availability`.
pub(super) struct DeviceAvailability {
    pub(super) enabled: bool,
    pub(super) active: bool,
    pub(super) timeout_ms: f64,
    pub(super) max_jitter_ms: f64,
    pub(super) backoff: bool,
    pub(super) pause_on_backoff_gt: f64,
}

impl DeviceAvailability {
    /// Read on every use, like zigbee2mqtt's `settings.get()`: a change applies to the next
    /// check.
    pub(super) fn of(cx: &ExtensionCx, dev: &DeviceRecord) -> Self {
        let settings = cx.settings();
        let global = &settings.availability;
        let device = cx.device_settings(dev.ieee_addr);
        let opt = device.options.defined("availability");
        // isAvailabilityEnabledForEntity
        let enabled = if device.disabled == Some(true) {
            false
        } else {
            match opt {
                Some(Json::Bool(b)) => *b,
                Some(Json::Object(_)) => true,
                Some(other) => {
                    other.as_f64().is_some_and(|v| v != 0.0)
                        || other.as_str().is_some_and(|s| !s.is_empty())
                }
                None => global.enabled,
            }
        };
        let get = |k: &str| opt.and_then(|o| o.get(k)).filter(|v| !v.is_null());
        let active = is_active(dev);
        let default_timeout = if active {
            global.active.timeout
        } else {
            global.passive.timeout
        };
        Self {
            enabled,
            active,
            timeout_ms: get("timeout")
                .and_then(Json::as_f64)
                .unwrap_or(default_timeout)
                * MINUTE_MS,
            max_jitter_ms: get("max_jitter")
                .and_then(Json::as_f64)
                .unwrap_or(global.active.max_jitter),
            backoff: get("backoff")
                .and_then(Json::as_bool)
                .unwrap_or(global.active.backoff),
            pause_on_backoff_gt: get("pause_on_backoff_gt")
                .and_then(Json::as_f64)
                .unwrap_or(global.active.pause_on_backoff_gt),
        }
    }
}

/// `isActiveDevice`
pub(super) fn is_active(dev: &DeviceRecord) -> bool {
    let ps = dev.power_source.as_deref();
    (dev.device_type == DeviceType::Router && ps != Some("Battery"))
        || ps.is_some_and(|p| p != "Unknown" && p != "Battery")
}

/// `isAvailable`: a message within the timeout.
pub(super) fn is_available(dev: &DeviceRecord, s: &DeviceAvailability) -> bool {
    ((now_ms() - dev.last_seen.unwrap_or(0)) as f64) < s.timeout_ms
}

/// `zh.Device.ping()`: read genBasic `zclVersion` from the endpoint with genBasic.
pub(super) fn ping_action(dev: &DeviceRecord) -> Action {
    let endpoint = dev
        .endpoint_with_input_cluster(0x0000)
        .or_else(|| dev.first_endpoint());
    Action::Zcl(ZclAction::read("genBasic", ["zclVersion"]).endpoint(endpoint))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dev(device_type: DeviceType, power_source: Option<&str>) -> DeviceRecord {
        DeviceRecord {
            device_type,
            power_source: power_source.map(String::from),
            ..Default::default()
        }
    }

    #[test]
    fn active_devices_like_zigbee2mqtt() {
        assert!(is_active(&dev(DeviceType::Router, None)));
        assert!(is_active(&dev(
            DeviceType::Router,
            Some("Mains (single phase)")
        )));
        assert!(!is_active(&dev(DeviceType::Router, Some("Battery"))));
        assert!(is_active(&dev(
            DeviceType::EndDevice,
            Some("Mains (single phase)")
        )));
        assert!(!is_active(&dev(DeviceType::EndDevice, Some("Battery"))));
        assert!(!is_active(&dev(DeviceType::EndDevice, Some("Unknown"))));
        assert!(!is_active(&dev(DeviceType::EndDevice, None)));
    }
}
