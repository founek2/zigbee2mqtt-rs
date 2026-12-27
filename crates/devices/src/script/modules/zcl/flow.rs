//! Control flow of `zcl::` actions: endpoints, conditions, `try` / `catch`, timers, publishing.

use rhai::{Array, Dynamic, FuncRegistration, Map, Module};

use crate::script::RhaiResult;
use crate::script::convert::{cast_actions, err, to_json};
use crate::{Action, LogLevel, Payload, ZclAction};
use protocol::zcl;

/// `try { ...actions } catch { ...fallback }`: the first failure skips the rest and runs the
/// fallback
fn attempt(actions: Array, fallback: Array) -> RhaiResult<Action> {
    Ok(Action::Try {
        actions: cast_actions(actions).map_err(|e| e.to_string())?,
        fallback: cast_actions(fallback).map_err(|e| e.to_string())?,
    })
}

/// `while (retryCount < attempts) { try { ...actions; break } catch { ..; await sleep(..) } }`:
/// `actions` again after `pause_ms` when one fails, at most `attempts` times. Options:
/// `growing_pause: true` (the n-th failure waits n times `pause_ms`), `warn` (logged after each
/// failure, `{attempt}` and `{error}` replaced), `exhausted` (logged as an error after the last,
/// `{attempts}` replaced).
fn retry(attempts: i64, pause_ms: i64, actions: Array, options: &Map) -> RhaiResult<Action> {
    let text = |key: &str| -> RhaiResult<Option<String>> {
        match options.get(key) {
            None => Ok(None),
            Some(v) if v.is_string() => Ok(Some(v.to_string())),
            Some(v) => {
                Err(format!("zcl::retry: {key} must be a string, got {}", v.type_name()).into())
            }
        }
    };
    if let Some(k) = options
        .keys()
        .find(|k| !["growing_pause", "warn", "exhausted"].contains(&k.as_str()))
    {
        return err(format!(
            "zcl::retry: unknown option '{k}' (expected one of growing_pause, warn, exhausted)"
        ));
    }
    let growing_pause = match options.get("growing_pause") {
        None => false,
        Some(v) => v
            .as_bool()
            .map_err(|t| format!("zcl::retry: growing_pause must be true or false, got {t}"))?,
    };
    let retry_options = crate::RetryOptions {
        growing_pause,
        warn: text("warn")?,
        exhausted: text("exhausted")?,
    };
    Ok(Action::Retry {
        attempts: u32::try_from(attempts)
            .map_err(|_| format!("zcl::retry: invalid attempts {attempts}"))?,
        pause_ms: u64::try_from(pause_ms)
            .map_err(|_| format!("zcl::retry: invalid pause {pause_ms}"))?,
        actions: cast_actions(actions).map_err(|e| e.to_string())?,
        options: (retry_options != crate::RetryOptions::default()).then(|| Box::new(retry_options)),
    })
}

fn payload(p: Map, name: &str) -> RhaiResult<Payload> {
    match to_json(&Dynamic::from_map(p)) {
        serde_json::Value::Object(map) => Ok(map),
        _ => Err(format!("{name}: expected a map").into()),
    }
}

