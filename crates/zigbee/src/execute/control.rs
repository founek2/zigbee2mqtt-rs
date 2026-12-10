//! Control flow of actions: timers, `try` / fallbacks, retries.

use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use serde_json::Value as Json;

use super::Target;
use crate::Zigbee;
use devices::{Action, Payload};

impl Zigbee {
    /// Executes `actions` in order, stopping at the first failure; the state their
    /// continuations returned, later ones winning.
    pub(super) async fn execute_all(
        self: &Arc<Self>,
        target: &Target,
        actions: &[Action],
    ) -> Result<Payload> {
        let mut state = Payload::new();
        for a in actions {
            state.extend(self.execute_boxed(target, a).await?);
        }
        Ok(state)
    }

    /// [`Action::Try`]: when an action fails, the fallback runs instead of the rest. A
    /// fallback's [`Action::Fail`] ends it with that error (`{error}`: the one caught).
    pub(super) async fn execute_try(
        self: &Arc<Self>,
        target: &Target,
        actions: &[Action],
        fallback: &[Action],
    ) -> Result<Payload> {
        let mut state = Payload::new();
        for a in actions {
            let e = match self.execute_boxed(target, a).await {
                Ok(s) => {
                    state.extend(s);
                    continue;
                }
                Err(e) => e,
            };
            let error = format!("{e:#}");
            if fallback.is_empty() {
                // herdsman `try { .. } catch { }`
                tracing::debug!("{target}: optional step failed: {error}");
            }
            for f in fallback {
                let f = match f {
                    // herdsman `catch (error) { ..; throw error; }`
                    Action::Fail(m) if m == Action::CAUGHT_ERROR => return Err(e),
                    Action::Fail(m) => anyhow::bail!("{}", m.replace(Action::CAUGHT_ERROR, &error)),
                    Action::PublishState(p) => Action::PublishState(substitute_error(p, &error)),
                    other => other.clone(),
                };
                match self.execute_boxed(target, &f).await {
                    Ok(s) => state.extend(s),
                    Err(e) => tracing::warn!("{target}: fallback failed: {e:#}"),
                }
            }
            break;
        }
        Ok(state)
    }

    /// [`Action::Retry`]: `actions` again after a pause when one fails; the last error is
    /// returned.
    pub(super) async fn execute_retry(
        self: &Arc<Self>,
        target: &Target,
        attempts: u32,
        pause_ms: u64,
        actions: &[Action],
    ) -> Result<Payload> {
        let mut result = Ok(Payload::new());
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
    ) -> Result<Payload> {
        let e = match self.execute_all(target, actions).await {
            Ok(state) => return Ok(state),
            Err(e) => e,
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
        let handle = self.tasks.spawn(async move {
            tokio::time::sleep(Duration::from_millis(ms)).await;
            if let Err(e) = this.execute_boxed(&t, &action).await {
                tracing::warn!("{t}: timer failed: {e:#}");
            }
        });
        self.timers.add(target.entity(), key, handle.abort_handle());
    }

    /// [`Action::Delayed`]: runs `action` after `ms` without waiting for it.
    pub(super) fn delayed(self: &Arc<Self>, target: &Target, ms: u64, action: &Action) {
        let (this, t, action) = (self.clone(), target.clone(), action.clone());
        self.tasks.spawn(async move {
            tokio::time::sleep(Duration::from_millis(ms)).await;
            if let Err(e) = this.execute_boxed(&t, &action).await {
                tracing::warn!("{t}: delayed step failed: {e:#}");
            }
        });
    }
}

/// The actions of [`Action::OnStatus`] for `e`: the handler of its ZCL status, if listed.
fn status_handler<'a>(
    e: &anyhow::Error,
    on_status: &'a [(u8, Vec<Action>)],
) -> Option<&'a [Action]> {
    let status = e.downcast_ref::<protocol::zcl::ZclStatusError>()?.status;
    on_status
        .iter()
        .find(|(code, _)| *code == status)
        .map(|(_, a)| a.as_slice())
}

