//! Transports: the frontend WebSocket API (+ static frontend files) and MQTT.
//! Both carry exactly the zigbee2mqtt topics; the WebSocket strips `base_topic`.

use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use axum::Router;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Query, State};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use futures::{SinkExt, StreamExt};
use rumqttc::{AsyncClient, Event, LastWill, MqttOptions, Packet, QoS};
use serde_json::{Value as Json, json};
use tokio::sync::{broadcast, mpsc};

use crate::bridge::{Bus, Inbound};
use crate::config::{FrontendSettings, MqttSettings};
use crate::controller::Controller;

fn parse_payload(payload: &str) -> Json {
    serde_json::from_str(payload).unwrap_or_else(|_| Json::String(payload.to_string()))
}

// --- WebSocket --------------------------------------------------------------------------------

#[derive(Clone)]
struct WsState {
    controller: Arc<Controller>,
    inbound: mpsc::Sender<Inbound>,
    auth_token: Option<String>,
}

pub async fn serve_frontend(settings: FrontendSettings, controller: Arc<Controller>, inbound: mpsc::Sender<Inbound>) -> Result<()> {
    let state = WsState { controller, inbound, auth_token: settings.auth_token.clone() };
    let base = settings.base_url.trim_end_matches('/').to_string();
    let api = Router::new().route("/api", get(ws_handler)).with_state(state);
    let mut app = Router::new();
    // without `package_dir`, the web UI fetched by scripts/fetch-assets.sh is used when present
    let package_dir = settings.package_dir.clone().or_else(|| {
        let default = std::path::PathBuf::from("assets/frontend");
        default.join("index.html").exists().then_some(default)
    });
    if let Some(dir) = &package_dir {
        let index = dir.join("index.html");
        let files = tower_http::services::ServeDir::new(dir).fallback(tower_http::services::ServeFile::new(index));
        app = app.fallback_service(files);
    }
    let app = if base.is_empty() { app.merge(api) } else { Router::new().nest(&base, app.merge(api)) };
    let host = settings.host.clone().unwrap_or_else(|| "0.0.0.0".into());
    let listener = tokio::net::TcpListener::bind((host.as_str(), settings.port))
        .await
        .with_context(|| format!("binding frontend to {host}:{}", settings.port))?;
    tracing::info!("Started frontend on {host}:{} (WebSocket at {base}/api)", settings.port);
    axum::serve(listener, app).await?;
    Ok(())
}

#[derive(serde::Deserialize)]
struct WsQuery {
    token: Option<String>,
}

async fn ws_handler(ws: WebSocketUpgrade, Query(q): Query<WsQuery>, State(state): State<WsState>) -> Response {
    let authorized = state.auth_token.as_deref().is_none_or(|t| q.token.as_deref() == Some(t));
    ws.on_upgrade(move |socket| async move {
        if authorized {
            ws_session(socket, state).await;
        } else {
            let mut socket = socket;
            let _ = socket
                .send(Message::Close(Some(axum::extract::ws::CloseFrame { code: 4401, reason: "Unauthorized".into() })))
                .await;
        }
    })
    .into_response()
}

async fn ws_session(socket: WebSocket, state: WsState) {
    let (mut sink, mut stream) = socket.split();
    // subscribe before the initial dump so nothing published in between is lost
    let mut updates = state.controller.bus.subscribe();
    let mut initial: Vec<String> = state
        .controller
        .bus
        .retained()
        .into_iter()
        .map(|(topic, payload)| json!({"topic": topic, "payload": parse_payload(&payload)}).to_string())
        .collect();
    initial.extend(state.controller.all_states().into_iter().map(|(topic, payload)| json!({"topic": topic, "payload": payload}).to_string()));
    for m in initial {
        if sink.send(Message::Text(m.into())).await.is_err() {
            return;
        }
    }
    loop {
        tokio::select! {
            update = updates.recv() => match update {
                Ok(p) => {
                    let text = json!({"topic": p.topic, "payload": parse_payload(&p.payload)}).to_string();
                    if sink.send(Message::Text(text.into())).await.is_err() {
                        break;
                    }
                }
                Err(broadcast::error::RecvError::Lagged(n)) => tracing::warn!("WebSocket client lagged, {n} messages dropped"),
                Err(broadcast::error::RecvError::Closed) => break,
            },
            incoming = stream.next() => match incoming {
                Some(Ok(Message::Text(text))) => match serde_json::from_str::<Json>(&text) {
                    Ok(v) if v.get("topic").and_then(Json::as_str).is_some() => {
                        let topic = v["topic"].as_str().unwrap_or_default().to_string();
                        let payload = v.get("payload").cloned().unwrap_or(Json::Null);
                        let _ = state.inbound.send(Inbound { topic, payload }).await;
                    }
                    _ => tracing::error!("Received invalid message from WebSocket: {text}"),
                },
                Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                Some(Ok(_)) => {}
            },
        }
    }
}

