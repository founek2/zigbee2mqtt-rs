//! Control flow of actions: branches, loops over endpoints, timers, `try` / fallbacks.

use std::sync::Arc;
use std::time::Duration;

use anyhow::{Result, anyhow, bail};
use serde_json::Value as Json;

use crate::devices::{Action, Definition, EndpointSelector};
use crate::herdsman::Controller;

impl Controller {
    /// Executes `actions` in order, stopping at the first failure.
    pub(super) async fn execute_all(
        self: &Arc<Self>,
        ieee: &str,
        actions: &[Action],
    ) -> Result<()> {
        for a in actions {
            self.execute_boxed(ieee, a).await?;
        }
        Ok(())
    }

    /// [`Action::ForEachEndpoint`]
    pub(super) async fn for_each_endpoint(
        self: &Arc<Self>,
        ieee: &str,
        endpoints: &EndpointSelector,
        actions: &[Action],
    ) -> Result<()> {
        for ep in self.select_endpoints(ieee, endpoints)? {
            for a in actions {
                self.execute_boxed(ieee, &a.clone().with_default_endpoint(ep))
                    .await?;
            }
        }
        Ok(())
    }

    /// [`Action::Try`]: when an action fails, the fallback runs instead of the rest.
    pub(super) async fn execute_try(
        self: &Arc<Self>,
        ieee: &str,
        actions: &[Action],
        fallback: &[Action],
    ) {
        for a in actions {
            let Err(e) = self.execute_boxed(ieee, a).await else {
                continue;
            };
            let error = format!("{e:#}");
            for f in fallback {
                let f = match f {
                    Action::PublishState(p) => Action::PublishState(substitute_error(p, &error)),
                    other => other.clone(),
                };
                if let Err(e) = self.execute_boxed(ieee, &f).await {
                    tracing::warn!("{ieee}: fallback failed: {e:#}");
                }
            }
            return;
        }
    }

    /// [`Action::Timer`]: runs `action` after `ms`, cancellable by key.
    pub(super) fn start_timer(self: &Arc<Self>, ieee: &str, key: &str, ms: u64, action: &Action) {
        let (this, id, action) = (self.clone(), ieee.to_string(), action.clone());
        let handle = tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(ms)).await;
            if let Err(e) = this.execute_boxed(&id, &action).await {
                tracing::warn!("{id}: timer failed: {e:#}");
            }
        });
        self.timers.add(ieee, key, handle.abort_handle());
    }

    /// [`Action::Delayed`]: runs `action` after `ms` without waiting for it.
    pub(super) fn delayed(self: &Arc<Self>, ieee: &str, ms: u64, action: &Action) {
        let (this, ieee, action) = (self.clone(), ieee.to_string(), action.clone());
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(ms)).await;
            if let Err(e) = this.execute_boxed(&ieee, &action).await {
                tracing::warn!("{ieee}: delayed step failed: {e:#}");
            }
        });
    }

    /// The endpoints of the device an [`Action::ForEachEndpoint`] runs on, in endpoint order.
    fn select_endpoints(&self, ieee: &str, selector: &EndpointSelector) -> Result<Vec<u8>> {
        let dev = self.device_snapshot(ieee)?;
        let def = self.definition_for(&dev);
        let clusters = def.as_deref().map(Definition::clusters).unwrap_or_default();
        let with_cluster = |cluster: &str, input: bool| -> Result<Vec<u8>> {
            let id = clusters
                .resolve_cluster(cluster)
                .ok_or_else(|| anyhow!("unknown cluster '{cluster}'"))?;
            let eps: Vec<u8> = dev
                .ep_list
                .iter()
                .copied()
                .filter(|ep| {
                    dev.endpoint(*ep).is_some_and(|e| {
                        if input {
                            e.in_cluster_list.contains(&id)
                        } else {
                            e.out_cluster_list.contains(&id)
                        }
                    })
                })
                .collect();
            if eps.is_empty() {
                // herdsman `getEndpointsWithCluster`
                let kind = if input { "input" } else { "output" };
                bail!("Device {ieee} has no {kind} cluster {cluster}");
            }
            Ok(eps)
        };
        Ok(match selector {
            EndpointSelector::InputCluster(c) => with_cluster(c, true)?,
            EndpointSelector::OutputCluster(c) => with_cluster(c, false)?,
            EndpointSelector::Names(names) => {
                let ids: Vec<u8> = names
                    .iter()
                    .filter_map(|n| {
                        def.as_deref()
                            .and_then(|d| d.endpoints.id_of(Some(&dev), n))
                    })
                    .collect();
                dev.ep_list
                    .iter()
                    .copied()
                    .filter(|ep| ids.contains(ep))
                    .collect()
            }
            EndpointSelector::Ids(ids) => dev
                .ep_list
                .iter()
                .copied()
                .filter(|ep| ids.contains(ep))
                .collect(),
        })
    }
}

/// The `{error}` placeholders of a [`Action::Try`] fallback payload replaced by `error`.
fn substitute_error(payload: &crate::devices::Payload, error: &str) -> crate::devices::Payload {
    let quoted = serde_json::to_string(error).unwrap_or_default();
    // without the surrounding quotes (only those: the error may end in an escaped quote)
    let escaped = quoted
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .unwrap_or_default();
    payload
        .iter()
        .map(|(k, v)| {
            let v = match v {
                Json::String(s) => Json::String(s.replace("{error}", escaped)),
                other => other.clone(),
            };
            (k.clone(), v)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn try_fallback_gets_the_error_json_escaped() {
        let p = crate::devices::Payload::from_iter([(
            "electricity_records".to_string(),
            json!(r#"{"type":"hour","status":"failed","error":"{error}"}"#),
        )]);
        let out = substitute_error(&p, r#"no "route""#);
        let v: Json = serde_json::from_str(out["electricity_records"].as_str().unwrap()).unwrap();
        assert_eq!(v["error"], json!(r#"no "route""#));
    }

    mod brightness_move {
        //! [`crate::devices::BrightnessMove`] steps driven by [`Action::Timer`] / [`Action::ForDevice`].

        use std::sync::Arc;
        use std::time::Duration;

        use crate::adapter::NetworkInfo;
        use crate::config::Config;
        use crate::database::Database;
        use crate::devices::{Action, BrightnessMove, Registry};
        use crate::herdsman::{Controller, ControllerEvent};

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
            let registry = Registry::bundled_for_tests();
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
                        action: Box::new(step.step()),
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
}
