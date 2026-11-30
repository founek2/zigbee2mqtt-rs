//! [`Action::BrightnessMoveStep`]: herdsman's `setInterval` of `fz.command_move` with the
//! `simulated_brightness` option.

use std::sync::Arc;

use super::Controller;
use crate::devices::{Action, BrightnessMove, Payload, number_json};

impl Controller {
    /// One step: the stored brightness changes by the move's delta in the stored direction, is
    /// published; returns the timer of the next step. A stopped move does nothing.
    pub(super) fn brightness_move_step(
        self: &Arc<Self>,
        ieee: &str,
        step: &BrightnessMove,
    ) -> Option<Action> {
        let store = self.registry.store();
        let up = store.brightness_move(ieee, step.endpoint)?;
        let delta = if up { step.delta } else { -step.delta };
        let (_, brightness) =
            store.simulated_brightness(ieee, step.endpoint, |b| (b + delta).clamp(0.0, 255.0));
        self.publish_state(
            ieee,
            Payload::from_iter([
                (step.brightness_key.clone(), number_json(brightness)),
                (step.delta_key.clone(), number_json(delta)),
            ]),
        );
        Some(Action::Timer {
            key: step.timer_key.clone(),
            ms: step.interval_ms,
            action: Box::new(Action::BrightnessMoveStep(step.clone())),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::adapter::NetworkInfo;
    use crate::config::Config;
    use crate::database::Database;
    use crate::devices::{Location, Registry, Source};
    use crate::herdsman::ControllerEvent;

    const IEEE: &str = "0x00158d0001234567";

    fn controller() -> Arc<Controller> {
        let dir = std::env::temp_dir().join(format!("z2m-rs-move-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("configuration.yaml"), "homeassistant: false\n").unwrap();
        let record = serde_json::json!({
            "id": 2, "type": "EndDevice", "ieeeAddr": IEEE, "nwkAddr": 4660,
            "manufName": "Shelly", "modelId": "BLU Remote Control ZB", "epList": [1],
            "endpoints": {}, "interviewCompleted": true, "meta": {}
        });
        std::fs::write(dir.join("database.db"), record.to_string()).unwrap();
        let network = NetworkInfo {
            pan_id: 0x1a62,
            extended_pan_id: "0xdddddddddddddddd".into(),
            channel: 11,
            ieee: "0x00124b0011223344".into(),
            firmware: "test".into(),
            coordinator_type: "zStack3x0",
        };
        let registry = Registry::load_dirs(&[(Location::Bundled, Source::Native)], None).unwrap();
        let config = Config::load(&dir.join("configuration.yaml")).unwrap();
        let db = Database::load(&dir.join("database.db")).unwrap();
        Arc::new(Controller::new(None, network, registry, config, db, &dir))
    }

    #[tokio::test(start_paused = true)]
    async fn steps_until_stopped_and_follows_the_direction() {
        let c = controller();
        let mut events = c.subscribe();
        let mut last_delta = move || {
            let mut delta = None;
            while let Ok(e) = events.try_recv() {
                if let ControllerEvent::StateChanged { state, .. } = e {
                    delta = state.get("action_brightness_delta").cloned();
                }
            }
            delta
        };
        let store = c.registry.store();
        let step = BrightnessMove {
            endpoint: 1,
            delta: 100.0,
            interval_ms: 200,
            brightness_key: "brightness".into(),
            delta_key: "action_brightness_delta".into(),
            timer_key: "simulated_brightness_1".into(),
        };
        let start = |c: &Arc<Controller>| {
            let c = c.clone();
            let step = step.clone();
            async move {
                let timer = Action::Timer {
                    key: step.timer_key.clone(),
                    ms: 200,
                    action: Box::new(Action::BrightnessMoveStep(step)),
                };
                c.execute(IEEE, &timer).await.unwrap();
            }
        };
        let tick = || async {
            tokio::time::sleep(Duration::from_millis(200)).await;
            for _ in 0..10 {
                tokio::task::yield_now().await;
            }
        };
        // down from the initial 255
        assert!(store.start_brightness_move(IEEE, 1, false));
        start(&c).await;
        tick().await;
        assert_eq!(c.state(IEEE)["brightness"], 155);
        assert_eq!(last_delta(), Some(serde_json::json!(-100)));
        tick().await;
        assert_eq!(c.state(IEEE)["brightness"], 55);
        tick().await;
        assert_eq!(c.state(IEEE)["brightness"], 0, "clamped");
        // the direction changes while the timer runs
        assert!(!store.start_brightness_move(IEEE, 1, true));
        tick().await;
        assert_eq!(c.state(IEEE)["brightness"], 100);
        assert_eq!(last_delta(), Some(serde_json::json!(100)));
        // stopped: no further steps
        store.stop_brightness_move(IEEE, 1);
        c.execute(
            IEEE,
            &Action::CancelTimers {
                key: "simulated_brightness_1".into(),
            },
        )
        .await
        .unwrap();
        tick().await;
        tick().await;
        assert_eq!(c.state(IEEE)["brightness"], 100);
    }
}
