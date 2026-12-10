//! Simulated brightness moves.

use super::Action;
use crate::{Payload, number_json};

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

impl BrightnessMove {
    /// The next step, an [`Action::for_device`]: the stored brightness changes by `delta` in the
    /// stored direction and is published, and the step after it is scheduled. A stopped move
    /// does nothing.
    pub fn step(&self) -> Action {
        let step = self.clone();
        Action::for_device(move |dev, store, _| {
            let ieee = dev.ieee_addr;
            let Some(up) = store.brightness_move(ieee, step.endpoint) else {
                return vec![];
            };
            let delta = if up { step.delta } else { -step.delta };
            let (_, brightness) =
                store.simulated_brightness(ieee, step.endpoint, |b| (b + delta).clamp(0.0, 255.0));
            vec![
                Action::PublishState(Payload::from_iter([
                    (step.brightness_key.clone(), number_json(brightness)),
                    (step.delta_key.clone(), number_json(delta)),
                ])),
                Action::Timer {
                    key: step.timer_key.clone(),
                    ms: step.interval_ms,
                    action: Box::new(step.step()),
                },
            ]
        })
    }
}
