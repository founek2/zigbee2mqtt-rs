//! The frontend: static files and the WebSocket API at `<base_url>/api`.

use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use axum::Router;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Extension, Query, State};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use futures::{SinkExt, StreamExt};
use serde_json::{Value as Json, json};
use tokio::sync::{broadcast, mpsc};

use api::Bridge;
use api::bus::{Bus, Inbound, Scope, frame};
use app::config::FrontendSettings;
use model::tasks::Tasks;
use protocol::js::stable_stringify;

mod http;

#[derive(Clone)]
struct WsState {
    bus: Arc<Bus>,
    bridge: Arc<Bridge>,
    inbound: mpsc::Sender<Inbound>,
    auth_token: Option<String>,
    /// Between pings to a client (`frontend.websocket_ping_interval`); `None` for no pings
    ping_interval: Option<Duration>,
    /// Cancelled at shutdown; also tracks the sessions
    stop: Tasks,
}

/// Serves the frontend until `stop` is cancelled; then every client gets `bridge/state`
/// offline and is closed (zigbee2mqtt frontend `stop`). `device_icons/` is served from the
/// data directory's (icons saved by `device/options`).
pub async fn serve_frontend(
    settings: FrontendSettings,
    data_dir: &std::path::Path,
    bus: Arc<Bus>,
    bridge: Arc<Bridge>,
    inbound: mpsc::Sender<Inbound>,
    stop: Tasks,
) -> Result<()> {
    let state = WsState {
        bus,
        bridge,
        inbound,
        auth_token: settings.auth_token.clone(),
        ping_interval: ping_interval(settings.websocket_ping_interval),
        stop: stop.clone(),
    };
    let base = base_path(&settings.base_url);
    let api = Router::new()
        .route("/api", get(ws_handler))
        .with_state(state);
    let icons = tower_http::services::ServeDir::new(data_dir.join("device_icons"));
    let mut app = Router::new().nest_service("/device_icons", icons);
    if let Some(dir) = &settings.package_dir {
        let index = dir.join("index.html");
        let files = tower_http::services::ServeDir::new(dir)
            .fallback(tower_http::services::ServeFile::new(index));
        app = app.fallback_service(files);
    }
    let app = if base.is_empty() {
        app.merge(api)
    } else {
        Router::new().nest(&base, app.merge(api))
    };
    let host = settings.host.clone().unwrap_or_else(|| "0.0.0.0".into());
    let listener = tokio::net::TcpListener::bind((host.as_str(), settings.port))
        .await
        .with_context(|| format!("binding frontend to {host}:{}", settings.port))?;
    tracing::info!(
        "Started frontend on {host}:{} (WebSocket at {base}/api)",
        settings.port
    );
    http::serve(listener, app, stop).await;
    Ok(())
}

#[derive(serde::Deserialize)]
struct WsQuery {
    token: Option<String>,
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    Query(q): Query<WsQuery>,
    State(state): State<WsState>,
    Extension(slot): Extension<http::Slot>,
) -> Response {
    let authorized = state
        .auth_token
        .as_deref()
        .is_none_or(|t| q.token.as_deref() == Some(t));
    ws.on_upgrade(move |socket| async move {
        // the session counts among the connections until it ends
        let _slot = slot;
        if authorized {
            ws_session(socket, state).await;
        } else {
            let mut socket = socket;
            let _ = socket
                .send(Message::Close(Some(axum::extract::ws::CloseFrame {
                    code: 4401,
                    reason: "Unauthorized".into(),
                })))
                .await;
        }
    })
    .into_response()
}

