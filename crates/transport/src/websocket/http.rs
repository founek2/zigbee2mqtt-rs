//! The frontend's HTTP connections: accepted here rather than by `axum::serve`, which runs hyper
//! without a timer, so a connection that never sends a request would be kept for ever.

use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use hyper::body::Incoming;
use hyper::server::conn::http1;
use hyper::service::{Service, service_fn};
use hyper_util::rt::{TokioIo, TokioTimer};
use hyper_util::service::TowerToHyperService;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

use model::tasks::Tasks;

/// How long a connection may take to send the headers of a request, idle keep-alive time
/// included (Node's `server.headersTimeout`, which zigbee2mqtt's frontend runs with).
const HEADER_READ_TIMEOUT: Duration = Duration::from_secs(60);
/// The most connections open at once, WebSocket sessions included; more are closed at once.
const MAX_CONNECTIONS: usize = 256;
/// A connection's place among the [`MAX_CONNECTIONS`], in the extensions of each of its requests.
/// hyper's connection ends when it hands the socket over to a WebSocket session, so the session
/// keeps a clone (`ws_handler`): the place is free when both have ended.
#[derive(Clone)]
pub(super) struct Slot(
    #[expect(dead_code, reason = "held for its drop, never read")] Arc<OwnedSemaphorePermit>,
);

/// The pause after a failed accept (no file descriptor left, ..), as `axum::serve` makes.
const ACCEPT_RETRY: Duration = Duration::from_secs(1);

/// Serves `app` on `listener` until `stop` is cancelled; then each connection ends after the
/// request it serves.
pub(super) async fn serve(listener: TcpListener, app: Router, stop: Tasks) {
    let open = Arc::new(Semaphore::new(MAX_CONNECTIONS));
    loop {
        let accepted = tokio::select! {
            () = stop.cancelled() => return,
            accepted = listener.accept() => accepted,
        };
        let stream = match accepted {
            Ok((stream, _)) => stream,
            Err(e) => {
                tracing::error!("Frontend failed to accept a connection: {e}");
                tokio::time::sleep(ACCEPT_RETRY).await;
                continue;
            }
        };
        let Ok(permit) = open.clone().try_acquire_owned() else {
            tracing::warn!("Frontend has {MAX_CONNECTIONS} connections open, closing a new one");
            continue;
        };
        let slot = Slot(Arc::new(permit));
        let (app, conn_stop) = (app.clone(), stop.clone());
        stop.spawn_to_end(connection(stream, app, slot, conn_stop));
    }
}

async fn connection(stream: TcpStream, app: Router, slot: Slot, stop: Tasks) {
    let app = TowerToHyperService::new(app);
    let service = service_fn(move |mut request: hyper::Request<Incoming>| {
        request.extensions_mut().insert(slot.clone());
        app.call(request)
    });
    let conn = http1::Builder::new()
        .timer(TokioTimer::new())
        .header_read_timeout(HEADER_READ_TIMEOUT)
        .serve_connection(TokioIo::new(stream), service)
        .with_upgrades();
    tokio::pin!(conn);
    let result = tokio::select! {
        result = conn.as_mut() => result,
        () = stop.cancelled() => {
            conn.as_mut().graceful_shutdown();
            conn.await
        }
    };
    if let Err(e) = result {
        tracing::debug!("Frontend connection ended: {e}");
    }
}

#[cfg(test)]
mod tests {
    use axum::extract::Extension;
    use axum::extract::ws::WebSocketUpgrade;
    use axum::response::Response;
    use axum::routing::get;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::time::Instant;

    use super::*;

    /// `ws_handler`'s part: the session keeps the connection's slot until it ends.
    async fn session(ws: WebSocketUpgrade, Extension(slot): Extension<Slot>) -> Response {
        ws.on_upgrade(move |mut socket| async move {
            let _slot = slot;
            while let Some(Ok(_)) = socket.recv().await {}
        })
    }

