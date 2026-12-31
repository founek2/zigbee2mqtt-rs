//! systemd's `sd_notify` protocol, like zigbee2mqtt's `util/sd-notify.ts`: `READY=1` once
//! started, `STOPPING=1` when stopping, and `WATCHDOG=1` twice per `WATCHDOG_USEC` when the unit
//! has `WatchdogSec=`. Nothing happens without `NOTIFY_SOCKET` (a unit without `Type=notify`, or
//! no systemd), and a failure is only logged: the program doesn't need systemd to work.
//!
//! <https://www.freedesktop.org/software/systemd/man/latest/sd_notify.html>

use std::convert::Infallible;
use std::os::unix::net::{SocketAddr, UnixDatagram};
use std::time::Duration;

use protocol::js;
use serde_json::Value as Json;

/// The connection to the service manager.
pub struct SdNotify {
    socket: UnixDatagram,
    addr: SocketAddr,
    /// How often to send `WATCHDOG=1`: half of `WATCHDOG_USEC`, as zigbee2mqtt does.
    watchdog: Option<Duration>,
}

impl SdNotify {
    /// From `NOTIFY_SOCKET`, `WATCHDOG_USEC` and `WATCHDOG_PID`; `None` without `NOTIFY_SOCKET`
    /// or when the socket can't be used (logged, like zigbee2mqtt).
    pub fn from_env() -> Option<Self> {
        let var = |name| std::env::var(name).ok();
        let socket = var("NOTIFY_SOCKET").filter(|s| !s.is_empty())?;
        let watchdog = watchdog_interval(
            var("WATCHDOG_USEC").as_deref(),
            var("WATCHDOG_PID").as_deref(),
            std::process::id(),
        );
        match Self::connect(&socket, watchdog) {
            Ok(notify) => Some(notify),
            Err(e) => {
                tracing::error!("Could not init sd_notify: {e}");
                None
            }
        }
    }

    fn connect(socket: &str, watchdog: Option<Duration>) -> std::io::Result<Self> {
        let addr = socket_addr(socket)?;
        let socket = UnixDatagram::unbound()?;
        // a full queue of the service manager must never block the (single) runtime thread
        socket.set_nonblocking(true)?;
        Ok(Self {
            socket,
            addr,
            watchdog,
        })
    }

    /// `READY=1`: started (zigbee2mqtt sends it after `Zigbee2MQTT started!`).
    pub fn ready(&self) {
        self.send("READY=1");
    }

    /// `STOPPING=1`: the program is about to stop.
    pub fn stopping(&self) {
        self.send("STOPPING=1");
    }

    fn send(&self, message: &str) {
        if let Err(e) = self.socket.send_to_addr(message.as_bytes(), &self.addr) {
            tracing::warn!("Failed to send \"{message}\" to systemd: {e}");
        }
    }

    /// Sends `WATCHDOG=1` every `period` until dropped.
    async fn watchdog(&self, period: Duration) -> Infallible {
        let mut interval = tokio::time::interval_at(tokio::time::Instant::now() + period, period);
        loop {
            interval.tick().await;
            self.send("WATCHDOG=1");
        }
    }
}

/// Feeds the watchdog of `notify`, if it has one, until dropped: a future that never ends, to
/// race with the work that should be watched.
pub async fn feed_watchdog(notify: Option<&SdNotify>) -> Infallible {
    match notify.and_then(|notify| Some((notify, notify.watchdog?))) {
        Some((notify, period)) => notify.watchdog(period).await,
        None => std::future::pending().await,
    }
}

/// A path, or `@name` for an abstract socket (Linux).
fn socket_addr(socket: &str) -> std::io::Result<SocketAddr> {
    #[cfg(target_os = "linux")]
    if let Some(name) = socket.strip_prefix('@') {
        use std::os::linux::net::SocketAddrExt;
        return SocketAddr::from_abstract_name(name);
    }
    SocketAddr::from_pathname(socket)
}

