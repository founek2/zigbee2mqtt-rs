//! Control flow of actions: timers, `try` / fallbacks, retries.

use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use serde_json::Value as Json;

use super::Target;
use crate::Zigbee;
use devices::{Action, Payload, RetryOptions};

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

    /// [`Action::AllSettled`]: every action runs; the first failure is the result.
    pub(super) async fn execute_all_settled(
        self: &Arc<Self>,
        target: &Target,
        actions: &[Action],
    ) -> Result<Payload> {
        let mut state = Payload::new();
        let mut first = None;
        for a in actions {
            match self.execute_boxed(target, a).await {
                Ok(s) => state.extend(s),
                Err(e) => {
                    tracing::debug!("{target}: step failed, the others go on: {e:#}");
                    first.get_or_insert(e);
                }
            }
        }
        first.map_or(Ok(state), Err)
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
                    Action::Log { level, message } => Action::Log {
                        level: *level,
                        message: message.replace(Action::CAUGHT_ERROR, &error),
                    },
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
        (attempts, pause_ms): (u32, u64),
        actions: &[Action],
        options: &RetryOptions,
    ) -> Result<Payload> {
        let attempts = attempts.max(1);
        let mut attempt = 1;
        loop {
            let e = match self.execute_all(target, actions).await {
                Ok(state) => return Ok(state),
                Err(e) => e,
            };
            if let Some(warn) = &options.warn {
                let text = warn
                    .replace("{attempt}", &attempt.to_string())
                    .replace("{error}", &format!("{e:#}"));
                tracing::warn!("{text}");
            }
            if attempt == attempts {
                if let Some(exhausted) = &options.exhausted {
                    tracing::error!("{}", exhausted.replace("{attempts}", &attempts.to_string()));
                }
                return Err(e);
            }
            let factor = if options.growing_pause {
                u64::from(attempt)
            } else {
                1
            };
            tokio::time::sleep(Duration::from_millis(pause_ms.saturating_mul(factor))).await;
            attempt += 1;
        }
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
mod tests;
