//! The rumqttc options of the `mqtt` settings (zigbee2mqtt `mqtt.ts` `connect`).

use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use rumqttc::{LastWill, MqttOptions, QoS, TlsConfiguration, Transport};
use serde_json::json;

use super::tls;
use crate::config::MqttSettings;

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

pub(super) fn mqtt_options(s: &MqttSettings) -> Result<MqttOptions> {
    match s.version {
        None | Some(4) => {}
        Some(5) => bail!("MQTT version 5 is not supported yet (use mqtt.version: 4)"),
        Some(v) => bail!("MQTT version {v} is not supported (only 4, MQTT 3.1.1)"),
    }
    let server = Server::parse(&s.server)?;
    let client_id = s
        .client_id
        .clone()
        .unwrap_or_else(|| format!("zigbee2mqtt_rs_{:x}", rand::random::<u32>()));
    let mut o = MqttOptions::new(client_id, server.host, server.port);
    // zigbee2mqtt `keepalive` (seconds, 0: off)
    o.set_keep_alive(Duration::from_secs(s.keepalive));
    o.set_max_packet_size(10 * 1024 * 1024, 10 * 1024 * 1024);
    // zigbee2mqtt: a user alone logs in without password
    match (&s.user, &s.password) {
        (Some(u), Some(p)) => {
            o.set_credentials(u, p);
        }
        (Some(u), None) => {
            o.set_credentials(u, "");
        }
        _ => {}
    }
    o.set_last_will(LastWill::new(
        format!("{}/bridge/state", s.base_topic),
        json!({"state": "offline"}).to_string(),
        QoS::AtLeastOnce,
        !s.force_disable_retain,
    ));
    if server.tls {
        let config = tls::client_config(s)?;
        o.set_transport(Transport::tls_with_config(TlsConfiguration::Rustls(
            Arc::new(config),
        )));
    }
    Ok(o)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(server: &str) -> MqttSettings {
        MqttSettings {
            server: server.into(),
            ..Default::default()
        }
    }

    #[test]
    fn mqtt_server_url() {
        let o = mqtt_options(&settings("mqtt://broker.local:1884")).unwrap();
        assert_eq!(o.broker_address(), ("broker.local".to_string(), 1884));
        assert!(matches!(o.transport(), Transport::Tcp));
        let o = mqtt_options(&settings("mqtts://broker")).unwrap();
        assert_eq!(o.broker_address(), ("broker".to_string(), 8883));
        assert!(matches!(o.transport(), Transport::Tls(_)));
        let err = mqtt_options(&settings("ws://broker")).unwrap_err();
        assert_eq!(
            err.to_string(),
            "MQTT scheme 'ws' is not supported (use mqtt:// or mqtts://)"
        );
    }

    #[test]
    fn keepalive_retain_and_version() {
        let mut s = settings("mqtt://broker");
        assert_eq!(
            mqtt_options(&s).unwrap().keep_alive(),
            Duration::from_secs(60)
        );
        s.keepalive = 30;
        s.force_disable_retain = true;
        let o = mqtt_options(&s).unwrap();
        assert_eq!(o.keep_alive(), Duration::from_secs(30));
        assert!(!o.last_will().unwrap().retain);
        s.version = Some(5);
        assert_eq!(
            mqtt_options(&s).unwrap_err().to_string(),
            "MQTT version 5 is not supported yet (use mqtt.version: 4)"
        );
        s.version = Some(3);
        assert!(mqtt_options(&s).is_err());
        s.version = None;
        assert!(mqtt_options(&s).is_ok());
    }

    #[test]
    fn user_without_password() {
        let mut s = settings("mqtt://broker");
        s.user = Some("z2m".into());
        let login = mqtt_options(&s).unwrap().credentials().unwrap();
        assert_eq!(
            (login.username.as_str(), login.password.as_str()),
            ("z2m", "")
        );
    }
}
