//! Errors of the public methods of the core and the application.
//!
//! The texts here are herdsman's or ours. The zigbee2mqtt wording (`Device '<name>' does not
//! exist`, `No converter available for ...`) is made from the variants in `z2m/` (`ApiError`),
//! which knows the names a request used.

use serde_json::Value as Json;

use crate::devices::ConvertError;
use protocol::types::Ieee;

pub type CoreResult<T> = Result<T, CoreError>;

#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error("device {0} not found")]
    DeviceNotFound(Ieee),
    /// The device has no definition: not supported, or not interviewed yet.
    #[error("device {0} has no definition")]
    Unsupported(Ieee),
    /// A `set` / `get` that can't be converted at all (the topic names an unknown endpoint), or
    /// the one key of `get_actions`.
    #[error(transparent)]
    Convert(#[from] ConvertError),
    /// The keys of a `set` / `get` that failed. The other keys were sent.
    #[error("{}", .0.iter().map(ToString::to_string).collect::<Vec<_>>().join("; "))]
    Keys(Vec<KeyError>),
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

/// A key of a `set` / `get` that wasn't sent.
#[derive(Debug, thiserror::Error)]
#[error("'{key}': {error:#}")]
pub struct KeyError {
    /// Without the endpoint name, unless routing the key failed.
    pub key: String,
    pub value: Json,
    pub error: ConvertError,
}

impl KeyError {
    pub(crate) fn new(key: &str, value: &Json, error: impl Into<ConvertError>) -> Self {
        Self {
            key: key.to_string(),
            value: value.clone(),
            error: error.into(),
        }
    }

    /// The end of a `set` / `get`: `Ok` when every key was sent.
    pub(crate) fn result(errors: Vec<Self>) -> CoreResult<()> {
        if errors.is_empty() {
            Ok(())
        } else {
            Err(CoreError::Keys(errors))
        }
    }
}
