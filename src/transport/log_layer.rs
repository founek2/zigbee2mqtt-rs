//! `bridge/logging`: a tracing layer forwarding log records to the bus.

use std::sync::Arc;

use tokio::sync::mpsc;

use crate::bus::Bus;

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
