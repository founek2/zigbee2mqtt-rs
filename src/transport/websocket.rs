//! The frontend: static files and the WebSocket API at `<base_url>/api`.

use std::sync::Arc;

use anyhow::{Context, Result};
use axum::Router;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Query, State};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use futures::{SinkExt, StreamExt};
use serde_json::{Value as Json, json};
use tokio::sync::{broadcast, mpsc};

use crate::bus::{Body, Bus, Inbound, Scope};
use crate::config::FrontendSettings;
use crate::tasks::Tasks;
use crate::z2m::Bridge;
use protocol::js::stable_stringify;

#[derive(Clone)]
struct WsState {
    bus: Arc<Bus>,
    bridge: Arc<Bridge>,
    inbound: mpsc::Sender<Inbound>,
    auth_token: Option<String>,
    /// Cancelled at shutdown; also tracks the sessions
    stop: Tasks,
}

/// Serves the frontend until `stop` is cancelled; then every client gets `bridge/state`
/// offline and is closed (zigbee2mqtt frontend `stop`).
pub async fn serve_frontend(
    settings: FrontendSettings,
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
        stop: stop.clone(),
    };
    let base = settings.base_url.trim_end_matches('/').to_string();
    let api = Router::new()
        .route("/api", get(ws_handler))
        .with_state(state);
    let mut app = Router::new();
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
    axum::serve(listener, app)
        .with_graceful_shutdown(async move { stop.cancelled().await })
        .await?;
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
) -> Response {
    let authorized = state
        .auth_token
        .as_deref()
        .is_none_or(|t| q.token.as_deref() == Some(t));
    ws.on_upgrade(move |socket| async move {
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
    loop {
        tokio::select! {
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
                Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                Some(Ok(_)) => {}
            },
        }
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

/// A published message as zigbee2mqtt's frontend sends it, `stringify({topic, payload})` (so
/// `{"payload":..,"topic":..}`): a JSON payload with its keys sorted (`parseJSON(payload,
/// payload)`), anything else as a string. A payload published sorted is embedded without
/// parsing it again.
pub(crate) fn frame(topic: &str, payload: &Body) -> String {
    let topic = Json::from(topic);
    if payload.is_json() {
        format!(r#"{{"payload":{},"topic":{topic}}}"#, payload.sorted())
    } else {
        let text = Json::from(payload.as_str());
        format!(r#"{{"payload":{text},"topic":{topic}}}"#)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::transport::parse_payload;

    /// zigbee2mqtt's frontend message: `stringify({topic, payload: parseJSON(payload,
    /// payload)})`.
    pub(crate) fn reference_frame(topic: &str, payload: &str) -> String {
        stable_stringify(&json!({"topic": topic, "payload": parse_payload(payload)}))
    }

    #[test]
    fn frames_embed_the_payload_byte_for_byte() {
        let payloads = [
            r#"{"state":"ON","brightness":254,"color":{"x":0.3127,"y":0.329},"linkquality":96}"#,
            r#"{"temperature":21.37,"humidity":48.1,"battery":100,"voltage":3005}"#,
            r#"{"message":"z2m: \"quoted\" \\ back\nslash","level":"info"}"#,
            r#"{"type":"device_joined","data":{"friendly_name":"Kuchyň ☀","ieee_address":"0x00124b0022334455"}}"#,
            r#"{"data":{},"status":"error","error":"Device 'x' does not exist","transaction":"a1"}"#,
            r#"[{"id":1,"members":[],"scenes":[]}]"#,
            r#"{"state":"online"}"#,
            r#"{"value":-1.5e-7,"big":18446744073709551615,"neg":-9007199254740993}"#,
            "online",
            "",
            "ON",
            "21.5",
            "true",
            "null",
            r#""quoted""#,
            "not {json",
        ];
        for payload in payloads {
            // published sorted or as it is (`JSON.stringify` topics): the frontend sorts both
            for body in [Body::new(payload.into()), Body::verbatim(payload.into())] {
                assert_eq!(
                    frame("dev/a\"b", &body),
                    reference_frame("dev/a\"b", payload),
                    "{payload}"
                );
            }
        }
    }
}
