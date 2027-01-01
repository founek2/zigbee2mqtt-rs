//! The frontend's HTTP connections: accepted here rather than by `axum::serve`, which runs hyper
//! without a timer, so a connection that never sends a request would be kept for ever.

use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use hyper::server::conn::http1;
use hyper_util::rt::{TokioIo, TokioTimer};
use hyper_util::service::TowerToHyperService;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Semaphore;

use model::tasks::Tasks;

/// How long a connection may take to send the headers of a request, idle keep-alive time
/// included (Node's `server.headersTimeout`, which zigbee2mqtt's frontend runs with).
const HEADER_READ_TIMEOUT: Duration = Duration::from_secs(60);
/// The most connections open at once, WebSocket sessions included; more are closed at once.
const MAX_CONNECTIONS: usize = 256;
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
        let (app, conn_stop) = (app.clone(), stop.clone());
        stop.spawn_to_end(async move {
            connection(stream, app, conn_stop).await;
            drop(permit);
        });
    }
}

async fn connection(stream: TcpStream, app: Router, stop: Tasks) {
    let conn = http1::Builder::new()
        .timer(TokioTimer::new())
        .header_read_timeout(HEADER_READ_TIMEOUT)
        .serve_connection(TokioIo::new(stream), TowerToHyperService::new(app))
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
    use axum::routing::get;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::time::Instant;

    use super::*;

    async fn server() -> (std::net::SocketAddr, Tasks) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let app = Router::new().route("/", get(|| async { "ok" }));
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
}
