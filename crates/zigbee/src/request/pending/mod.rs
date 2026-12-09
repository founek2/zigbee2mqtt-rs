//! herdsman's pending requests (`RequestQueue`, `Request`): a request to a sleeping device (one
//! with `pendingRequestTimeout`, from its check-in interval) that fails is kept per endpoint and
//! sent again when the device is heard from, until it expires. A newer request replaces or trims
//! the queued ones it makes stale (`filter`, by send policy).

mod send;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::sync::Arc;

use anyhow::anyhow;
use tokio::sync::oneshot;

use super::{ZclReply, ZclRequest};
use model::database::DeviceRecord;
use protocol::types::Ieee;
use protocol::zcl::{self, SendPolicy, cmd};

/// genPollCtrl
pub(crate) const POLL_CTRL: u16 = 0x0020;

/// herdsman's expiry for a device with genPollCtrl whose check-in interval isn't known: a day.
const POLL_CTRL_TIMEOUT_MS: i64 = 86_400_000;

/// What a request ends with, for everyone waiting for it.
type Outcome = Result<Option<ZclReply>, SharedError>;

type Waiter = oneshot::Sender<Outcome>;

/// An error handed to every caller of one request, with its text and causes as they were.
#[derive(Debug, Clone)]
struct SharedError(Arc<anyhow::Error>);

impl SharedError {
    fn new(e: anyhow::Error) -> Self {
        Self(Arc::new(e))
    }
}

impl fmt::Display for SharedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&*self.0, f)
    }
}

impl Error for SharedError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.0.source()
    }
}

/// How a new request goes out (herdsman `endpoint.sendRequest`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Dispatch {
    /// `immediate`, or a device without a timeout: sent, its failure is the caller's
    Send,
    /// `bulk`: waits for the device
    Queue,
    /// anything else: sent, and queued when that fails
    SendOrQueue,
}

/// A new request after `filter`: how it goes out and who else waits for it.
struct Admitted {
    dispatch: Dispatch,
    req: ZclRequest,
    policy: Option<SendPolicy>,
    expires: i64,
    /// Callers of the queued requests it replaced (herdsman `moveCallbacks`).
    inherited: Vec<Waiter>,
}

impl Admitted {
    /// Hands the result of sending it right away to the callers it took over too.
    fn settle(self, r: anyhow::Result<Option<ZclReply>>) -> anyhow::Result<Option<ZclReply>> {
        if self.inherited.is_empty() {
            return r;
        }
        let shared = r.map_err(SharedError::new);
        for w in self.inherited {
            let _ = w.send(shared.clone());
        }
        shared.map_err(anyhow::Error::new)
    }
}

/// A queued request (herdsman `Request`).
struct Entry {
    id: u64,
    req: ZclRequest,
    policy: Option<SendPolicy>,
    /// epoch ms
    expires: i64,
    waiters: Vec<Waiter>,
    last_error: SharedError,
}

impl Entry {
    /// Fails everyone waiting, with `error` or else the error of the last attempt.
    fn reject(&mut self, error: Option<SharedError>) {
        let error = error.unwrap_or_else(|| self.last_error.clone());
        for w in self.waiters.drain(..) {
            let _ = w.send(Err(error.clone()));
        }
    }
}

/// The queue of one endpoint (herdsman `endpoint.pendingRequests`).
#[derive(Default)]
struct EndpointQueue {
    entries: Vec<Entry>,
    /// herdsman `sendInProgress`
    flushing: bool,
}

/// The pending requests of all devices, with their expiry.
#[derive(Default)]
pub(crate) struct PendingRequests {
    /// herdsman `device.pendingRequestTimeout` (ms; none: 0)
    timeouts: HashMap<Ieee, i64>,
    queues: HashMap<(Ieee, u8), EndpointQueue>,
    next_id: u64,
}

