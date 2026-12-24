//! [`Action::ReadThen`]: herdsman's `await entity.read(..)` inside a converter, and the rest of
//! the converter, which decides from the values read; without a read, actions computed when
//! they run (from the device record, the converters' store, the state).

use std::sync::Arc;

use anyhow::Result;

use super::{Action, ZclAction, ZclOptions};
use crate::converter_model::SetRequest;
use crate::{DeviceStore, Meta, Payload, SetMeta, SetResult};
use model::database::DeviceRecord;
use protocol::types::Ieee;
use protocol::zcl::Clusters;

/// What a continuation is called with.
pub struct ContinuationCx<'a> {
    /// The values read (attribute name → value), or the parameters of the command answering a
    /// command; empty without a read, when the read failed
    /// with [`ReadFailure::Continue`], or went to a group with [`GroupRead::Multicast`].
    pub values: &'a Payload,
    /// The device's converter meta (for a group, its member's, with the group's options and
    /// state), as it is after the read.
    pub meta: &'a Meta<'a>,
    /// The definition's clusters (standard ones and its custom clusters).
    pub clusters: Clusters<'a>,
    /// The group the actions are for; `None` for a device.
    pub group: Option<u16>,
    /// The endpoint the read went to, when it named one ([`ReadThen::read_endpoint`]); `None`:
    /// the first endpoint with the cluster, or no read.
    pub endpoint: Option<u8>,
    /// The error of a read that failed with [`ReadFailure::Continue`].
    pub error: Option<&'a str>,
    /// The ZCL status of [`Self::error`], when the device answered with one (herdsman
    /// `response.statusCode` of a command); `None`: no answer.
    pub status: Option<u8>,
    /// The coordinator's IEEE address (herdsman `coordinatorEndpoint.deviceIeeeAddress`).
    pub coordinator: Ieee,
}

/// The rest of a converter after a read: it returns more actions and the state the converter
/// would return (published as the result of a `/set`).
pub type ContinuationFn = Arc<dyn Fn(&ContinuationCx) -> Result<SetResult> + Send + Sync>;

/// The function of an [`Action::ReadThen`]. Equal only to itself.
#[derive(Clone)]
pub struct Continuation(pub ContinuationFn);

impl std::fmt::Debug for Continuation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Continuation(..)")
    }
}

impl PartialEq for Continuation {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

/// What a failed read of an [`Action::ReadThen`] does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ReadFailure {
    /// The action fails, as an awaited read throws.
    #[default]
    Fail,
    /// The continuation runs without values (herdsman `try { await read } catch { }`).
    Continue,
}

/// Where the read of an [`Action::ReadThen`] goes when the actions are for a group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GroupRead {
    /// To the group (herdsman `group.read`, which answers nothing): no values.
    #[default]
    Multicast,
    /// To the group's member device (herdsman `utils.getEntityOrFirstGroupMember`).
    Member,
}

/// A read and the rest of the converter ([`Action::ReadThen`]).
#[derive(Debug, Clone, PartialEq)]
pub struct ReadThen {
    /// A [`ZclAction::Read`], or a command whose end the continuation waits for (its failure is
    /// [`ContinuationCx::error`] with [`ReadFailure::Continue`]); without one the continuation
    /// runs right away.
    pub read: Option<ZclAction>,
    pub options: ZclOptions,
    pub then: Continuation,
    pub on_failure: ReadFailure,
    pub group: GroupRead,
    /// The endpoint the continuation's actions go to when they name none (from
    /// [`Action::with_default_endpoint`]).
    pub endpoint: Option<u8>,
}

impl ReadThen {
    /// `read`, then `then` with the values read; a failed read fails the action, a group's read
    /// is multicast.
    pub fn new(
        read: ZclAction,
        then: impl Fn(&Payload, &Meta) -> Result<SetResult> + Send + Sync + 'static,
    ) -> Self {
        Self::with_cx(Some(read), move |cx| then(cx.values, cx.meta))
    }

    /// `read` (if any), then `then` with the whole [`ContinuationCx`].
    pub fn with_cx(
        read: Option<ZclAction>,
        then: impl Fn(&ContinuationCx) -> Result<SetResult> + Send + Sync + 'static,
    ) -> Self {
        Self {
            read,
            options: ZclOptions::default(),
            then: Continuation(Arc::new(then)),
            on_failure: ReadFailure::Fail,
            group: GroupRead::Multicast,
            endpoint: None,
        }
    }

    /// The read of a `/set` converter, and the rest of it: `then` gets the values read and the
    /// converter's [`SetMeta`] again (its message, endpoint and group; the options and state
    /// as they are after the read).
    pub fn for_set(
        set: &SetMeta,
        read: ZclAction,
        then: impl Fn(&Payload, &SetMeta) -> Result<SetResult> + Send + Sync + 'static,
    ) -> Self {
        let set = SetRequest::of(set);
        Self::with_cx(Some(read), move |cx| {
            then(cx.values, &set.set_meta(*cx.meta))
        })
    }

    /// The read is sent with herdsman's request `options`.
    #[must_use]
    pub fn options(self, options: ZclOptions) -> Self {
        Self { options, ..self }
    }

    /// A failed read runs the continuation without values (herdsman `try { .. } catch { }`).
    #[must_use]
    pub fn optional(self) -> Self {
        Self {
            on_failure: ReadFailure::Continue,
            ..self
        }
    }

    /// For a group, the read goes to its member device (herdsman
    /// `getEntityOrFirstGroupMember`).
    #[must_use]
    pub fn from_member(self) -> Self {
        Self {
            group: GroupRead::Member,
            ..self
        }
    }

    /// The endpoint the read is sent to, when the read or [`Self::endpoint`] names one.
    pub fn read_endpoint(&self) -> Option<u8> {
        (self.read.as_ref().and_then(|r| r.target().1)).or(self.endpoint)
    }

    /// The read and the continuation's actions go to `endpoint` unless they name one.
    #[must_use]
    pub(super) fn with_default_endpoint(self, endpoint: u8) -> Self {
        Self {
            read: self.read.map(|r| r.with_default_endpoint(endpoint)),
            endpoint: self.endpoint.or(Some(endpoint)),
            ..self
        }
    }
}

impl Action {
    /// Actions computed when they run from the device record, the converters' store and the
    /// state (herdsman configure functions reading `device.*`, e.g. Tuya's `tuyaFirmwareId`;
    /// timers reading `globalStore`, e.g. [`crate::BrightnessMove::step`]): a [`ReadThen`]
    /// without a read.
    pub fn for_device(
        f: impl Fn(&DeviceRecord, &DeviceStore, &Payload) -> Vec<Action> + Send + Sync + 'static,
    ) -> Action {
        computed(move |cx| f(cx.meta.device, cx.meta.store, cx.meta.state))
    }

    /// [`Self::for_device`] with the whole [`ContinuationCx`].
    pub fn computed(f: impl Fn(&ContinuationCx) -> Vec<Action> + Send + Sync + 'static) -> Action {
        computed(f)
    }
}

/// Actions computed from the [`ContinuationCx`] when they run: a [`ReadThen`] without a read.
pub(super) fn computed(
    f: impl Fn(&ContinuationCx) -> Vec<Action> + Send + Sync + 'static,
) -> Action {
    let then = ReadThen::with_cx(None, move |cx| {
        Ok(SetResult {
            actions: f(cx),
            state: Payload::new(),
        })
    });
    then.into()
}

impl From<ReadThen> for Action {
    fn from(r: ReadThen) -> Self {
        Action::ReadThen(Box::new(r))
    }
}