pub(super) fn register(m: &mut Module) {
    // `for (const id of ids) { const ep = device.getEndpoint(id); if (ep) { ...actions } }`
    FuncRegistration::new("for_endpoints").set_into_module(
        m,
        |ids: Array, actions: Array| -> RhaiResult<Action> {
            let ids = ids
                .iter()
                .map(|i| {
                    i.as_int()
                        .ok()
                        .and_then(|i| u8::try_from(i).ok())
                        .ok_or("for_endpoints: endpoint IDs must be numbers")
                })
                .collect::<Result<_, _>>()?;
            let actions = cast_actions(actions).map_err(|e| e.to_string())?;
            Ok(Action::ForEachEndpoint {
                endpoints: crate::EndpointSelector::Ids(ids),
                actions,
            })
        },
    );
    // `for (const ep of device.endpoints) { if (ep.supportsInputCluster(cluster)) { ..; break; } }`
    FuncRegistration::new("on_first_endpoint_with").set_into_module(
        m,
        |cluster: &str, actions: Array| -> RhaiResult<Action> {
            let actions = cast_actions(actions).map_err(|e| e.to_string())?;
            Ok(Action::ForEachEndpoint {
                endpoints: crate::EndpointSelector::FirstInputCluster(cluster.into()),
                actions,
            })
        },
    );
    // a read that fails with `error` unless the device answers `attribute` = `value`
    FuncRegistration::new("expect_read").set_into_module(
        m,
        |read: Action, attribute: &str, value: Dynamic, error: &str| -> RhaiResult<Action> {
            let Action::Zcl(action @ ZclAction::Read { .. }) = read else {
                return err("expect_read: the first argument must be zcl::read(..)");
            };
            Ok(Action::ExpectRead {
                action: Box::new(action),
                attribute: attribute.into(),
                value: to_json(&value),
                error: error.into(),
            })
        },
    );
    // `try { await ... } catch { }`: a failure is only logged
    // herdsman `setTimeout(() => publish(..))` / timers kept in `globalStore`
    FuncRegistration::new("timer").set_into_module(
        m,
        |key: &str, ms: i64, a: Action| -> RhaiResult<Action> {
            Ok(Action::Timer {
                key: key.into(),
                ms: u64::try_from(ms).map_err(|_| "timer: ms must not be negative")?,
                action: Box::new(a),
            })
        },
    );
    // `if (<device predicate>) { ...actions } else { ...otherwise }`
    FuncRegistration::new("if_device").set_into_module(m, |c: Map, actions: Array| {
        if_device(&c, actions, Array::new())
    });
    FuncRegistration::new("if_device")
        .set_into_module(m, |c: Map, actions: Array, otherwise: Array| {
            if_device(&c, actions, otherwise)
        });
    FuncRegistration::new("attempt")
        .set_into_module(m, |actions: Array| attempt(actions, Array::new()));
    FuncRegistration::new("attempt").set_into_module(m, attempt);
    // `(await Promise.allSettled(requests)).filter(rejected).forEach((e) => { throw e.reason })`:
    // every step, then the first failure
    FuncRegistration::new("all_settled").set_into_module(
        m,
        |actions: Array| -> RhaiResult<Action> {
            Ok(Action::AllSettled(
                cast_actions(actions).map_err(|e| e.to_string())?,
            ))
        },
    );
    // `throw error` in a `catch`: in a fallback of `attempt`, fails with the error caught
    FuncRegistration::new("rethrow").set_into_module(m, Action::rethrow);
    FuncRegistration::new("retry").set_into_module(m, |n: i64, ms: i64, actions: Array| {
        retry(n, ms, actions, &Map::new())
    });
    FuncRegistration::new("retry").set_into_module(m, |n: i64, ms: i64, actions: Array, o: Map| {
        retry(n, ms, actions, &o)
    });
    // `utils.ignoreErrors(func, ["UNSUPPORTED_ATTRIBUTE", ..])`: a ZCL status named in
    // `statuses` skips the rest of `actions` and isn't an error
    FuncRegistration::new("ignore_status").set_into_module(
        m,
        |actions: Array, statuses: Array| -> RhaiResult<Action> {
            let on_status = statuses
                .into_iter()
                .map(|s| {
                    let name = s.to_string();
                    (0..=u8::MAX)
                        .find(|&c| zcl::status::status_name(c) == name)
                        .map(|c| (c, vec![]))
                        .ok_or_else(|| format!("ignore_status: unknown ZCL status {name}").into())
                })
                .collect::<RhaiResult<_>>()?;
            Ok(Action::OnStatus {
                actions: cast_actions(actions).map_err(|e| e.to_string())?,
                on_status,
            })
        },
    );
    FuncRegistration::new("cancel_timers")
        .set_into_module(m, |key: &str| Action::CancelTimers { key: key.into() });
    // timers kept under a name instead of an entity: cancelled for every device
    FuncRegistration::new("cancel_timers_of_all")
        .set_into_module(m, |key: &str| Action::CancelTimersOfAll { key: key.into() });
    FuncRegistration::new("publish_state").set_into_module(m, |p: Map| -> RhaiResult<Action> {
        payload(p, "publish_state").map(Action::PublishState)
    });
    // `publish(..)` in a converter: from a responder, published before the converters' payload
    // of the same message
    FuncRegistration::new("publish_before").set_into_module(m, |p: Map| -> RhaiResult<Action> {
        payload(p, "publish_before").map(Action::PublishBefore)
    });
    FuncRegistration::new("optional").set_into_module(m, |a: Action| Action::Optional(Box::new(a)));
    // `try { await reporting.batteryVoltage(endpoint) } catch { }`: several actions, the rest
    // skipped after a failure (`zcl::attempt(actions)`)
    FuncRegistration::new("optional").set_into_module(m, |actions: Array| -> RhaiResult<Action> {
        let mut actions = cast_actions(actions).map_err(|e| e.to_string())?;
        Ok(match actions.len() {
            1 => Action::Optional(Box::new(actions.remove(0))),
            _ => Action::Try {
                actions,
                fallback: vec![],
            },
        })
    });
    // `throw new Error(message)` after the actions before it ran (a converter that publishes or
    // sends first, then fails)
    FuncRegistration::new("fail")
        .set_into_module(m, |message: &str| Action::Fail(message.to_string()));
    // `logger.warning(message)` when the action runs; in a `zcl::attempt` fallback `{error}` is
    // the error caught (herdsman `catch (error) { logger.warning(`.. ${error.message}`) }`)
    FuncRegistration::new("warn").set_into_module(m, |message: &str| Action::warn(message));
    // `logger.error(message)` when the action runs, `{error}` as for `zcl::warn`
    FuncRegistration::new("log_error").set_into_module(m, |message: &str| Action::Log {
        level: LogLevel::Error,
        message: message.to_string(),
    });
    // `await utils.sleep(ms)`: the next action waits
    FuncRegistration::new("wait").set_into_module(m, |ms: i64| Action::Wait {
        ms: u64::try_from(ms).unwrap_or(0),
    });
    // a pause computed in milliseconds with a fraction (`delta * (time / 100) * 1000`): the
    // whole milliseconds, as Node's timers take them
    FuncRegistration::new("wait").set_into_module(m, |ms: f64| Action::Wait { ms: whole_ms(ms) });
    // `setTimeout(.., ms)`: `a` runs later, not waited for
    FuncRegistration::new("delayed").set_into_module(m, |ms: i64, a: Action| Action::Delayed {
        ms: u64::try_from(ms).unwrap_or(0),
        action: Box::new(a),
    });
}

