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

/// herdsman's promise chains in `globalStore`: the second waits for the whole first one.
#[tokio::test(start_paused = true)]
async fn serialized_actions_run_one_after_the_other() {
    let (c, host) = brightness_move::core();
    let ieee = brightness_move::IEEE;
    let publish = |v: u8| Action::PublishState(Payload::from_iter([("n".into(), json!(v))]));
    let queued = |key: &str, v| Action::Serialized {
        key: key.into(),
        actions: vec![publish(v), Action::Wait { ms: 1000 }, publish(v + 1)],
    };
    let (first, second, other) = (queued("a", 1), queued("a", 3), queued("b", 5));
    let (a, b, o) = tokio::join!(
        c.execute(ieee, &first),
        c.execute(ieee, &second),
        c.execute(ieee, &other)
    );
    assert!(a.is_ok() && b.is_ok() && o.is_ok());
    let order: Vec<_> = (host.take_published().into_iter())
        .map(|(_, p)| p["n"].as_u64().unwrap())
        .collect();
    let of_a: Vec<_> = order.iter().copied().filter(|n| *n < 5).collect();
    assert_eq!(of_a, [1, 2, 3, 4]);
    assert!(
        order[..2].contains(&5),
        "another key doesn't wait: {order:?}"
    );
    // a failure doesn't block the queue
    let fail = Action::Serialized {
        key: "a".into(),
        actions: vec![Action::Fail("no".into())],
    };
    assert!(c.execute(ieee, &fail).await.is_err());
    assert!(c.execute(ieee, &queued("a", 7)).await.is_ok());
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
        let store = c.registry().shared_store();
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
    use devices::{Action, RetryOptions, ZclAction};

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
        let retry = |ok| Action::retry(3, 1500, vec![counted(&runs, ok)]);
        let start = tokio::time::Instant::now();
        assert!(c.execute(IEEE, &retry(false)).await.is_err());
        assert_eq!(runs.load(Ordering::SeqCst), 3);
        assert_eq!(start.elapsed().as_millis(), 3000, "two pauses");

        runs.store(0, Ordering::SeqCst);
        c.execute(IEEE, &retry(true)).await.unwrap();
        assert_eq!(runs.load(Ordering::SeqCst), 1, "no retry after a success");
    }

    /// Sunricher's configure loop: `utils.sleep(2000 * retryCount)` after the n-th failure.
    #[tokio::test(start_paused = true)]
    async fn a_growing_pause_is_longer_after_each_failure() {
        let (c, _host) = core();
        let runs = Arc::new(AtomicU32::new(0));
        let retry = Action::Retry {
            attempts: 3,
            pause_ms: 2000,
            actions: vec![counted(&runs, false)],
            options: Some(Box::new(RetryOptions {
                growing_pause: true,
                warn: Some("Configure attempt {attempt} failed: {error}".into()),
                exhausted: Some("Failed to configure device after {attempts} attempts".into()),
            })),
        };
        let start = tokio::time::Instant::now();
        assert!(c.execute(IEEE, &retry).await.is_err());
        assert_eq!(runs.load(Ordering::SeqCst), 3);
        assert_eq!(start.elapsed().as_millis(), 2000 + 4000);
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

mod received {
    //! Actions run for a message the device sent ([`Target::Received`]): their `Publish`
    //! actions, also from timers, go out as received state, which `throttle` holds back.

    use std::time::Duration;

    use serde_json::json;

    use super::brightness_move::{IEEE, core};
    use crate::Host;
    use devices::{Action, Payload};
    use protocol::types::EntityId;

    fn publish(key: &str, value: serde_json::Value) -> Action {
        Action::PublishState(Payload::from_iter([(key.to_string(), value)]))
    }

    #[tokio::test(start_paused = true)]
    async fn publishes_of_a_received_message_are_received_state() {
        let (c, host) = core();
        // the converters' `publish` and `publish_before`
        c.execute_received(IEEE, &publish("action", json!("single")))
            .await
            .unwrap();
        let before =
            Action::PublishBefore(Payload::from_iter([("action".to_string(), json!("hold"))]));
        c.execute_received(IEEE, &before).await.unwrap();
        assert_eq!(host.take_received(), [IEEE, IEEE]);
        // a timer a converter started (`occupancy_timeout`, a lumi `release`)
        let timer = Action::Timer {
            key: "occupancy_timer_1".into(),
            ms: 100,
            action: Box::new(publish("occupancy", json!(false))),
        };
        c.execute_received(IEEE, &timer).await.unwrap();
        assert!(host.take_received().is_empty());
        tokio::time::sleep(Duration::from_millis(150)).await;
        assert_eq!(host.take_received(), [IEEE]);
        assert_eq!(host.state(EntityId::Device(IEEE))["occupancy"], false);
        // the same actions for a `/set`, a configure step or a poll are not received state
        c.execute(IEEE, &publish("state", json!("ON")))
            .await
            .unwrap();
        c.execute(IEEE, &timer).await.unwrap();
        tokio::time::sleep(Duration::from_millis(150)).await;
        assert!(host.take_received().is_empty());
        assert_eq!(host.state(EntityId::Device(IEEE))["state"], "ON");
    }
}