    async fn server() -> (std::net::SocketAddr, Tasks) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let app = Router::new()
            .route("/", get(|| async { "ok" }))
            .route("/ws", get(session));
        let stop = Tasks::new();
        stop.spawn(serve(listener, app, stop.clone()));
        (addr, stop)
    }

    /// Node's `headersTimeout`: a connection that sends nothing is closed after 60 s.
    #[tokio::test(start_paused = true)]
    async fn a_silent_connection_is_closed() {
        let (addr, stop) = server().await;
        let mut client = TcpStream::connect(addr).await.unwrap();
        let start = Instant::now();
        let mut buf = [0; 64];
        let read = client.read(&mut buf).await;
        assert!(matches!(read, Ok(0) | Err(_)), "closed: {read:?}");
        assert!(
            start.elapsed() >= HEADER_READ_TIMEOUT,
            "{:?}",
            start.elapsed()
        );

        // a request is still answered
        let mut client = TcpStream::connect(addr).await.unwrap();
        client
            .write_all(b"GET / HTTP/1.1\r\nhost: x\r\nconnection: close\r\n\r\n")
            .await
            .unwrap();
        let mut response = String::new();
        client.read_to_string(&mut response).await.unwrap();
        assert!(response.starts_with("HTTP/1.1 200"), "{response}");
        assert!(response.ends_with("ok"), "{response}");
        stop.stop("frontend connections", Duration::from_secs(5))
            .await;
    }

    /// Beyond [`MAX_CONNECTIONS`] a new connection is closed right away.
    #[tokio::test(start_paused = true)]
    async fn connections_are_capped() {
        let (addr, stop) = server().await;
        let mut open = Vec::new();
        for _ in 0..MAX_CONNECTIONS {
            open.push(TcpStream::connect(addr).await.unwrap());
        }
        let mut extra = TcpStream::connect(addr).await.unwrap();
        let start = Instant::now();
        let mut buf = [0; 8];
        let read = extra.read(&mut buf).await;
        assert!(matches!(read, Ok(0) | Err(_)), "closed: {read:?}");
        assert!(
            start.elapsed() < HEADER_READ_TIMEOUT,
            "{:?}",
            start.elapsed()
        );
        drop(open);
        stop.stop("frontend connections", Duration::from_secs(5))
            .await;
    }

    /// A WebSocket session holding its connection's place; `None` when the server closed it.
    async fn upgrade(addr: std::net::SocketAddr) -> Option<TcpStream> {
        let mut client = TcpStream::connect(addr).await.unwrap();
        client
            .write_all(
                b"GET /ws HTTP/1.1\r\nhost: x\r\nconnection: upgrade\r\nupgrade: websocket\r\n\
                  sec-websocket-version: 13\r\nsec-websocket-key: dGhlIHNhbXBsZSBub25jZQ==\r\n\r\n",
            )
            .await
            .ok()?;
        let mut head = Vec::new();
        let mut byte = [0; 1];
        while !head.ends_with(b"\r\n\r\n") {
            if client.read(&mut byte).await.ok()? == 0 {
                return None;
            }
            head.push(byte[0]);
        }
        assert!(
            head.starts_with(b"HTTP/1.1 101"),
            "{}",
            String::from_utf8_lossy(&head)
        );
        Some(client)
    }

    /// WebSocket sessions count among the [`MAX_CONNECTIONS`] until they end: hyper's connection
    /// is over once it hands the socket to the session.
    #[tokio::test(start_paused = true)]
    async fn websocket_sessions_are_capped() {
        let (addr, stop) = server().await;
        let mut sessions = Vec::new();
        for _ in 0..MAX_CONNECTIONS {
            sessions.push(upgrade(addr).await.expect("a session"));
        }
        let start = Instant::now();
        assert!(upgrade(addr).await.is_none(), "one session too many");
        assert!(
            start.elapsed() < HEADER_READ_TIMEOUT,
            "{:?}",
            start.elapsed()
        );

        // a session that ends gives its place back
        drop(sessions.pop());
        tokio::time::sleep(Duration::from_millis(10)).await;
        sessions.push(upgrade(addr).await.expect("the freed place"));
        drop(sessions);
        stop.stop("frontend connections", Duration::from_secs(5))
            .await;
    }
}