impl PendingRequests {
    /// herdsman `Device.fromDatabaseEntry`: a day with genPollCtrl, the stored check-in interval
    /// when there is one.
    pub(crate) fn load<'a>(devices: impl IntoIterator<Item = &'a DeviceRecord>) -> Self {
        let timeouts = devices
            .into_iter()
            .filter_map(|d| {
                let timeout = match d.checkin_interval() {
                    Some(seconds) => millis(seconds),
                    None if d.has_input_cluster(POLL_CTRL) => POLL_CTRL_TIMEOUT_MS,
                    None => 0,
                };
                (timeout > 0).then_some((d.ieee_addr, timeout))
            })
            .collect();
        Self {
            timeouts,
            ..Self::default()
        }
    }

    pub(crate) fn timeout(&self, ieee: Ieee) -> i64 {
        self.timeouts.get(&ieee).copied().unwrap_or(0)
    }

    /// herdsman `resetPendingRequestTimeout`: `(checkinInterval ?? 0) * 1000`.
    pub(crate) fn reset_timeout(&mut self, ieee: Ieee, checkin_interval: Option<f64>) {
        match millis(checkin_interval.unwrap_or(0.0)) {
            0 => self.timeouts.remove(&ieee),
            timeout => self.timeouts.insert(ieee, timeout),
        };
    }

    /// herdsman `sendRequest` up to sending: the queued requests `req` makes stale are dropped or
    /// trimmed (unless it is `bulk`), and how it goes out is decided.
    fn admit(&mut self, ieee: Ieee, req: ZclRequest, now: i64) -> Admitted {
        let policy = req
            .send_policy
            .or_else(|| SendPolicy::default_for(req.command));
        let timeout = self.timeout(ieee);
        let mut inherited = vec![];
        if policy != Some(SendPolicy::Bulk)
            && let Some(q) = self.queues.get_mut(&(ieee, req.endpoint))
        {
            filter(q, &req, policy, &mut inherited);
        }
        let dispatch = match policy {
            Some(SendPolicy::Immediate) => Dispatch::Send,
            _ if timeout <= 0 => Dispatch::Send,
            Some(SendPolicy::Bulk) => Dispatch::Queue,
            _ => Dispatch::SendOrQueue,
        };
        Admitted {
            dispatch,
            req,
            policy,
            expires: now + timeout,
            inherited,
        }
    }

    /// herdsman `RequestQueue.queue`: keeps the request until it is sent or expires; `error` is
    /// why sending it failed.
    fn queue(
        &mut self,
        ieee: Ieee,
        admitted: Admitted,
        error: Option<anyhow::Error>,
    ) -> oneshot::Receiver<Outcome> {
        let (tx, rx) = oneshot::channel();
        let Admitted {
            req,
            policy,
            expires,
            mut inherited,
            ..
        } = admitted;
        inherited.push(tx);
        self.next_id += 1;
        let error = error.unwrap_or_else(|| anyhow!("Request rejected before first send"));
        let queue = self.queues.entry((ieee, req.endpoint)).or_default();
        queue.entries.push(Entry {
            id: self.next_id,
            req,
            policy,
            expires,
            waiters: inherited,
            last_error: SharedError::new(error),
        });
        rx
    }

    /// The number of requests waiting for an endpoint of the device.
    fn len(&self, ieee: Ieee, endpoint: u8) -> usize {
        self.queues
            .get(&(ieee, endpoint))
            .map_or(0, |q| q.entries.len())
    }

    /// herdsman `hasPendingRequests` of any endpoint of the device.
    pub(crate) fn has_pending(&self, ieee: Ieee) -> bool {
        self.queues
            .iter()
            .any(|((i, _), q)| *i == ieee && !q.entries.is_empty())
    }

    fn endpoints(&self, ieee: Ieee) -> Vec<u8> {
        let mut endpoints: Vec<u8> = (self.queues.keys())
            .filter(|(i, _)| *i == ieee)
            .map(|(_, ep)| *ep)
            .collect();
        endpoints.sort_unstable();
        endpoints
    }

    /// herdsman `RequestQueue.send` up to the sends: `None` when there is nothing to send or a
    /// send runs already (unless fast polling); expired requests are rejected with their last
    /// error. The IDs of the requests left to try.
    fn start_flush(
        &mut self,
        ieee: Ieee,
        endpoint: u8,
        fast_polling: bool,
        now: i64,
    ) -> Option<Vec<u64>> {
        let q = self.queues.get_mut(&(ieee, endpoint))?;
        if q.entries.is_empty() {
            return None;
        }
        if !fast_polling && q.flushing {
            tracing::debug!(
                "Request Queue ({ieee}/{endpoint}): sendPendingRequests already in progress"
            );
            return None;
        }
        q.flushing = true;
        q.entries.retain_mut(|e| {
            let expired = now > e.expires;
            if expired {
                tracing::debug!("Request Queue ({ieee}/{endpoint}): discard after timeout");
                e.reject(None);
            }
            !expired
        });
        Some(q.entries.iter().map(|e| e.id).collect())
    }

    /// The queued request `id`, unless it is gone or `bulk` outside fast polling.
    fn to_send(&self, ieee: Ieee, endpoint: u8, id: u64, fast_polling: bool) -> Option<ZclRequest> {
        let q = self.queues.get(&(ieee, endpoint))?;
        let e = q.entries.iter().find(|e| e.id == id)?;
        (fast_polling || e.policy != Some(SendPolicy::Bulk)).then(|| e.req.clone())
    }

    /// The result of sending the queued request `id`: a success answers its callers and drops
    /// it, a failure is kept as its last error.
    fn finish(
        &mut self,
        ieee: Ieee,
        endpoint: u8,
        id: u64,
        result: anyhow::Result<Option<ZclReply>>,
    ) {
        let Some(q) = self.queues.get_mut(&(ieee, endpoint)) else {
            return;
        };
        let Some(i) = q.entries.iter().position(|e| e.id == id) else {
            return;
        };
        match result {
            Ok(reply) => {
                for w in q.entries.remove(i).waiters {
                    let _ = w.send(Ok(reply.clone()));
                }
            }
            Err(e) => q.entries[i].last_error = SharedError::new(e),
        }
    }

    fn end_flush(&mut self, ieee: Ieee, endpoint: u8) {
        let key = (ieee, endpoint);
        if let Some(q) = self.queues.get_mut(&key) {
            q.flushing = false;
            if q.entries.is_empty() {
                self.queues.remove(&key);
            }
        }
    }

    /// Drops the device's timeout and its queued requests, which fail with their last error.
    pub(crate) fn forget(&mut self, ieee: Ieee) {
        self.timeouts.remove(&ieee);
        self.queues.retain(|(i, _), q| {
            if *i == ieee {
                q.entries.iter_mut().for_each(|e| e.reject(None));
            }
            *i != ieee
        });
    }

    /// Fails every queued request with its last error (when stopping).
    pub(crate) fn reject_all(&mut self) {
        for q in self.queues.values_mut() {
            q.entries.iter_mut().for_each(|e| e.reject(None));
        }
        self.queues.clear();
    }
}

