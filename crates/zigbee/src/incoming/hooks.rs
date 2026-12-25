//! The definitions' `onEvent` handlers.

use std::sync::Arc;

use super::Zigbee;
use devices::{Action, Definition, DeviceEvent, Meta, OptionsChange};
use protocol::types::{EntityId, Ieee};

impl Zigbee {
    /// The definition's `onEvent` actions for `event` (e.g. a Tuya `dataQuery` on
    /// `deviceAnnounce`), like zigbee2mqtt's onEvent extension: nothing for a disabled device;
    /// failures are logged like herdsman's `.catch`.
    pub(crate) fn run_on_event(self: &Arc<Self>, ieee: Ieee, event: DeviceEvent) {
        self.run_hooks(ieee, event, |def, meta| {
            self.registry().event_actions(def, event, meta)
        });
    }

    /// `deviceOptionsChanged`: the device's polls start again with its options now, and the
    /// definition's handlers of the options that changed run.
    pub fn device_options_changed(self: &Arc<Self>, ieee: Ieee, change: &OptionsChange) {
        if let Some(def) = self.device(ieee).and_then(|d| self.definition_for(&d)) {
            self.start_polls(ieee, &def);
        }
        self.run_hooks(ieee, DeviceEvent::OptionsChanged, |def, meta| {
            let registry = self.registry();
            registry.options_changed_actions(def, change, meta)
        });
    }

    /// Runs the actions `of` gives for the device's definition, if that has hooks on `event`.
    fn run_hooks(
        self: &Arc<Self>,
        ieee: Ieee,
        event: DeviceEvent,
        of: impl FnOnce(&Definition, &Meta) -> Vec<Action>,
    ) {
        if self.host().device_options(ieee).disabled() {
            return;
        }
        let Some(dev) = self.device_snapshot(ieee).ok() else {
            return;
        };
        let Some(def) = self.definition_for(&dev) else {
            return;
        };
        if def.event_hooks(event).next().is_none() {
            return;
        }
        let cx = self.host().converter_context(EntityId::Device(ieee));
        let actions = of(&def, &cx.meta(&def, &dev));
        if actions.is_empty() {
            return;
        }
        let (this, ieee) = (self.clone(), ieee);
        self.tasks.spawn(async move {
            for a in &actions {
                if let Err(e) = this.execute(ieee, a).await {
                    tracing::error!("Failed to run {event:?} step of '{ieee}': {e:#}");
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::test_support::{Sleepy, test_core_on};
    use devices::OptionsChange;
    use protocol::types::Ieee;

    /// herdsman's `deviceOptionsChanged` gets the options before and after the change: the
    /// ORVIBO T40W4Z sends only the switch actions that changed (`orviboSwitchRewiring`, its
    /// commands to endpoint 7 recorded from herdsman in `d5_steps.json`).
    #[tokio::test(start_paused = true)]
    async fn options_changed_hooks_get_the_previous_options() {
        let ieee = Ieee(0x54ef_4410_0065_4321);
        let endpoint =
            |id: u8| json!({"epId": id, "inClusterList": [0, 3, 5, 6], "outClusterList": []});
        let record = json!({
            "id": 2, "type": "Router", "ieeeAddr": ieee, "nwkAddr": 0x4321,
            "modelId": "20513b10079f4cc68cffb8b0dc6d3277", "epList": [1, 7],
            "interviewCompleted": true, "meta": {},
            "endpoints": {"1": endpoint(1), "7": endpoint(7)}
        });
        let sleepy = Sleepy::default();
        sleepy.wake(true);
        let (c, _host) = test_core_on("options-from", &[record], Some(sleepy.link()));
        let options = |v: serde_json::Value| v.as_object().cloned().unwrap_or_default();
        let left_up = json!({"sceneid": 3, "relaynumber": 2, "relayaction": 2});
        let change = OptionsChange {
            from: options(json!({"switch_actions": {"left_up": left_up}})),
            to: options(
                json!({"switch_actions": {"left_up": left_up, "left_down": {"sceneid": 3}}}),
            ),
        };
        c.device_options_changed(ieee, &change);
        tokio::time::sleep(std::time::Duration::from_secs(60)).await;
        // cluster specific: clearSwitchAction (2) of the second switch only, the first did not
        // change. No default response comes, and like herdsman's awaited command the failure
        // skips the rest (setSwitchScene).
        let sent: Vec<(u8, u8, Vec<u8>)> = (sleepy.take_delivered_to().into_iter())
            .map(|(to, f)| (to, f[2], f[3..].to_vec()))
            .collect();
        assert_eq!(sent, [(7, 2, vec![2, 0, 0])]);
    }
}
