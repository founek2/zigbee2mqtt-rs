//! The rumqttc options of the `mqtt` settings (zigbee2mqtt `mqtt.ts` `connect`).

use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use rumqttc::{LastWill, MqttOptions, QoS, TlsConfiguration, Transport};
use serde_json::json;

use super::client::MAX_PACKET_V4;
use super::tls;
use app::config::MqttSettings;

/// `mqtt.server`: `mqtt://` / `tcp://` or, with TLS, `mqtts://` / `ssl://` / `tls://`.
#[derive(Debug, PartialEq, Eq)]
struct Server {
    host: String,
    port: u16,
    tls: bool,
}

impl Server {
    fn parse(server: &str) -> Result<Self> {
        let (scheme, rest) = server.split_once("://").unwrap_or(("mqtt", server));
        let tls = match scheme {
            "mqtt" | "tcp" => false,
            "mqtts" | "ssl" | "tls" => true,
            _ => bail!("MQTT scheme '{scheme}' is not supported (use mqtt:// or mqtts://)"),
        };
        let rest = rest.trim_end_matches('/');
        let (host, port) = match rest.rsplit_once(':') {
            Some((h, p)) => (h, p.parse().context("invalid MQTT port")?),
            None => (rest, if tls { 8883 } else { 1883 }),
        };
        Ok(Self {
            host: host.to_string(),
            port,
            tls,
        })
    }
}

/// rumqttc's options of one protocol version.
#[expect(
    clippy::large_enum_variant,
    reason = "built once per connection and moved straight into the client"
)]
pub(super) enum Options {
    V4(MqttOptions),
    V5(rumqttc::v5::MqttOptions),
}

/// The rumqttc options of `mqtt` (zigbee2mqtt `mqtt.ts` `connect`). MQTT 3.1 (`version: 3`)
/// is an error: rumqttc implements 3.1.1 and 5 only.
pub(super) fn mqtt_options(s: &MqttSettings) -> Result<Options> {
    let server = Server::parse(&s.server)?;
    let client_id = s
        .client_id
        .clone()
        .unwrap_or_else(|| format!("zigbee2mqtt_rs_{:x}", rand::random::<u32>()));
    // zigbee2mqtt: a user alone logs in without password
    let login = s
        .user
        .as_ref()
        .map(|u| (u.clone(), s.password.clone().unwrap_or_default()));
    let transport = if server.tls {
        let config = tls::client_config(s)?;
        Transport::tls_with_config(TlsConfiguration::Rustls(Arc::new(config)))
    } else {
        Transport::Tcp
    };
    let will_topic = format!("{}/bridge/state", s.base_topic);
    let will_payload = json!({"state": "offline"}).to_string();
    // zigbee2mqtt `keepalive` (seconds, 0: off)
    let keep_alive = Duration::from_secs(s.keepalive);
    let retain = !s.force_disable_retain;
    Ok(match s.version {
        None | Some(4) => {
            let mut o = MqttOptions::new(client_id, server.host, server.port);
            o.set_keep_alive(keep_alive);
            o.set_max_packet_size(MAX_PACKET_V4, MAX_PACKET_V4);
            if let Some((user, password)) = login {
                o.set_credentials(user, password);
            }
            let will = LastWill::new(will_topic, will_payload, QoS::AtLeastOnce, retain);
            o.set_last_will(will);
            o.set_transport(transport);
            Options::V4(o)
        }
        Some(5) => {
            use rumqttc::v5::mqttbytes::{QoS as QoS5, v5::LastWill as LastWill5};
            let mut o = rumqttc::v5::MqttOptions::new(client_id, server.host, server.port);
            o.set_keep_alive(v5_keep_alive(s.keepalive));
            // zigbee2mqtt `properties.maximumPacketSize`: the broker leaves larger messages out;
            // also rumqttc's incoming limit
            let max = u32::try_from(s.maximum_packet_size).unwrap_or(u32::MAX);
            o.set_max_packet_size(Some(max));
            if let Some((user, password)) = login {
                o.set_credentials(user, password);
            }
            let will = LastWill5::new(will_topic, will_payload, QoS5::AtLeastOnce, retain, None);
            o.set_last_will(will);
            o.set_transport(transport);
            Options::V5(o)
        }
        Some(v) => bail!("MQTT version {v} is not supported (use 4, MQTT 3.1.1, or 5)"),
    })
}

