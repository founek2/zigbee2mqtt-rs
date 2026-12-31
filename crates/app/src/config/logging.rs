//! The log settings of `advanced` that need more than a value: the log directory's default and
//! `log_syslog`.

use std::path::Path;

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value as Json;
use zigbee2mqtt_rs_derive::{FileOnly, RequiresRestart, SettingsDoc};

use super::Config;

/// `advanced.log_syslog` (winston-syslog's options; zigbee2mqtt passes them as they are). A
/// missing option takes winston-syslog's default, which the methods give.
#[derive(
    Debug,
    Clone,
    Default,
    PartialEq,
    Eq,
    Deserialize,
    Serialize,
    RequiresRestart,
    FileOnly,
    SettingsDoc,
)]
#[serde(default)]
#[restart]
pub struct SyslogSettings {
    /// The syslog server. In a container, `localhost` is the container itself, where no
    /// syslog server runs: set the Docker host or a server on the network.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[settings_doc(default = "localhost")]
    pub host: Option<String>,
    /// The syslog server's port.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[settings_doc(default = "514")]
    pub port: Option<u16>,
    /// `udp4`, `udp6`, `tcp4`, `tcp6`, or `unix` / `unix-connect` for a local socket
    /// (`path`). TLS (`tls4`, `tls6`) isn't supported: a warning is logged and nothing is sent.
    /// Over TCP, messages are dropped while there is no connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[settings_doc(default = "udp4")]
    pub protocol: Option<String>,
    /// The socket of `unix` / `unix-connect`, usually `/dev/log`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// The process ID named in each message. Not set: the process's own.
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "string_or_number"
    )]
    pub pid: Option<String>,
    /// The host named in each message.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[settings_doc(default = "localhost")]
    pub localhost: Option<String>,
    /// The message format: `BSD` (RFC 3164) or `5424` (RFC 5424, with UTC timestamps).
    #[serde(
        rename = "type",
        skip_serializing_if = "Option::is_none",
        deserialize_with = "string_or_number"
    )]
    #[settings_doc(default = "BSD")]
    pub kind: Option<String>,
    /// The application named in each message.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[settings_doc(default = "Zigbee2MQTT")]
    pub app_name: Option<String>,
    /// Appended to each message (`"\n"`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eol: Option<String>,
    /// The syslog facility: `local0` to `local7`, `user`, `daemon`, .. A winston-syslog option
    /// zigbee2mqtt's schema doesn't list.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[settings_doc(own, default = "local0")]
    pub facility: Option<String>,
}

impl SyslogSettings {
    pub fn host(&self) -> &str {
        self.host.as_deref().unwrap_or("localhost")
    }

    pub fn port(&self) -> u16 {
        self.port.unwrap_or(514)
    }

    pub fn protocol(&self) -> &str {
        self.protocol.as_deref().unwrap_or("udp4")
    }

    /// The host named in each message (winston-syslog's `localhost`).
    pub fn localhost(&self) -> &str {
        self.localhost.as_deref().unwrap_or("localhost")
    }

    /// RFC 3164 unless `type` names another (glossy: `/bsd|3164/i` is RFC 3164). zigbee2mqtt's
    /// schema documents `5424` as the default, but winston-syslog's is `BSD`.
    pub fn rfc3164(&self) -> bool {
        self.kind.as_deref().is_none_or(|t| {
            let t = t.to_ascii_lowercase();
            t.contains("bsd") || t.contains("3164")
        })
    }

    /// zigbee2mqtt sets `app_name: "Zigbee2MQTT"` under the user's options.
    pub fn app_name(&self) -> &str {
        self.app_name.as_deref().unwrap_or("Zigbee2MQTT")
    }

    pub fn facility(&self) -> &str {
        self.facility.as_deref().unwrap_or("local0")
    }
}

/// zigbee2mqtt converts `type` with `toString()` (`type: 5424` in YAML is a number); `pid` the
/// same way.
fn string_or_number<'de, D: Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    Ok(match Option::<Json>::deserialize(d)? {
        None | Some(Json::Null) => None,
        Some(Json::String(s)) => Some(s),
        Some(other) => Some(other.to_string()),
    })
}

impl Config {
    /// `advanced.log_directory`, by default `<data>/log/%TIMESTAMP%` (zigbee2mqtt's default,
    /// with the directory of `configuration.yaml` as the data directory).
    pub fn log_directory(&self) -> String {
        match &self.settings.advanced.log_directory {
            Some(dir) => dir.clone(),
            None => default_log_directory(self.path.parent().unwrap_or(Path::new("."))),
        }
    }
}

fn default_log_directory(data: &Path) -> String {
    data.join("log")
        .join("%TIMESTAMP%")
        .to_string_lossy()
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn syslog_defaults_are_winston_syslog_s() {
        let s: SyslogSettings = serde_yaml::from_str("{}").unwrap();
        assert_eq!(
            (s.host(), s.port(), s.protocol(), s.localhost()),
            ("localhost", 514, "udp4", "localhost")
        );
        assert!(s.rfc3164());
        assert_eq!((s.app_name(), s.facility()), ("Zigbee2MQTT", "local0"));
        assert_eq!(serde_json::to_string(&s).unwrap(), "{}");
    }

    #[test]
    fn syslog_type_and_pid_may_be_numbers() {
        let s: SyslogSettings = serde_yaml::from_str("{type: 5424, pid: 42, port: 1514}").unwrap();
        assert_eq!(s.kind.as_deref(), Some("5424"));
        assert!(!s.rfc3164());
        assert_eq!(s.pid.as_deref(), Some("42"));
        let s: SyslogSettings = serde_yaml::from_str("{type: RFC3164}").unwrap();
        assert!(s.rfc3164());
    }

    #[test]
    fn log_directory_defaults_to_the_data_directory() {
        assert_eq!(
            default_log_directory(Path::new("/app/data")),
            "/app/data/log/%TIMESTAMP%"
        );
    }
}
