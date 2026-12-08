//! `bridge/logging`: a tracing layer forwarding log records to the bus.

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, OnceLock};

use tokio::sync::mpsc;
use tracing_subscriber::{EnvFilter, Registry, reload};

use crate::bus::Bus;

static RELOAD: OnceLock<reload::Handle<EnvFilter, Registry>> = OnceLock::new();
/// The level of the [`BusLogLayer`] in use, so [`set_log_level`] changes it too.
static BUS_LEVEL: OnceLock<Arc<AtomicU8>> = OnceLock::new();

/// Verbosity of a zigbee2mqtt log level: `error` 0, `warning` 1, `info` 2, `debug` 3.
fn rank(level: &str) -> u8 {
    match level {
        "error" => 0,
        "warning" | "warn" => 1,
        "debug" => 3,
        _ => 2,
    }
}

/// The console filter for a zigbee2mqtt `advanced.log_level` (`error`, `warning`, `info`, `debug`).
pub fn level_filter(level: &str) -> EnvFilter {
    let level = if level == "warning" { "warn" } else { level };
    EnvFilter::new(format!("zigbee2mqtt_rs={level}"))
}

/// Remembers the handle that changes the console filter (see [`set_log_level`]).
pub fn set_reload_handle(handle: reload::Handle<EnvFilter, Registry>) {
    let _ = RELOAD.set(handle);
}

/// Applies a changed `advanced.log_level` to the console log and `bridge/logging` without a
/// restart.
pub fn set_log_level(level: &str) {
    if let Some(bus_level) = BUS_LEVEL.get() {
        bus_level.store(rank(level), Ordering::Relaxed);
    }
    if let Some(handle) = RELOAD.get()
        && let Err(e) = handle.reload(level_filter(level))
    {
        tracing::warn!("Changing the log level failed: {e}");
    }
}

/// Forwards log records to `bridge/logging`, as zigbee2mqtt's logger words them:
/// `<namespace>: <message>`. The namespace is the record's `ns` field
/// (`tracing::info!(ns = "zhc:tz", ..)`, herdsman-converters' `zhc:*`), `z2m` without one.
///
/// Like zigbee2mqtt's `bridge` extension, records above `advanced.log_level` are dropped, and
/// debug records are forwarded only with `advanced.log_debug_to_mqtt_frontend`.
pub struct BusLogLayer {
    tx: mpsc::UnboundedSender<(String, String)>,
    level: Arc<AtomicU8>,
    debug: bool,
}

impl BusLogLayer {
    /// `log_level` and `debug` (`log_debug_to_mqtt_frontend`) from the settings.
    pub fn new(tx: mpsc::UnboundedSender<(String, String)>, log_level: &str, debug: bool) -> Self {
        let level = Arc::new(AtomicU8::new(rank(log_level)));
        Self { tx, level, debug }
    }

    /// Makes [`set_log_level`] change this layer's level (the one installed at start).
    pub fn follow_log_level(self) -> Self {
        let _ = BUS_LEVEL.set(self.level.clone());
        self
    }

    fn forwards(&self, level: tracing::Level) -> bool {
        let rank = match level {
            tracing::Level::ERROR => 0,
            tracing::Level::WARN => 1,
            tracing::Level::INFO => 2,
            tracing::Level::DEBUG if self.debug => 3,
            _ => return false,
        };
        rank <= self.level.load(Ordering::Relaxed)
    }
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
        if !self.forwards(level) || !event.metadata().target().starts_with("zigbee2mqtt_rs") {
            return;
        }
        let mut v = MessageVisitor::default();
        event.record(&mut v);
        let level = match level {
            tracing::Level::ERROR => "error",
            tracing::Level::WARN => "warning",
            tracing::Level::INFO => "info",
            _ => "debug",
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
        let subscriber = tracing_subscriber::registry().with(BusLogLayer::new(tx, "info", false));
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

    fn forwarded(log_level: &str, debug: bool) -> Vec<String> {
        let (tx, mut rx) = mpsc::unbounded_channel();
        let subscriber =
            tracing_subscriber::registry().with(BusLogLayer::new(tx, log_level, debug));
        tracing::subscriber::with_default(subscriber, || {
            tracing::error!("e");
            tracing::warn!("w");
            tracing::info!("i");
            tracing::debug!("d");
            tracing::trace!("t");
        });
        std::iter::from_fn(|| rx.try_recv().ok())
            .map(|(level, _)| level)
            .collect()
    }

    /// zigbee2mqtt `bridge.ts`: the transport hangs off the logger, so records above
    /// `log_level` never reach `bridge/logging`, and debug ones only with
    /// `log_debug_to_mqtt_frontend`.
    #[test]
    fn follows_log_level_and_debug_to_frontend() {
        assert_eq!(forwarded("info", false), ["error", "warning", "info"]);
        assert_eq!(forwarded("warning", false), ["error", "warning"]);
        assert_eq!(forwarded("debug", false), ["error", "warning", "info"]);
        assert_eq!(forwarded("info", true), ["error", "warning", "info"]);
        assert_eq!(
            forwarded("debug", true),
            ["error", "warning", "info", "debug"]
        );
    }
}
