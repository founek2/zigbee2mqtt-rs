//! Control flow of actions: branches, loops over endpoints, timers, `try` / fallbacks.

use std::sync::Arc;
use std::time::Duration;

use anyhow::{Result, anyhow, bail};
use serde_json::Value as Json;

use super::Target;
use crate::devices::{Action, Definition, EndpointSelector};
use crate::herdsman::Controller;
use crate::types::Ieee;

impl Controller {
    /// Executes `actions` in order, stopping at the first failure.
    pub(super) async fn execute_all(
        self: &Arc<Self>,
        target: &Target,
        actions: &[Action],
    ) -> Result<()> {
        for a in actions {
            self.execute_boxed(target, a).await?;
        }
        Ok(())
    }

    /// [`Action::ForEachEndpoint`]
    pub(super) async fn for_each_endpoint(
        self: &Arc<Self>,
        ieee: Ieee,
        endpoints: &EndpointSelector,
        actions: &[Action],
    ) -> Result<()> {
        let target = Target::Device(ieee);
        for ep in self.select_endpoints(ieee, endpoints)? {
            for a in actions {
                self.execute_boxed(&target, &a.clone().with_default_endpoint(ep))
                    .await?;
            }
        }
        Ok(())
    }

    /// [`Action::Try`]: when an action fails, the fallback runs instead of the rest.
    pub(super) async fn execute_try(
        self: &Arc<Self>,
        target: &Target,
        actions: &[Action],
        fallback: &[Action],
    ) {
        for a in actions {
            let Err(e) = self.execute_boxed(target, a).await else {
                continue;
            };
            let error = format!("{e:#}");
            for f in fallback {
                let f = match f {
                    Action::PublishState(p) => Action::PublishState(substitute_error(p, &error)),
                    other => other.clone(),
                };
                if let Err(e) = self.execute_boxed(target, &f).await {
                    tracing::warn!("{target}: fallback failed: {e:#}");
                }
            }
            return;
        }
    }

    /// [`Action::Retry`]: `actions` again after a pause when one fails; the last error is
    /// returned.
    pub(super) async fn execute_retry(
        self: &Arc<Self>,
        target: &Target,
        attempts: u32,
        pause_ms: u64,
        actions: &[Action],
    ) -> Result<()> {
        let mut result = Ok(());
        for attempt in 0..attempts.max(1) {
            if attempt > 0 {
                tokio::time::sleep(Duration::from_millis(pause_ms)).await;
            }
            result = self.execute_all(target, actions).await;
            if result.is_ok() {
                break;
            }
        }
        result
    }

    /// [`Action::OnStatus`]: a failure with a listed ZCL status runs its actions instead.
    pub(super) async fn execute_on_status(
        self: &Arc<Self>,
        target: &Target,
        actions: &[Action],
        on_status: &[(u8, Vec<Action>)],
    ) -> Result<()> {
        let Err(e) = self.execute_all(target, actions).await else {
            return Ok(());
        };
        match status_handler(&e, on_status) {
            Some(handler) => self.execute_all(target, handler).await,
            None => Err(e),
        }
    }

