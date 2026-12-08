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

use super::parse_payload;
use crate::bus::{Bus, Inbound, Scope};
use crate::config::FrontendSettings;
use crate::z2m::Bridge;

#[derive(Clone)]
struct WsState {
    bus: Arc<Bus>,
    bridge: Arc<Bridge>,
    inbound: mpsc::Sender<Inbound>,
    auth_token: Option<String>,
}

pub async fn serve_frontend(
    settings: FrontendSettings,
    bus: Arc<Bus>,
    bridge: Arc<Bridge>,
    inbound: mpsc::Sender<Inbound>,
) -> Result<()> {
    let state = WsState {
        bus,
        bridge,
        inbound,
        auth_token: settings.auth_token.clone(),
    };
    let base = settings.base_url.trim_end_matches('/').to_string();
    let api = Router::new()
        .route("/api", get(ws_handler))
        .with_state(state);
    let mut app = Router::new();
    // without `package_dir`, the web UI fetched by scripts/fetch-assets.sh is used when present
    let package_dir = settings.package_dir.clone().or_else(|| {
        let default = std::path::PathBuf::from("assets/frontend");
        default.join("index.html").exists().then_some(default)
    });
    if let Some(dir) = &package_dir {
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
    axum::serve(listener, app).await?;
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
    let (mut sink, mut stream) = socket.split();
    // subscribe before the initial dump so nothing published in between is lost
    let mut updates = state.bus.subscribe();
    let mut initial: Vec<String> = state
        .bus
        .retained()
        .into_iter()
        .map(|(topic, payload)| {
            json!({"topic": topic, "payload": parse_payload(&payload)}).to_string()
        })
        .collect();
    initial.extend(
        state
            .bridge
            .all_states()
            .into_iter()
            .map(|(topic, payload)| json!({"topic": topic, "payload": payload}).to_string()),
    );
    for m in initial {
        if sink.send(Message::Text(m.into())).await.is_err() {
            return;
        }
    }
    loop {
        tokio::select! {
            update = updates.recv() => match update {
                Ok(p) if !matches!(p.scope, Scope::All | Scope::Frontend) => {}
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