async fn ws_session(socket: WebSocket, state: WsState) {
    let _tracked = state.stop.track();
    let (mut sink, mut stream) = socket.split();
    // subscribe before the initial dump so nothing published in between is lost
    let mut updates = state.bus.subscribe();
    for m in initial_frames(&state) {
        if sink.send(Message::Text(m.into())).await.is_err() {
            return;
        }
    }
    let mut pings = state.ping_interval.map(|every| {
        let mut pings = tokio::time::interval_at(tokio::time::Instant::now() + every, every);
        pings.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        pings
    });
    // answered the last ping (zigbee2mqtt `aliveClients`)
    let mut alive = true;
    loop {
        tokio::select! {
            () = next_ping(pings.as_mut()) => {
                // zigbee2mqtt `pingWebSocketClients`: no pong since the last ping ends the session
                if !alive {
                    tracing::debug!("WebSocket client didn't answer a ping, closing it");
                    break;
                }
                alive = false;
                if sink.send(Message::Ping(Default::default())).await.is_err() {
                    break;
                }
            }
            () = state.stop.cancelled() => {
                let offline = json!({"topic": "bridge/state", "payload": {"state": "offline"}});
                let _ = sink.send(Message::Text(stable_stringify(&offline).into())).await;
                let _ = sink.send(Message::Close(None)).await;
                break;
            }
            update = updates.recv() => match update {
                Ok(p) if !matches!(p.scope, Scope::All | Scope::Frontend) => {}
                Ok(p) => {
                    let text = frame(&p.topic, &p.payload);
                    if sink.send(Message::Text(text.into())).await.is_err() {
                        break;
                    }
                }
                Err(broadcast::error::RecvError::Lagged(n)) => {
                    // the bridge topics and device states are retained: sent again, the client
                    // ends up consistent
                    tracing::warn!("WebSocket client lagged, {n} messages dropped, sending the retained state again");
                    for m in initial_frames(&state) {
                        if sink.send(Message::Text(m.into())).await.is_err() {
                            return;
                        }
                    }
                }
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
                Some(Ok(Message::Pong(_))) => alive = true,
                Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                Some(Ok(_)) => {}
            },
        }
    }
}

/// `frontend.websocket_ping_interval` (seconds) as the time between pings; `0` (or less)
/// disables them, as in zigbee2mqtt.
fn ping_interval(seconds: f64) -> Option<Duration> {
    (seconds > 0.0)
        .then(|| Duration::try_from_secs_f64(seconds).ok())
        .flatten()
}

/// The next ping of a session, never when it has no pings.
async fn next_ping(pings: Option<&mut tokio::time::Interval>) {
    match pings {
        Some(pings) => {
            pings.tick().await;
        }
        None => std::future::pending().await,
    }
}

/// What a client gets when it connects (zigbee2mqtt frontend `onWebSocketConnection`): the
/// retained messages, then every device state.
fn initial_frames(state: &WsState) -> Vec<String> {
    let retained = state.bus.retained();
    let mut frames: Vec<String> = (retained.iter())
        .map(|p| frame(&p.topic, &p.payload))
        .collect();
    frames.extend(
        (state.bridge.all_states().into_iter())
            .map(|(topic, payload)| stable_stringify(&json!({"topic": topic, "payload": payload}))),
    );
    frames
}

/// The path everything is nested under: `base_url` without its trailing `/`, empty for `/`.
/// The settings refuse a `base_url` without its leading `/` (zigbee2mqtt's schema); one that
/// gets here all the same gets it, so axum's `Router::nest` doesn't panic.
fn base_path(base_url: &str) -> String {
    match base_url.trim_end_matches('/') {
        "" => String::new(),
        base if base.starts_with('/') => base.to_owned(),
        base => format!("/{base}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ping_interval_of_zero_or_less_disables_pings() {
        assert_eq!(ping_interval(30.0), Some(Duration::from_secs(30)));
        assert_eq!(ping_interval(0.5), Some(Duration::from_millis(500)));
        assert_eq!(ping_interval(0.0), None);
        assert_eq!(ping_interval(-1.0), None);
    }

    #[test]
    fn the_base_path_always_starts_with_a_slash() {
        assert_eq!(base_path("/"), "");
        assert_eq!(base_path("/zigbee2mqtt/"), "/zigbee2mqtt");
        // refused by the settings; nesting under it mustn't panic
        assert_eq!(base_path("x"), "/x");
        let _ =
            Router::<()>::new().nest(&base_path("x"), Router::new().route("/", get(|| async {})));
    }
}
