//! [`Action::ReadThen`]: herdsman's `await entity.read(..)` inside a converter, and the rest of
//! the converter, which decides from the values read.

use std::sync::Arc;

use anyhow::Result;

use super::{Action, ZclAction, ZclOptions};
use crate::{Meta, Payload, SetResult};

/// The rest of a converter after a read: called with the values read (attribute name → value;
/// empty when the read failed with [`ReadFailure::Continue`] or went to a group with
/// [`GroupRead::Multicast`]) and the device's converter meta, it returns more actions and the
/// state the converter would return (published as the result of a `/set`).
pub type ContinuationFn = Arc<dyn Fn(&Payload, &Meta) -> Result<SetResult> + Send + Sync>;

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
    /// A [`ZclAction::Read`].
    pub read: ZclAction,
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
        Self {
            read,
            options: ZclOptions::default(),
            then: Continuation(Arc::new(then)),
            on_failure: ReadFailure::Fail,
            group: GroupRead::Multicast,
            endpoint: None,
        }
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

    /// The read and the continuation's actions go to `endpoint` unless they name one.
    #[must_use]
    pub(super) fn with_default_endpoint(self, endpoint: u8) -> Self {
        Self {
            read: self.read.with_default_endpoint(endpoint),
            endpoint: self.endpoint.or(Some(endpoint)),
            ..self
        }
    }
}

impl From<ReadThen> for Action {
    fn from(r: ReadThen) -> Self {
        Action::ReadThen(Box::new(r))
    }
}
