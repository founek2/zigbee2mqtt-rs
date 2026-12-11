//! Converter state kept between messages, per device (herdsman-converters `globalStore`).
//!
//! The registry owns one [`DeviceStore`]; converters reach it through [`super::Meta::store`],
//! and the application clears a device's entry when the device leaves or is removed.

use parking_lot::Mutex;
use std::any::Any;
use std::collections::HashMap;
use std::time::{Duration, Instant};

use protocol::types::Ieee;

type Values = HashMap<&'static str, Box<dyn Any + Send>>;

/// Typed values per device (IEEE address) and key.
#[derive(Default)]
pub struct DeviceStore {
    devices: Mutex<HashMap<Ieee, Values>>,
}

impl std::fmt::Debug for DeviceStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let devices = self.devices.lock();
        f.debug_struct("DeviceStore")
            .field("devices", &devices.len())
            .finish()
    }
}

/// What `tz.arm_mode` last set on a keypad's endpoint (herdsman `globalStore` `panelStatus`,
/// `delayUntil`, `audibleNotif`), the answer to its `getPanelStatus`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PanelStatus {
    pub status: u8,
    /// The end of an exit / entry delay (`None`: no delay)
    pub delay_until: Option<Instant>,
    pub audible_notif: u8,
}

impl PanelStatus {
    /// The seconds left of the delay at `now`: rounded, at most 255 (`iasMaxSecondsRemain`).
    #[expect(
        clippy::cast_possible_truncation,
        reason = "clamped to 0..=255 before the cast"
    )]
    pub fn seconds_remain(&self, now: Instant) -> u8 {
        let left = self.delay_until.map_or(0.0, |until| {
            until.saturating_duration_since(now).as_secs_f64()
        });
        protocol::js::math_round(left).clamp(0.0, 255.0) as u8
    }
}

/// What herdsman-converters' `hasAlreadyProcessedMessage` keeps transaction ids under, per
/// device: the message's endpoint (its default `${ieee}-${endpoint}`) or a converter's own key.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum TransactionKey {
    Endpoint(i64),
    /// The `key` argument (`${ieee}_${commandID}` of `genericGreenPower`)
    Named(String),
}

/// Transaction ids per key with their expiry, see [`DeviceStore::already_processed`].
type Processed = HashMap<TransactionKey, Vec<(i64, Instant)>>;

