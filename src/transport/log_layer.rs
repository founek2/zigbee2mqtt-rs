//! `bridge/logging`: a tracing layer forwarding log records to the bus.

use std::sync::{Arc, OnceLock};

use tokio::sync::mpsc;
use tracing_subscriber::{EnvFilter, Registry, reload};

use crate::bus::Bus;

static RELOAD: OnceLock<reload::Handle<EnvFilter, Registry>> = OnceLock::new();

/// The console filter for a zigbee2mqtt `advanced.log_level` (`error`, `warning`, `info`, `debug`).
pub fn level_filter(level: &str) -> EnvFilter {
    let level = if level == "warning" { "warn" } else { level };
    EnvFilter::new(format!("zigbee2mqtt_rs={level}"))
}

/// Remembers the handle that changes the console filter (see [`set_log_level`]).
pub fn set_reload_handle(handle: reload::Handle<EnvFilter, Registry>) {
    let _ = RELOAD.set(handle);
}

/// Applies a changed `advanced.log_level` to the console log without a restart.
pub fn set_log_level(level: &str) {
    if let Some(handle) = RELOAD.get()
        && let Err(e) = handle.reload(level_filter(level))
    {
        tracing::warn!("Changing the log level failed: {e}");
    }
}

/// Forwards log records (info and above) to `bridge/logging`, as zigbee2mqtt's logger words
/// them: `<namespace>: <message>`. The namespace is the record's `ns` field
/// (`tracing::info!(ns = "zhc:tz", ..)`, herdsman-converters' `zhc:*`), `z2m` without one.
pub struct BusLogLayer {
    pub tx: mpsc::UnboundedSender<(String, String)>,
}

#[derive(Default)]
struct MessageVisitor {
    message: String,
    namespace: Option<String>,
}

impl tracing::field::Visit for MessageVisitor {
    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        match field.name() {
            "message" => self.message = format!("{value:?}"),
            "ns" => self.namespace = Some(format!("{value:?}").trim_matches('"').to_string()),
            _ => {}
        }
    }
    fn record_str(&mut self, field: &tracing::field::Field, value: &str) {
        match field.name() {
            "message" => self.message = value.to_string(),
            "ns" => self.namespace = Some(value.to_string()),
            _ => {}
        }
    }
}

impl MessageVisitor {
    /// zigbee2mqtt `logger.log`: `${namespace}: ${message}`.
    fn line(self) -> String {
        format!(
            "{}: {}",
            self.namespace.as_deref().unwrap_or("z2m"),
            self.message
        )
    }
}

impl<S: tracing::Subscriber> tracing_subscriber::Layer<S> for BusLogLayer {
    fn on_event(
        &self,
        event: &tracing::Event<'_>,
        _ctx: tracing_subscriber::layer::Context<'_, S>,
    ) {
        let level = *event.metadata().level();
        if level > tracing::Level::INFO || !event.metadata().target().starts_with("zigbee2mqtt_rs")
        {
            return;
        }
        let mut v = MessageVisitor::default();
        event.record(&mut v);
        let level = match level {
            tracing::Level::ERROR => "error",
            tracing::Level::WARN => "warning",
            _ => "info",
        };
        let _ = self.tx.send((level.to_string(), v.line()));
    }
}

pub fn spawn_log_forwarder(bus: Arc<Bus>, mut rx: mpsc::UnboundedReceiver<(String, String)>) {
    tokio::spawn(async move {
        while let Some((level, message)) = rx.recv().await {
            bus.log(&level, &message);
        }
    });
}

#[cfg(test)]
mod tests {
    use tracing_subscriber::layer::SubscriberExt;

    use super::*;

    /// zigbee2mqtt's `bridge/logging` messages carry the namespace (the web UI's Dev console
    /// shows the last `zhc:tz: Read result of ..`).
    #[test]
    fn messages_carry_the_namespace() {
        let (tx, mut rx) = mpsc::unbounded_channel();
        let subscriber = tracing_subscriber::registry().with(BusLogLayer { tx });
        tracing::subscriber::with_default(subscriber, || {
            tracing::info!("Successfully renamed");
            tracing::info!(ns = "zhc:tz", "Read result of 'genBasic': {{}}");
            tracing::debug!("not forwarded");
        });
        assert_eq!(
            rx.try_recv().unwrap(),
            ("info".into(), "z2m: Successfully renamed".into())
        );
        assert_eq!(
            rx.try_recv().unwrap(),
            (
                "info".into(),
                "zhc:tz: Read result of 'genBasic': {}".into()
            )
        );
        assert!(rx.try_recv().is_err());
    }
}
