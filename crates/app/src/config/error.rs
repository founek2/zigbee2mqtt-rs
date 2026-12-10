//! [`ConfigError`]: the errors of [`super::Config`]'s public methods. zigbee2mqtt's texts from
//! its `settings.ts` (which throws them below its API, as here).

use std::fmt;
use std::path::PathBuf;

use zigbee::CoreError;

/// What went wrong with `configuration.yaml` or a change of the settings.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// Settings that don't validate, worded like zigbee2mqtt (`${instancePath} ${message}` of
    /// ajv, `MQTT retention requires protocol version 5`, the friendly name rules). Shows the
    /// first, as zigbee2mqtt's `settings.apply` throws the first; at startup all of them are
    /// listed (zigbee2mqtt's `onboarding.ts`).
    #[error("{}", .0.first().map_or("invalid settings", String::as_str))]
    Invalid(Vec<String>),
    /// zigbee2mqtt `settings.addGroup` / `changeFriendlyName`
    #[error("friendly_name '{0}' is already in use")]
    NameInUse(String),
    /// zigbee2mqtt `settings.addGroup` with an ID
    #[error("Group ID '{0}' is already in use")]
    GroupIdInUse(u16),
    /// `configuration.yaml` or a referenced (`!secret`) file couldn't be read, parsed or
    /// written; `label` names the setting that refers to it.
    #[error("{}{op} {}", .label.as_deref().map(|l| format!("{l}: ")).unwrap_or_default(), .path.display())]
    File {
        op: FileOp,
        path: PathBuf,
        label: Option<String>,
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },
    #[error(transparent)]
    Other(anyhow::Error),
}

/// What [`ConfigError::File`] did with the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileOp {
    Read,
    Parse,
    Write,
}

impl fmt::Display for FileOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Read => "reading",
            Self::Parse => "parsing",
            Self::Write => "writing",
        })
    }
}

/// The result of [`super::Config`]'s public methods.
pub type ConfigResult<T> = Result<T, ConfigError>;

impl ConfigError {
    /// One invalid setting.
    pub(crate) fn invalid(message: impl Into<String>) -> Self {
        Self::Invalid(vec![message.into()])
    }

    /// [`ConfigError::File`] without a label.
    pub(crate) fn file(
        op: FileOp,
        path: impl Into<PathBuf>,
        source: impl std::error::Error + Send + Sync + 'static,
    ) -> Self {
        Self::File {
            op,
            path: path.into(),
            label: None,
            source: Box::new(source),
        }
    }
}

/// `App`'s methods return the core's errors: a configuration error is [`CoreError::Other`] with
/// its text ([`ConfigError::Other`] gives back the error it holds, context intact).
impl From<ConfigError> for CoreError {
    fn from(e: ConfigError) -> Self {
        Self::Other(match e {
            ConfigError::Other(e) => e,
            typed => anyhow::Error::new(typed),
        })
    }
}

/// Keeps a [`ConfigError`] that travelled inside an `anyhow::Error` (one without context added on
/// the way), else [`ConfigError::Other`].
impl From<anyhow::Error> for ConfigError {
    fn from(e: anyhow::Error) -> Self {
        match e.downcast::<ConfigError>() {
            Ok(e) => e,
            Err(e) => Self::Other(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// zigbee2mqtt 2.14.3 `util/settings.ts`
    #[test]
    fn texts_are_zigbee2mqtts() {
        let texts = [
            (
                ConfigError::NameInUse("lamp".into()),
                "friendly_name 'lamp' is already in use",
            ),
            (
                ConfigError::GroupIdInUse(5),
                "Group ID '5' is already in use",
            ),
            (
                ConfigError::Invalid(vec![
                    "advanced/last_seen must be equal to one of the allowed values".into(),
                    "MQTT retention requires protocol version 5".into(),
                ]),
                "advanced/last_seen must be equal to one of the allowed values",
            ),
        ];
        for (error, text) in texts {
            assert_eq!(error.to_string(), text);
        }
    }

    #[test]
    fn file_errors_name_the_file_and_the_setting() {
        let missing = || std::io::Error::new(std::io::ErrorKind::NotFound, "No such file");
        let e = ConfigError::file(FileOp::Read, "/data/configuration.yaml", missing());
        assert_eq!(
            format!("{:#}", anyhow::Error::new(e)),
            "reading /data/configuration.yaml: No such file"
        );
        let e = ConfigError::File {
            op: FileOp::Read,
            path: "/data/secret.yaml".into(),
            label: Some("mqtt.password".into()),
            source: Box::new(missing()),
        };
        assert_eq!(e.to_string(), "mqtt.password: reading /data/secret.yaml");
    }

    #[test]
    fn a_typed_error_survives_a_trip_through_anyhow() {
        let e = anyhow::Error::new(ConfigError::GroupIdInUse(3));
        assert!(matches!(ConfigError::from(e), ConfigError::GroupIdInUse(3)));
        let e = ConfigError::from(anyhow::anyhow!("no free group ID"));
        assert!(matches!(e, ConfigError::Other(_)));
    }
}