/// Seconds to whole milliseconds (NaN: 0, like herdsman's falsy timeout).
#[expect(
    clippy::cast_possible_truncation,
    reason = "a check-in interval, saturating"
)]
fn millis(seconds: f64) -> i64 {
    (seconds * 1000.0) as i64
}

/// herdsman `RequestQueue.filter`: the queued requests of the same cluster and command (unless
/// queued with `bulk`, `queue` or `immediate`) that `new` makes stale. `keep-payload`: the same
/// payload is sent once, for all callers. `keep-command` / `keep-cmd-undiv`: the attributes
/// `new` reads or writes again leave the older request; one left empty is dropped (its callers
/// get `new`'s result when the payloads are the same, else fail with `Request superseded`), one
/// left with attributes keeps only those with `keep-command`.
///
/// Unlike herdsman, a global command and a cluster specific one with the same ID are told apart
/// (herdsman compares IDs alone, and a cluster specific `keep-command` over a write throws).
fn filter(
    q: &mut EndpointQueue,
    new: &ZclRequest,
    policy: Option<SendPolicy>,
    inherited: &mut Vec<Waiter>,
) {
    use SendPolicy::{Bulk, Immediate, KeepCmdUndiv, KeepCommand, KeepPayload, Queue};
    let new_ids: Vec<u16> = attribute_records(new)
        .map(|r| r.iter().map(|(id, _)| *id).collect())
        .unwrap_or_default();
    q.entries.retain_mut(|old| {
        let same = !matches!(old.policy, Some(Bulk | Queue | Immediate))
            && (old.req.cluster, old.req.cluster_specific, old.req.command)
                == (new.cluster, new.cluster_specific, new.command);
        if !same {
            return true;
        }
        match policy {
            Some(KeepPayload) if old.req.payload == new.payload => {
                inherited.append(&mut old.waiters);
                false
            }
            Some(KeepCommand | KeepCmdUndiv) => {
                let Some(records) = attribute_records(&old.req) else {
                    return true;
                };
                let kept: Vec<u8> = records
                    .into_iter()
                    .filter(|(id, _)| !new_ids.contains(id))
                    .flat_map(|(_, bytes)| bytes.iter().copied())
                    .collect();
                if !kept.is_empty() {
                    if policy == Some(KeepCommand) {
                        old.req.payload = kept;
                    }
                    return true;
                }
                if old.req.payload == new.payload {
                    inherited.append(&mut old.waiters);
                } else {
                    old.reject(Some(SharedError::new(anyhow!("Request superseded"))));
                }
                false
            }
            _ => true,
        }
    });
}

/// The attribute records of a payload herdsman's `filter` trims (an array of `{attrId, ..}`):
/// read and write attributes, each with its bytes.
fn attribute_records(req: &ZclRequest) -> Option<Vec<(u16, &[u8])>> {
    if req.cluster_specific {
        return None;
    }
    match req.command {
        cmd::READ => Some(
            (req.payload.chunks_exact(2))
                .map(|c| (u16::from_le_bytes([c[0], c[1]]), c))
                .collect(),
        ),
        cmd::WRITE | cmd::WRITE_UNDIVIDED | cmd::WRITE_NO_RSP => {
            Some(zcl::write_records(&req.payload))
        }
        _ => None,
    }
}
