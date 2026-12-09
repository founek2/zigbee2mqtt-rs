//! Why a key of a `set` / `get` message couldn't be converted. The zigbee2mqtt wording
//! (`No converter available for ...`) is made from these in `z2m/` (`ApiError`).

/// `set` or `get`: which `toZigbee` conversion a message asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verb {
    Set,
    Get,
}

impl Verb {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Set => "set",
            Self::Get => "get",
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ConvertError {
    /// The topic or the key names an endpoint the device doesn't have (`default` when it
    /// names none and the device has no endpoint at all).
    #[error("no endpoint '{0}'")]
    NoEndpoint(String),
    /// No `toZigbee` converter handles the key.
    #[error("no converter handles the key")]
    NoConverter,
    /// The converter handling the key has no `convertSet` / `convertGet`.
    #[error("the converter has no convert{}", match .0 { Verb::Set => "Set", Verb::Get => "Get" })]
    NoConvert(Verb),
    /// The conversion or one of its requests failed. A Rhai `throw` keeps Rhai's message
    /// (CLAUDE.md section 6.3).
    #[error(transparent)]
    Failed(#[from] anyhow::Error),
}
