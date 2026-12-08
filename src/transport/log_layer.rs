//! `bridge/logging`: a tracing layer forwarding log records to the bus.

use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use tokio::sync::{mpsc, watch};
use tracing_subscriber::{EnvFilter, Registry, reload};

use crate::bus::Bus;
use crate::config::{LogLevel, Settings};

/// Verbosity of a zigbee2mqtt log level: `error` 0, `warning` 1, `info` 2, `debug` 3.
fn rank(level: LogLevel) -> u8 {
    match level {
        LogLevel::Error => 0,
        LogLevel::Warning => 1,
        LogLevel::Info => 2,
        LogLevel::Debug => 3,
    }
}

/// The console filter for a zigbee2mqtt `advanced.log_level`.
pub fn level_filter(level: LogLevel) -> EnvFilter {
    let level = match level {
        LogLevel::Error => "error",
        LogLevel::Warning => "warn",
        LogLevel::Info => "info",
        LogLevel::Debug => "debug",
    };
    EnvFilter::new(format!("zigbee2mqtt_rs={level}"))
}

/// Changes the level of the console log and of `bridge/logging` while running (zigbee2mqtt
/// `logger.setLevel`).
pub struct LogLevelControl {
    /// the console's filter (`None` in tests)
    console: Option<reload::Handle<EnvFilter, Registry>>,
    bus: Arc<AtomicU8>,
}

impl LogLevelControl {
    pub fn new(console: Option<reload::Handle<EnvFilter, Registry>>, bus: &BusLogLayer) -> Self {
        let bus = bus.level.clone();
        Self { console, bus }
    }

    fn set(&self, level: LogLevel) {
        self.bus.store(rank(level), Ordering::Relaxed);
        if let Some(handle) = &self.console
            && let Err(e) = handle.reload(level_filter(level))
        {
            tracing::warn!("Changing the log level failed: {e}");
        }
    }

    /// Applies every change of `advanced.log_level` (`bridge/request/options`) right away.
    pub fn follow(self, mut settings: watch::Receiver<Arc<Settings>>) {
        let mut level = settings.borrow_and_update().advanced.log_level;
        tokio::spawn(async move {
            while settings.changed().await.is_ok() {
                let changed = settings.borrow_and_update().advanced.log_level;
                if changed != level {
                    level = changed;
                    self.set(level);
                }
            }
        });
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
    pub fn new(
        tx: mpsc::UnboundedSender<(String, String)>,
        log_level: LogLevel,
        debug: bool,
    ) -> Self {
        let level = Arc::new(AtomicU8::new(rank(log_level)));
        Self { tx, level, debug }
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
        let subscriber =
            tracing_subscriber::registry().with(BusLogLayer::new(tx, LogLevel::Info, false));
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

    fn forwarded(log_level: LogLevel, debug: bool) -> Vec<String> {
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

    /// zigbee2mqtt `bridge.ts` `bridgeOptions`: `logger.setLevel` with the new `log_level`.
    #[tokio::test]
    async fn a_changed_log_level_applies_right_away() {
        let (tx, mut rx) = mpsc::unbounded_channel();
        let layer = BusLogLayer::new(tx, LogLevel::Info, true);
        let (settings, follow) = watch::channel(Arc::new(Settings::default()));
        LogLevelControl::new(None, &layer).follow(follow);
        let _default = tracing::subscriber::set_default(tracing_subscriber::registry().with(layer));
        tracing::debug!("before");
        let mut changed = Settings::default();
        changed.advanced.log_level = LogLevel::Debug;
        settings.send_replace(Arc::new(changed));
        tokio::task::yield_now().await;
        tracing::debug!("after");
        let lines: Vec<String> = std::iter::from_fn(|| rx.try_recv().ok())
            .map(|(_, line)| line)
            .collect();
        assert_eq!(lines, ["z2m: after"]);
    }

    /// zigbee2mqtt `bridge.ts`: the transport hangs off the logger, so records above
    /// `log_level` never reach `bridge/logging`, and debug ones only with
    /// `log_debug_to_mqtt_frontend`.
    #[test]
    fn follows_log_level_and_debug_to_frontend() {
        assert_eq!(
            forwarded(LogLevel::Info, false),
            ["error", "warning", "info"]
        );
        assert_eq!(forwarded(LogLevel::Warning, false), ["error", "warning"]);
        assert_eq!(
            forwarded(LogLevel::Debug, false),
            ["error", "warning", "info"]
        );
        assert_eq!(
            forwarded(LogLevel::Info, true),
            ["error", "warning", "info"]
        );
        assert_eq!(
            forwarded(LogLevel::Debug, true),
            ["error", "warning", "info", "debug"]
        );
    }
}