/// The `{error}` placeholders of a [`Action::Try`] fallback payload replaced by `error`.
fn substitute_error(payload: &Payload, error: &str) -> Payload {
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
                Json::String(s) => Json::String(s.replace(Action::CAUGHT_ERROR, escaped)),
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
        use protocol::zcl::ZclStatusError;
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
        let p = Payload::from_iter([(
            "electricity_records".to_string(),
            json!(r#"{"type":"hour","status":"failed","error":"{error}"}"#),
        )]);
        let out = substitute_error(&p, r#"no "route""#);
        let v: Json = serde_json::from_str(out["electricity_records"].as_str().unwrap()).unwrap();
        assert_eq!(v["error"], json!(r#"no "route""#));
    }

    /// herdsman `catch (error) { cleanup; throw error; }`: the fallback runs, then the `Try`
    /// fails with the error caught, or with the fallback's own message.
    #[tokio::test]
    async fn try_fallback_can_fail() {
        use crate::Host;
        use protocol::types::EntityId;
        let (c, host) = brightness_move::core();
        let ieee = brightness_move::IEEE;
        let attempt = |fallback: Action| Action::Try {
            actions: vec![Action::Fail("Timeout".into())],
            fallback: vec![
                Action::PublishState(Payload::from_iter([("cleaned".into(), json!(true))])),
                fallback,
            ],
        };
        let e = c
            .execute(ieee, &attempt(Action::rethrow()))
            .await
            .unwrap_err();
        assert_eq!(e.to_string(), "Timeout");
        assert_eq!(host.state(EntityId::Device(ieee))["cleaned"], json!(true));
        let e = c
            .execute(ieee, &attempt(Action::Fail("Failed ({error})".into())))
            .await
            .unwrap_err();
        assert_eq!(e.to_string(), "Failed (Timeout)");
        let wait = Action::Wait { ms: 0 };
        assert!(c.execute(ieee, &attempt(wait)).await.is_ok(), "caught");
    }

    mod brightness_move {
        //! [`devices::BrightnessMove`] steps driven by [`Action::Timer`] / [`Action::for_device`].

        use std::sync::Arc;
        use std::time::Duration;

        use crate::test_support::{TestHost, test_core};
        use crate::{Host, Zigbee};
        use devices::{Action, BrightnessMove};
        use protocol::types::{EntityId, Ieee};

        pub(super) const IEEE: Ieee = Ieee(0x0015_8d00_0123_4567);

        /// A Shelly BLU Remote Control ZB in a core without the application.
        pub(super) fn core() -> (Arc<Zigbee>, Arc<TestHost>) {
            let record = serde_json::json!({
                "id": 2, "type": "EndDevice", "ieeeAddr": IEEE, "nwkAddr": 4660,
                "manufName": "Shelly", "modelId": "BLU Remote Control ZB", "epList": [1],
                "endpoints": {}, "interviewCompleted": true, "meta": {}
            });
            test_core("move", &[record])
        }

        #[tokio::test(start_paused = true)]
        async fn steps_until_stopped_and_follows_the_direction() {
            let (c, host) = core();
            let brightness = || host.state(EntityId::Device(IEEE))["brightness"].clone();
            let last_delta = || {
                (host.take_published().into_iter())
                    .rev()
                    .find_map(|(_, state)| state.get("action_brightness_delta").cloned())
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
            let start = |c: &Arc<Zigbee>| {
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
            assert_eq!(brightness(), 155);
            assert_eq!(last_delta(), Some(serde_json::json!(-100)));
            tick().await;
            assert_eq!(brightness(), 55);
            tick().await;
            assert_eq!(brightness(), 0, "clamped");
            // the direction changes while the timer runs
            assert!(!store.start_brightness_move(IEEE, 1, true));
            tick().await;
            assert_eq!(brightness(), 100);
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
            assert_eq!(brightness(), 100);
        }
    }

    mod retry {
        //! [`Action::Retry`]: all attempts with their pauses, the last error is the result.

        use std::sync::Arc;
        use std::sync::atomic::{AtomicU32, Ordering};

        use super::brightness_move::{IEEE, core};
        use devices::{Action, ZclAction};

        /// Counts its runs, then fails (a request without an adapter) unless `ok`.
        fn counted(runs: &Arc<AtomicU32>, ok: bool) -> Action {
            let runs = runs.clone();
            Action::for_device(move |_, _, _| {
                runs.fetch_add(1, Ordering::SeqCst);
                if ok {
                    vec![]
                } else {
                    vec![Action::Zcl(ZclAction::read("genBasic", ["modelId"]))]
                }
            })
        }

        #[tokio::test(start_paused = true)]
        async fn retries_with_pauses_and_returns_the_last_error() {
            let (c, _host) = core();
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

        use super::brightness_move::{IEEE, core};
        use crate::Host;
        use crate::execute::{GroupMember, Target};
        use devices::{Action, DeviceCondition, Payload};
        use protocol::types::EntityId;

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
            let (c, host) = core();
            let group = || host.state(EntityId::Group(5));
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
            assert!(group().is_empty());
            tick(100).await;
            assert_eq!(group()["state"], json!("ON"));
            assert_eq!(group()["brightness"], json!(10));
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
            assert_eq!(group()["state"], json!("ON"));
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
            assert_eq!(group()["color_mode"], json!("xy"));
            // device specific steps are skipped without touching the member
            run(Action::AttachCluster {
                side: devices::ClusterSide::Output,
                endpoint: 1,
                cluster: "genOnOff".into(),
            })
            .await
            .unwrap();
            assert!(c.device(IEEE).unwrap().endpoint(1).is_none());
            assert!(
                host.state(EntityId::Device(IEEE)).is_empty(),
                "the member's state is untouched"
            );
        }
    }
}