/// `#{ manufacturer_name: [..], app_version: [..], sw_build_id: [..] }` of `zcl::if_device`.
pub(in crate::script) fn device_condition(c: &Map) -> RhaiResult<crate::DeviceCondition> {
    const KEYS: [&str; 10] = [
        "manufacturer_name",
        "app_version",
        "sw_build_id",
        "endpoint",
        "input_cluster",
        "power_source",
        "type",
        "all",
        "any",
        "not",
    ];
    if let Some(k) = c.keys().find(|k| !KEYS.contains(&k.as_str())) {
        return Err(format!("device condition: unknown key '{k}' (expected {KEYS:?})").into());
    }
    let list = |k: &str| -> Vec<Dynamic> {
        c.get(k)
            .and_then(|v| v.clone().into_array().ok())
            .unwrap_or_default()
    };
    let app_versions = list("app_version")
        .iter()
        .map(|v| {
            v.as_int()
                .ok()
                .and_then(|v| u64::try_from(v).ok())
                .ok_or("if_device: app_version must be numbers")
        })
        .collect::<Result<_, _>>()?;
    let any = list("any")
        .into_iter()
        .map(|v| {
            let m = v
                .try_cast::<Map>()
                .ok_or("device condition: 'any' must hold condition maps")?;
            device_condition(&m)
        })
        .collect::<RhaiResult<_>>()?;
    let number = |v: &Dynamic, what: &str| -> RhaiResult<i64> {
        v.as_int()
            .map_err(|_| format!("device condition: {what} must be numbers").into())
    };
    let endpoints = list("endpoint")
        .iter()
        .map(|v| Ok(u8::try_from(number(v, "endpoint")?).map_err(|e| e.to_string())?))
        .collect::<RhaiResult<_>>()?;
    // `input_cluster: [[endpoint, cluster], ..]`
    let input_clusters = list("input_cluster")
        .into_iter()
        .map(|pair| {
            let pair = pair.into_array().unwrap_or_default();
            let [ep, cluster] = pair.as_slice() else {
                return Err(
                    "device condition: input_cluster holds [endpoint, cluster] pairs".into(),
                );
            };
            let ep = u8::try_from(number(ep, "input_cluster")?).map_err(|e| e.to_string())?;
            let cluster =
                u16::try_from(number(cluster, "input_cluster")?).map_err(|e| e.to_string())?;
            Ok((ep, cluster))
        })
        .collect::<RhaiResult<_>>()?;
    let flag = |k: &str| c.get(k).and_then(|v| v.as_bool().ok()).unwrap_or(false);
    Ok(crate::DeviceCondition {
        manufacturer_names: list("manufacturer_name")
            .iter()
            .map(ToString::to_string)
            .collect(),
        app_versions,
        sw_build_ids: list("sw_build_id")
            .iter()
            .map(ToString::to_string)
            .collect(),
        endpoints,
        input_clusters,
        any_input_clusters: vec![],
        power_sources: list("power_source")
            .iter()
            .map(ToString::to_string)
            .collect(),
        device_types: (list("type").iter())
            .map(|t| {
                t.to_string()
                    .parse()
                    .map_err(|e| format!("device condition: {e}"))
            })
            .collect::<Result<_, _>>()?,
        all: flag("all"),
        any,
        not: flag("not"),
    })
}

fn if_device(c: &Map, actions: Array, otherwise: Array) -> RhaiResult<Action> {
    Ok(Action::IfDevice {
        condition: device_condition(c)?,
        actions: cast_actions(actions).map_err(|e| e.to_string())?,
        otherwise: cast_actions(otherwise).map_err(|e| e.to_string())?,
    })
}

/// A pause as Node's timers take it: the whole milliseconds, 0 for a negative or NaN one.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a pause clamped to 0.. and truncated (saturating), as Node's timers do"
)]
fn whole_ms(ms: f64) -> u64 {
    if ms.is_nan() || ms <= 0.0 {
        0
    } else {
        ms.trunc() as u64
    }
}
