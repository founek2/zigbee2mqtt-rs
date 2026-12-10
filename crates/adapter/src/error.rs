//! [`AdapterError`]: the errors at the adapter crate's boundary ([`crate::start`] and the
//! [`crate::Adapter`] methods). Inside the crate, `anyhow` carries herdsman's texts with context.

/// A failure of the coordinator, as the rest of the program sees it.
#[derive(Debug, thiserror::Error)]
pub enum AdapterError {
    /// The serial port or the `tcp://` connection could not be opened (`what`: "opening serial
    /// port", "connecting to").
    #[error("{what} {port}")]
    Port {
        what: &'static str,
        port: String,
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },
    /// This adapter can't do it (`what`: "group messages", ..).
    #[error("{0} not supported by this adapter")]
    Unsupported(String),
    /// Anything else, with herdsman's text and the context it was added.
    #[error(transparent)]
    Other(anyhow::Error),
}

impl AdapterError {
    /// As an `anyhow::Error`: [`AdapterError::Other`] gives back the error it holds (its context
    /// and downcasts intact), the typed variants are wrapped.
    #[must_use]
    pub fn into_anyhow(self) -> anyhow::Error {
        match self {
            Self::Other(e) => e,
            typed => anyhow::Error::new(typed),
        }
    }
}

/// The result of the adapter crate's public functions.
pub type AdapterResult<T> = Result<T, AdapterError>;

/// Keeps an [`AdapterError`] that travelled inside an `anyhow::Error` (one without context
/// added on the way), else [`AdapterError::Other`].
impl From<anyhow::Error> for AdapterError {
    fn from(e: anyhow::Error) -> Self {
        match e.downcast::<AdapterError>() {
            Ok(e) => e,
            Err(e) => Self::Other(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_stay_as_they_were() {
        let port = AdapterError::Port {
            what: "opening serial port",
            port: "/dev/ttyUSB0".into(),
            source: "No such file or directory".into(),
        };
        let chain = format!("{:#}", anyhow::Error::from(port));
        assert_eq!(
            chain,
            "opening serial port /dev/ttyUSB0: No such file or directory"
        );
        let unsupported = AdapterError::Unsupported("group messages are".into());
        assert_eq!(
            unsupported.to_string(),
            "group messages are not supported by this adapter"
        );
    }

    #[test]
    fn a_typed_error_survives_a_trip_through_anyhow() {
        let e = anyhow::Error::from(AdapterError::Unsupported("x is".into()));
        assert!(matches!(
            AdapterError::from(e),
            AdapterError::Unsupported(_)
        ));
        let other = AdapterError::from(anyhow::anyhow!("network init failed with 0x01"));
        assert!(matches!(other, AdapterError::Other(_)));
        assert_eq!(other.to_string(), "network init failed with 0x01");
        let e = AdapterError::from(anyhow::anyhow!("ZDO failed").context("bind"));
        assert_eq!(
            format!("{:#}", e.into_anyhow()),
            "bind: ZDO failed",
            "unwrapped"
        );
    }
}