/// Half of `WATCHDOG_USEC`, read with JavaScript's `parseInt` like zigbee2mqtt; an invalid value
/// is logged and ignored. A `WATCHDOG_PID` of another process means the watchdog isn't ours
/// (`sd_watchdog_enabled`).
fn watchdog_interval(usec: Option<&str>, pid: Option<&str>, own_pid: u32) -> Option<Duration> {
    let usec = usec?;
    if pid.is_some_and(|pid| pid.parse::<u32>().ok() != Some(own_pid)) {
        return None;
    }
    // `Math.max(0, parseInt(..))`: NaN stays NaN
    let parsed = js::parse_int(&Json::String(usec.to_owned()));
    let parsed = if parsed.is_nan() {
        parsed
    } else {
        parsed.max(0.0)
    };
    if parsed > 0.0 && parsed.is_finite() {
        // zigbee2mqtt's `setInterval(.., wdUSec / 1000 / 2)`
        return Some(js::timer_delay(parsed / 1000.0 / 2.0));
    }
    tracing::warn!("WATCHDOG_USEC invalid: \"{usec}\", parsed to \"{parsed}\"");
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A socket in the temporary directory, removed when the guard is dropped.
    struct Listener(std::path::PathBuf);

    impl Drop for Listener {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    fn listener(test: &str) -> (Listener, UnixDatagram, String) {
        let path =
            std::env::temp_dir().join(format!("zigbee2mqtt-rs-{test}-{}", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let socket = UnixDatagram::bind(&path).unwrap();
        let name = path.to_str().unwrap().to_owned();
        (Listener(path), socket, name)
    }

    fn received(socket: &UnixDatagram) -> String {
        let mut buf = [0; 64];
        let n = socket.recv(&mut buf).unwrap();
        String::from_utf8(buf[..n].to_vec()).unwrap()
    }

    #[test]
    fn ready_and_stopping_reach_the_socket() {
        let (_guard, socket, path) = listener("notify");
        let notify = SdNotify::connect(&path, None).unwrap();
        notify.ready();
        notify.stopping();
        assert_eq!(received(&socket), "READY=1");
        assert_eq!(received(&socket), "STOPPING=1");
    }

    #[test]
    fn a_missing_socket_is_only_logged() {
        let notify = SdNotify::connect("/nonexistent/notify", None).unwrap();
        notify.ready();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn an_abstract_socket_is_named_with_at() {
        use std::os::linux::net::SocketAddrExt;
        let name = format!("zigbee2mqtt-rs-test-{}", std::process::id());
        let socket =
            UnixDatagram::bind_addr(&SocketAddr::from_abstract_name(&name).unwrap()).unwrap();
        SdNotify::connect(&format!("@{name}"), None)
            .unwrap()
            .ready();
        assert_eq!(received(&socket), "READY=1");
    }

    #[test]
    fn the_watchdog_is_fed_twice_per_timeout() {
        // zigbee2mqtt: `setInterval(.., wdUSec / 1000 / 2)`
        let half = |usec| watchdog_interval(Some(usec), None, 1);
        assert_eq!(half("20000000"), Some(Duration::from_secs(10)));
        assert_eq!(half("3000000abc"), Some(Duration::from_millis(1500)));
        assert_eq!(half("0"), None);
        assert_eq!(half("-5"), None);
        assert_eq!(half("abc"), None);
        assert_eq!(watchdog_interval(None, None, 1), None);
        // beyond setInterval's bound, which used to panic in `Duration::from_secs_f64`
        let digits = "9".repeat(300);
        assert_eq!(half(&digits), Some(Duration::from_millis(2_147_483_647)));
        // another process's watchdog
        assert_eq!(watchdog_interval(Some("2000000"), Some("7"), 1), None);
        assert_eq!(
            watchdog_interval(Some("2000000"), Some("1"), 1),
            Some(Duration::from_secs(1))
        );
    }

    #[tokio::test(start_paused = true)]
    async fn the_watchdog_pings_on_its_interval() {
        let (_guard, socket, path) = listener("watchdog");
        socket.set_nonblocking(true).unwrap();
        let notify = SdNotify::connect(&path, Some(Duration::from_secs(10))).unwrap();
        let start = tokio::time::Instant::now();
        let pings = tokio::time::timeout(Duration::from_secs(25), feed_watchdog(Some(&notify)));
        assert!(pings.await.is_err(), "runs until dropped");
        assert_eq!(start.elapsed(), Duration::from_secs(25));
        assert_eq!(received(&socket), "WATCHDOG=1");
        assert_eq!(received(&socket), "WATCHDOG=1");
        assert!(socket.recv(&mut [0; 16]).is_err(), "two pings in 25 s");
    }
}
