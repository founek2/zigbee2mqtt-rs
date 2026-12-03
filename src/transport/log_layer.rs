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

/// Forwards log records (info and above) to `bridge/logging`.
pub struct BusLogLayer {
    pub tx: mpsc::UnboundedSender<(String, String)>,
}

struct MessageVisitor(String);

impl tracing::field::Visit for MessageVisitor {
    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        if field.name() == "message" {
            self.0 = format!("{value:?}");
        }
    }
    fn record_str(&mut self, field: &tracing::field::Field, value: &str) {
        if field.name() == "message" {
            self.0 = value.to_string();
        }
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
        let mut v = MessageVisitor(String::new());
        event.record(&mut v);
        let level = match level {
            tracing::Level::ERROR => "error",
            tracing::Level::WARN => "warning",
            _ => "info",
        };
        let _ = self.tx.send((level.to_string(), v.0));
    }
}

pub fn spawn_log_forwarder(bus: Arc<Bus>, mut rx: mpsc::UnboundedReceiver<(String, String)>) {
    tokio::spawn(async move {
        while let Some((level, message)) = rx.recv().await {
            bus.log(&level, &message);
        }
    });
}