/// The keepalive of MQTT 5: rumqttc's MQTT 5 options take 5 seconds or more (`set_keep_alive`
/// panics below), and its event loop pings at that interval whatever the value, so it can't be
/// turned off. mqtt.js takes 0 (off) and 1..4 seconds: 0 becomes the longest keepalive a
/// CONNECT carries, less than 5 seconds becomes 5.
fn v5_keep_alive(secs: u64) -> Duration {
    let secs = match secs {
        0 => {
            tracing::warn!(
                "MQTT 5 keepalive can't be turned off, using {} seconds",
                u16::MAX
            );
            u64::from(u16::MAX)
        }
        1..V5_MIN_KEEP_ALIVE => {
            tracing::warn!(
                "MQTT 5 keepalive must be {V5_MIN_KEEP_ALIVE} seconds or more, using {V5_MIN_KEEP_ALIVE}"
            );
            V5_MIN_KEEP_ALIVE
        }
        _ => secs.min(u64::from(u16::MAX)),
    };
    Duration::from_secs(secs)
}

/// rumqttc's lowest MQTT 5 keepalive (`v5::MqttOptions::set_keep_alive`).
const V5_MIN_KEEP_ALIVE: u64 = 5;

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(server: &str) -> MqttSettings {
        MqttSettings {
            server: server.into(),
            ..Default::default()
        }
    }

    fn v4(s: &MqttSettings) -> MqttOptions {
        match mqtt_options(s).unwrap() {
            Options::V4(o) => o,
            Options::V5(_) => panic!("MQTT 5 options"),
        }
    }

    fn v5(s: &MqttSettings) -> rumqttc::v5::MqttOptions {
        match mqtt_options(s).unwrap() {
            Options::V5(o) => o,
            Options::V4(_) => panic!("MQTT 3.1.1 options"),
        }
    }

    #[test]
    fn mqtt_server_url() {
        let o = v4(&settings("mqtt://broker.local:1884"));
        assert_eq!(o.broker_address(), ("broker.local".to_string(), 1884));
        assert!(matches!(o.transport(), Transport::Tcp));
        let o = v4(&settings("mqtts://broker"));
        assert_eq!(o.broker_address(), ("broker".to_string(), 8883));
        assert!(matches!(o.transport(), Transport::Tls(_)));
        let Err(err) = mqtt_options(&settings("ws://broker")) else {
            panic!("ws:// accepted");
        };
        assert_eq!(
            err.to_string(),
            "MQTT scheme 'ws' is not supported (use mqtt:// or mqtts://)"
        );
    }

    #[test]
    fn keepalive_retain_and_version() {
        let mut s = settings("mqtt://broker");
        assert_eq!(v4(&s).keep_alive(), Duration::from_secs(60));
        s.keepalive = 30;
        s.force_disable_retain = true;
        let o = v4(&s);
        assert_eq!(o.keep_alive(), Duration::from_secs(30));
        assert!(!o.last_will().unwrap().retain);
        s.version = Some(3);
        let Err(err) = mqtt_options(&s) else {
            panic!("MQTT 3.1 accepted");
        };
        assert_eq!(
            err.to_string(),
            "MQTT version 3 is not supported (use 4, MQTT 3.1.1, or 5)"
        );
        s.version = None;
        v4(&s);
    }

    /// zigbee2mqtt `mqtt.ts`: `protocolVersion: 5` with `maximumPacketSize` (default 256 MiB
    /// here, 1 MiB in zigbee2mqtt).
    #[test]
    fn version_5() {
        let mut s = settings("mqtts://broker");
        s.version = Some(5);
        s.user = Some("z2m".into());
        s.keepalive = 30;
        let o = v5(&s);
        assert_eq!(o.max_packet_size(), Some(268_435_456));
        assert_eq!(o.keep_alive(), Duration::from_secs(30));
        assert_eq!(o.credentials().unwrap().username, "z2m");
        assert!(matches!(o.transport(), Transport::Tls(_)));
        let will = o.last_will().unwrap();
        assert_eq!(&will.topic[..], b"zigbee2mqtt/bridge/state");
        assert!(will.retain);
        s.maximum_packet_size = 2048;
        assert_eq!(v5(&s).max_packet_size(), Some(2048));
    }

    /// mqtt.js takes any keepalive, rumqttc's MQTT 5 options only 5 seconds or more.
    #[test]
    fn version_5_keepalive_below_rumqttc_minimum() {
        let mut s = settings("mqtt://broker");
        s.version = Some(5);
        for (keepalive, expected) in [(0, 65535), (1, 5), (4, 5), (5, 5), (100_000, 65535)] {
            s.keepalive = keepalive;
            assert_eq!(
                v5(&s).keep_alive(),
                Duration::from_secs(expected),
                "{keepalive}"
            );
        }
        s.version = None;
        s.keepalive = 0;
        assert_eq!(v4(&s).keep_alive(), Duration::ZERO);
        s.keepalive = 1;
        assert_eq!(v4(&s).keep_alive(), Duration::from_secs(1));
    }

    #[test]
    fn user_without_password() {
        let mut s = settings("mqtt://broker");
        s.user = Some("z2m".into());
        let login = v4(&s).credentials().unwrap();
        assert_eq!(
            (login.username.as_str(), login.password.as_str()),
            ("z2m", "")
        );
    }
}