impl DeviceStore {
    /// Runs `f` on the value of `key` for `ieee` (created with `T::default()`). The store is
    /// locked while `f` runs: `f` must not use the store itself.
    pub fn with<T: Default + Send + 'static, R>(
        &self,
        ieee: Ieee,
        key: &'static str,
        f: impl FnOnce(&mut T) -> R,
    ) -> R {
        let mut devices = self.devices.lock();
        let value = devices
            .entry(ieee)
            .or_default()
            .entry(key)
            .or_insert_with(|| Box::new(T::default()));
        if !value.is::<T>() {
            // a key is always used with one type; start over rather than panic
            *value = Box::new(T::default());
        }
        f(value.downcast_mut().expect("type checked above"))
    }

    /// Forgets everything about a device.
    pub fn clear(&self, ieee: Ieee) {
        self.devices.lock().remove(&ieee);
    }

    /// zigbee-herdsman-converters `hasAlreadyProcessedMessage(msg, model, id, key)`: never for
    /// a definition with `meta.publishDuplicateTransaction`, else [`Self::seen_transaction`].
    pub fn already_processed(
        &self,
        publish_duplicate_transaction: bool,
        ieee: Ieee,
        key: TransactionKey,
        id: i64,
    ) -> bool {
        !publish_duplicate_transaction && self.seen_transaction(ieee, key, id)
    }

    /// A transaction id seen in the last 10 s under the same key is a duplicate; the last 5 ids
    /// are kept per key.
    fn seen_transaction(&self, ieee: Ieee, key: TransactionKey, id: i64) -> bool {
        let now = Instant::now();
        self.with(ieee, "processed", |processed: &mut Processed| {
            let entries = processed.entry(key).or_default();
            if entries.iter().any(|(i, expiry)| *i == id && *expiry > now) {
                return true;
            }
            entries.retain(|(i, expiry)| *expiry > now && *i != id);
            if entries.len() > 4
                && let Some(pos) = entries
                    .iter()
                    .enumerate()
                    .min_by_key(|(_, (_, e))| *e)
                    .map(|(p, _)| p)
            {
                entries.remove(pos);
            }
            entries.push((id, now + Duration::from_secs(10)));
            false
        })
    }

    /// Stores the panel status of a keypad endpoint, see [`PanelStatus`].
    pub fn set_panel_status(&self, ieee: Ieee, endpoint: u8, status: PanelStatus) {
        self.with(ieee, "panel_status", |m: &mut HashMap<u8, PanelStatus>| {
            m.insert(endpoint, status);
        });
    }

    /// The panel status `tz.arm_mode` stored for the endpoint, if any.
    pub fn panel_status(&self, ieee: Ieee, endpoint: u8) -> Option<PanelStatus> {
        self.with(ieee, "panel_status", |m: &mut HashMap<u8, PanelStatus>| {
            m.get(&endpoint).copied()
        })
    }

    /// Simulated brightness of a device endpoint (`globalStore` `simulated_brightness_brightness`,
    /// 255 at first): applies `update`, returns `(before, after)`.
    pub fn simulated_brightness(
        &self,
        ieee: Ieee,
        endpoint: u8,
        update: impl FnOnce(f64) -> f64,
    ) -> (f64, f64) {
        self.with(ieee, "simulated_brightness", |m: &mut HashMap<u8, f64>| {
            let current = *m.get(&endpoint).unwrap_or(&255.0);
            let next = update(current);
            m.insert(endpoint, next);
            (current, next)
        })
    }

    /// A brightness move command (`simulated_brightness_direction`): stores the direction and
    /// returns whether the move has to be started (no move of the endpoint is running).
    pub fn start_brightness_move(&self, ieee: Ieee, endpoint: u8, up: bool) -> bool {
        self.with(
            ieee,
            "simulated_brightness_move",
            |m: &mut HashMap<u8, bool>| m.insert(endpoint, up).is_none(),
        )
    }

    /// The direction of the running brightness move of the endpoint (`true` up).
    pub fn brightness_move(&self, ieee: Ieee, endpoint: u8) -> Option<bool> {
        self.with(
            ieee,
            "simulated_brightness_move",
            |m: &mut HashMap<u8, bool>| m.get(&endpoint).copied(),
        )
    }

    /// A stop command ends the brightness move of the endpoint.
    pub fn stop_brightness_move(&self, ieee: Ieee, endpoint: u8) {
        self.with(
            ieee,
            "simulated_brightness_move",
            |m: &mut HashMap<u8, bool>| {
                m.remove(&endpoint);
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ep(endpoint: i64) -> TransactionKey {
        TransactionKey::Endpoint(endpoint)
    }

    #[test]
    fn duplicates_are_detected_per_device_endpoint() {
        let store = DeviceStore::default();
        assert!(!store.seen_transaction(Ieee(1), ep(1), 7));
        assert!(store.seen_transaction(Ieee(1), ep(1), 7));
        assert!(!store.seen_transaction(Ieee(1), ep(2), 7), "other endpoint");
        assert!(!store.seen_transaction(Ieee(2), ep(1), 7), "other device");
        let named = || TransactionKey::Named("0x0000000000000001_34".into());
        assert!(
            !store.seen_transaction(Ieee(1), named(), 7),
            "a key of its own"
        );
        assert!(store.seen_transaction(Ieee(1), named(), 7));
        store.clear(Ieee(1));
        assert!(
            !store.seen_transaction(Ieee(1), ep(1), 7),
            "forgotten after clear"
        );
    }

    #[test]
    fn only_the_last_five_ids_are_kept() {
        let store = DeviceStore::default();
        for id in 0..6 {
            assert!(!store.seen_transaction(Ieee(1), ep(1), id));
        }
        assert!(
            !store.seen_transaction(Ieee(1), ep(1), 0),
            "the oldest id was dropped"
        );
        assert!(store.seen_transaction(Ieee(1), ep(1), 5));
    }

    #[test]
    fn simulated_brightness_starts_at_255_per_endpoint() {
        let store = DeviceStore::default();
        assert_eq!(
            store.simulated_brightness(Ieee(1), 1, |b| b - 55.0),
            (255.0, 200.0)
        );
        assert_eq!(
            store.simulated_brightness(Ieee(1), 1, |b| b + 5.0),
            (200.0, 205.0)
        );
        assert_eq!(
            store.simulated_brightness(Ieee(1), 2, |b| b),
            (255.0, 255.0)
        );
    }
}