    /// [`Action::Timer`]: runs `action` after `ms`, cancellable by key.
    pub(super) fn start_timer(
        self: &Arc<Self>,
        target: &Target,
        key: &str,
        ms: u64,
        action: &Action,
    ) {
        let (this, t, action) = (self.clone(), target.clone(), action.clone());
        let handle = tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(ms)).await;
            if let Err(e) = this.execute_boxed(&t, &action).await {
                tracing::warn!("{t}: timer failed: {e:#}");
            }
        });
        self.timers
            .add(target.timer_owner(), key, handle.abort_handle());
    }

    /// [`Action::Delayed`]: runs `action` after `ms` without waiting for it.
    pub(super) fn delayed(self: &Arc<Self>, target: &Target, ms: u64, action: &Action) {
        let (this, t, action) = (self.clone(), target.clone(), action.clone());
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(ms)).await;
            if let Err(e) = this.execute_boxed(&t, &action).await {
                tracing::warn!("{t}: delayed step failed: {e:#}");
            }
        });
    }

    /// The endpoints of the device an [`Action::ForEachEndpoint`] runs on, in endpoint order.
    fn select_endpoints(&self, ieee: Ieee, selector: &EndpointSelector) -> Result<Vec<u8>> {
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
            EndpointSelector::FirstInputCluster(c) => with_cluster(c, true)
                .map_or_else(|_| vec![], |eps| eps.into_iter().take(1).collect()),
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

/// The actions of [`Action::OnStatus`] for `e`: the handler of its ZCL status, if listed.
fn status_handler<'a>(
    e: &anyhow::Error,
    on_status: &'a [(u8, Vec<Action>)],
) -> Option<&'a [Action]> {
    let status = e
        .downcast_ref::<crate::protocol::zcl::ZclStatusError>()?
        .status;
    on_status
        .iter()
        .find(|(code, _)| *code == status)
        .map(|(_, a)| a.as_slice())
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
    fn on_status_handlers_match_the_zcl_status_only() {
        use crate::protocol::zcl::ZclStatusError;
        let on_status = vec![(0x87, vec![Action::Fail("retry".into())]), (0x86, vec![])];
        let status = |s: u8| {
            anyhow::Error::new(ZclStatusError {
                request: "write customSonoffSnzb02dr2".into(),
                status: s,
            })
        };
        assert_eq!(
            status_handler(&status(0x87), &on_status),
            Some(&[Action::Fail("retry".into())][..])
        );
        assert_eq!(
            status_handler(&status(0x86).context("set"), &on_status),
            Some(&[][..]),
            "through added context"
        );
        assert_eq!(status_handler(&status(0x88), &on_status), None);
        assert_eq!(
            status_handler(&anyhow::anyhow!("timeout INVALID_VALUE"), &on_status),
            None
        );
    }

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
        use crate::types::Ieee;

        pub(super) const IEEE: Ieee = Ieee(0x0015_8d00_0123_4567);

        pub(super) fn controller() -> Arc<Controller> {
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
                ieee: Ieee(0x0012_4b00_1122_3344),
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

    mod retry {
        //! [`Action::Retry`]: all attempts with their pauses, the last error is the result.

        use std::sync::Arc;
        use std::sync::atomic::{AtomicU32, Ordering};

        use super::brightness_move::{IEEE, controller};
        use crate::devices::{Action, DeviceActions, ZclAction};

        /// Counts its runs, then fails (a request without an adapter) unless `ok`.
        fn counted(runs: &Arc<AtomicU32>, ok: bool) -> Action {
            let runs = runs.clone();
            Action::ForDevice(DeviceActions(Arc::new(move |_, _, _| {
                runs.fetch_add(1, Ordering::SeqCst);
                if ok {
                    vec![]
                } else {
                    vec![Action::Zcl(ZclAction::read("genBasic", ["modelId"]))]
                }
            })))
        }

        #[tokio::test(start_paused = true)]
        async fn retries_with_pauses_and_returns_the_last_error() {
            let c = controller();
            let runs = Arc::new(AtomicU32::new(0));
            let retry = |ok| Action::Retry {
                attempts: 3,
                pause_ms: 1500,
                actions: vec![counted(&runs, ok)],
            };
            let start = tokio::time::Instant::now();
            assert!(c.execute(IEEE, &retry(false)).await.is_err());
            assert_eq!(runs.load(Ordering::SeqCst), 3);
            assert_eq!(start.elapsed().as_millis(), 3000, "two pauses");

            runs.store(0, Ordering::SeqCst);
            c.execute(IEEE, &retry(true)).await.unwrap();
            assert_eq!(runs.load(Ordering::SeqCst), 1, "no retry after a success");
        }
    }

    mod group {
        //! Actions executed for a group: the same control flow as for a device.

        use std::sync::Arc;
        use std::time::Duration;

        use serde_json::json;

        use super::brightness_move::{IEEE, controller};
        use crate::devices::{Action, DeviceCondition, Payload};
        use crate::herdsman::execute::{GroupMember, Target};

        fn publish(key: &str, value: serde_json::Value) -> Action {
            Action::PublishState(Payload::from_iter([(key.to_string(), value)]))
        }

        async fn tick(ms: u64) {
            tokio::time::sleep(Duration::from_millis(ms)).await;
            for _ in 0..10 {
                tokio::task::yield_now().await;
            }
        }

        #[tokio::test(start_paused = true)]
        async fn timers_delays_and_conditions_work_device_steps_are_skipped() {
            let c = controller();
            let device = c.device(IEEE).unwrap();
            let definition = c.definition_for(&device).unwrap();
            let target = Target::Group {
                id: 5,
                member: Arc::new(GroupMember { device, definition }),
            };
            let run = |a: Action| {
                let (c, t) = (c.clone(), target.clone());
                async move { c.execute_on(&t, &a).await }
            };
            // a timer and a delayed step publish the group state later
            run(Action::Timer {
                key: "t".into(),
                ms: 100,
                action: Box::new(publish("state", json!("ON"))),
            })
            .await
            .unwrap();
            run(Action::Delayed {
                ms: 100,
                action: Box::new(publish("brightness", json!(10))),
            })
            .await
            .unwrap();
            assert!(c.group_state(5).is_empty());
            tick(100).await;
            assert_eq!(c.group_state(5)["state"], json!("ON"));
            assert_eq!(c.group_state(5)["brightness"], json!(10));
            // a cancelled group timer doesn't fire
            run(Action::Timer {
                key: "t".into(),
                ms: 100,
                action: Box::new(publish("state", json!("OFF"))),
            })
            .await
            .unwrap();
            run(Action::CancelTimers { key: "t".into() }).await.unwrap();
            tick(200).await;
            assert_eq!(c.group_state(5)["state"], json!("ON"));
            // conditions are answered by the member
            run(Action::IfDevice {
                condition: DeviceCondition {
                    manufacturer_names: vec!["Shelly".into()],
                    ..Default::default()
                },
                actions: vec![publish("color_mode", json!("xy"))],
                otherwise: vec![],
            })
            .await
            .unwrap();
            assert_eq!(c.group_state(5)["color_mode"], json!("xy"));
            // device specific steps are skipped without touching the member
            run(Action::AttachCluster {
                side: crate::devices::ClusterSide::Output,
                endpoint: 1,
                cluster: "genOnOff".into(),
            })
            .await
            .unwrap();
            assert!(c.device(IEEE).unwrap().endpoint(1).is_none());
            assert!(c.state(IEEE).is_empty(), "the member's state is untouched");
        }
    }
}
