//! zigbee2mqtt's receive extension (`lib/extension/receive.ts`): the state converted from the
//! messages of a device is published right away, or held back by the device's `debounce`
//! ([`debounce`]) or `throttle` ([`throttle`]) option. Either way the cached state is updated
//! at once; only the [`crate::AppEvent::StateChanged`] events wait, so every subscriber (the
//! device topic, Home Assistant) sees the same states.

mod debounce;
#[cfg(test)]
mod tests;
mod throttle;

use std::time::Duration;

use serde_json::{Map, Value as Json};

use crate::App;
use devices::Payload;
use protocol::types::Ieee;

/// The updates the devices' `debounce` and `throttle` options hold back.
#[derive(Debug, Default)]
pub(crate) struct Held {
    debounces: debounce::Debounces,
    throttles: throttle::Throttles,
}

impl Held {
    /// Forgets a device that left or was removed, and what it held back.
    pub(crate) fn forget(&mut self, ieee: Ieee) {
        self.debounces.forget(ieee);
        self.throttles.forget(ieee);
    }

    /// Another publish of the device (not one of these options'): its keys are no longer
    /// pending in a debounce (zigbee2mqtt `onPublishEntityState`).
    pub(crate) fn published(&mut self, ieee: Ieee, update: &Payload) {
        self.debounces.published(ieee, update);
    }

    #[cfg(test)]
    pub(crate) fn holds(&self, ieee: Ieee) -> bool {
        self.debounces.contains(ieee) || self.throttles.contains(ieee)
    }
}

/// A device option in seconds (zigbee2mqtt takes a number), if set above 0; a timer's delay
/// (lodash's `debounce` / `throttle` wait with `setTimeout`).
fn seconds(options: &Map<String, Json>, key: &str) -> Option<Duration> {
    let secs = options.get(key)?.as_f64()?;
    (secs > 0.0).then(|| protocol::js::timer_delay(secs * 1000.0))
}

impl App {
    /// [`Self::publish_state`] of a message the device sent (zigbee2mqtt's receive extension),
    /// which its `debounce` or else its `throttle` option may hold back.
    pub fn publish_received(&self, ieee: Ieee, update: Payload) {
        let settings = self.device_settings(ieee);
        let options = &settings.options;
        if let Some(wait) = seconds(options, "debounce") {
            let ignore = debounce::ignored_keys(options);
            self.publish_debounced(ieee, update, wait, &ignore);
        } else if let Some(period) = seconds(options, "throttle") {
            self.publish_throttled(ieee, update, period);
        } else {
            self.publish_state(ieee, update);
        }
    }
}