// --- MQTT -------------------------------------------------------------------------------------

fn mqtt_options(s: &MqttSettings) -> Result<MqttOptions> {
    let (scheme, rest) = s.server.split_once("://").unwrap_or(("mqtt", s.server.as_str()));
    if scheme != "mqtt" && scheme != "tcp" {
        bail!("MQTT scheme '{scheme}' is not supported by the PoC (use mqtt://)");
    }
    let (host, port) = match rest.rsplit_once(':') {
        Some((h, p)) => (h.to_string(), p.trim_end_matches('/').parse().context("invalid MQTT port")?),
        None => (rest.trim_end_matches('/').to_string(), 1883),
    };
    let client_id = s.client_id.clone().unwrap_or_else(|| format!("zigbee2mqtt_rs_{:x}", rand::random::<u32>()));
    let mut o = MqttOptions::new(client_id, host, port);
    o.set_keep_alive(Duration::from_secs(60));
    o.set_max_packet_size(10 * 1024 * 1024, 10 * 1024 * 1024);
    if let (Some(u), Some(p)) = (&s.user, &s.password) {
        o.set_credentials(u, p);
    }
    o.set_last_will(LastWill::new(format!("{}/bridge/state", s.base_topic), json!({"state": "offline"}).to_string(), QoS::AtLeastOnce, true));
    Ok(o)
}

pub async fn run_mqtt(settings: MqttSettings, bus: Arc<Bus>, inbound: mpsc::Sender<Inbound>) -> Result<()> {
    let base = settings.base_topic.clone();
    let (client, mut eventloop) = AsyncClient::new(mqtt_options(&settings)?, 256);

    // bus -> broker
    let mut published = bus.subscribe();
    let publisher = client.clone();
    let base_out = base.clone();
    tokio::spawn(async move {
        loop {
            match published.recv().await {
                Ok(p) => {
                    let topic = format!("{base_out}/{}", p.topic);
                    if let Err(e) = publisher.publish(topic, qos(p.qos), p.retain, p.payload).await {
                        tracing::debug!("MQTT publish failed: {e}");
                    }
                }
                Err(broadcast::error::RecvError::Lagged(n)) => tracing::warn!("MQTT publisher lagged, {n} messages dropped"),
                Err(broadcast::error::RecvError::Closed) => break,
            }
        }
    });

    let prefix = format!("{base}/");
    loop {
        match eventloop.poll().await {
            Ok(Event::Incoming(Packet::ConnAck(_))) => {
                tracing::info!("Connected to MQTT server {}", settings.server);
                // try_* : awaiting here would block the event loop that drains the request queue
                client.try_subscribe(format!("{base}/#"), QoS::AtMostOnce)?;
                // make sure the broker has our retained state after (re)connects
                for (topic, payload, q) in bus.retained_with_qos() {
                    if let Err(e) = client.try_publish(format!("{base}/{topic}"), qos(q), true, payload) {
                        tracing::warn!("Failed to publish retained {topic}: {e}");
                    }
                }
            }
            Ok(Event::Incoming(Packet::Publish(p))) => {
                let Some(topic) = p.topic.strip_prefix(&prefix) else { continue };
                let is_request = topic.starts_with("bridge/request/")
                    || topic.ends_with("/set")
                    || topic.ends_with("/get")
                    || topic.contains("/set/")
                    || topic.contains("/get/");
                if is_request {
                    let payload = parse_payload(&String::from_utf8_lossy(&p.payload));
                    let _ = inbound.send(Inbound { topic: topic.to_string(), payload }).await;
                }
            }
            Ok(_) => {}
            Err(e) => {
                tracing::error!("MQTT error: {e}, reconnecting in 5s");
                tokio::time::sleep(Duration::from_secs(5)).await;
            }
        }
    }
}

fn qos(q: u8) -> QoS {
    if q >= 1 { QoS::AtLeastOnce } else { QoS::AtMostOnce }
}

// --- logging ------------------------------------------------------------------------------------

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
    fn on_event(&self, event: &tracing::Event<'_>, _ctx: tracing_subscriber::layer::Context<'_, S>) {
        let level = *event.metadata().level();
        if level > tracing::Level::INFO || !event.metadata().target().starts_with("zigbee2mqtt_rs") {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mqtt_server_url() {
        let s = MqttSettings { server: "mqtt://broker.local:1884".into(), ..Default::default() };
        let o = mqtt_options(&s).unwrap();
        assert_eq!(o.broker_address(), ("broker.local".to_string(), 1884));
        let s = MqttSettings { server: "mqtts://broker".into(), ..Default::default() };
        assert!(mqtt_options(&s).is_err());
    }
}
