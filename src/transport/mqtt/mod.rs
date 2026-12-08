//! MQTT transport: publishes the bus under `base_topic`, forwards requests.

use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use rumqttc::{AsyncClient, Event, LastWill, MqttOptions, Packet, QoS};
use serde_json::json;
use tokio::sync::{broadcast, mpsc};

use super::parse_payload;
use crate::bus::{Bus, Inbound, SubscriptionChange};
use crate::config::MqttSettings;

fn mqtt_options(s: &MqttSettings) -> Result<MqttOptions> {
    let (scheme, rest) = s
        .server
        .split_once("://")
        .unwrap_or(("mqtt", s.server.as_str()));
    if scheme != "mqtt" && scheme != "tcp" {
        bail!("MQTT scheme '{scheme}' is not supported by the PoC (use mqtt://)");
    }
    let (host, port) = match rest.rsplit_once(':') {
        Some((h, p)) => (
            h.to_string(),
            p.trim_end_matches('/')
                .parse()
                .context("invalid MQTT port")?,
        ),
        None => (rest.trim_end_matches('/').to_string(), 1883),
    };
    let client_id = s
        .client_id
        .clone()
        .unwrap_or_else(|| format!("zigbee2mqtt_rs_{:x}", rand::random::<u32>()));
    let mut o = MqttOptions::new(client_id, host, port);
    o.set_keep_alive(Duration::from_secs(60));
    o.set_max_packet_size(10 * 1024 * 1024, 10 * 1024 * 1024);
    if let (Some(u), Some(p)) = (&s.user, &s.password) {
        o.set_credentials(u, p);
    }
    o.set_last_will(LastWill::new(
        format!("{}/bridge/state", s.base_topic),
        json!({"state": "offline"}).to_string(),
        QoS::AtLeastOnce,
        true,
    ));
    Ok(o)
}

pub async fn run_mqtt(
    settings: MqttSettings,
    bus: Arc<Bus>,
    inbound: mpsc::Sender<Inbound>,
) -> Result<()> {
    let base = settings.base_topic.clone();
    let (client, mut eventloop) = AsyncClient::new(mqtt_options(&settings)?, 256);

    // bus -> broker
    let mut published = bus.subscribe();
    let publisher = client.clone();
    let base_out = base.clone();
    let stats_bus = bus.clone();
    tokio::spawn(async move {
        loop {
            match published.recv().await {
                Ok(p) => {
                    let topic = if p.external {
                        p.topic
                    } else {
                        format!("{base_out}/{}", p.topic)
                    };
                    match publisher
                        .publish(topic, qos(p.qos), p.retain, p.payload)
                        .await
                    {
                        Ok(()) => stats_bus.mqtt_stats().count_published(),
                        Err(e) => tracing::debug!("MQTT publish failed: {e}"),
                    }
                }
                Err(broadcast::error::RecvError::Lagged(n)) => {
                    tracing::warn!("MQTT publisher lagged, {n} messages dropped");
                }
                Err(broadcast::error::RecvError::Closed) => break,
            }
        }
    });

    // external subscriptions (Home Assistant status / discovery topics)
    let mut changes = bus.subscription_changes();
    let subscriber = client.clone();
    tokio::spawn(async move {
        loop {
            let result = match changes.recv().await {
                Ok(SubscriptionChange::Subscribe(f)) => {
                    subscriber.subscribe(f, QoS::AtMostOnce).await
                }
                Ok(SubscriptionChange::Unsubscribe(f)) => subscriber.unsubscribe(f).await,
                Err(broadcast::error::RecvError::Lagged(_)) => continue,
                Err(broadcast::error::RecvError::Closed) => break,
            };
            if let Err(e) = result {
                tracing::debug!("MQTT (un)subscribe failed: {e}");
            }
        }
    });

    let prefix = format!("{base}/");
    loop {
        match eventloop.poll().await {
            Ok(Event::Incoming(Packet::ConnAck(_))) => {
                tracing::info!("Connected to MQTT server {}", settings.server);
                bus.mqtt_stats().set_connected(true);
                // try_* : awaiting here would block the event loop that drains the request queue
                client.try_subscribe(format!("{base}/#"), QoS::AtMostOnce)?;
                for filter in bus.external_filters() {
                    client.try_subscribe(filter, QoS::AtMostOnce)?;
                }
                // make sure the broker has our retained state after (re)connects
                for (topic, payload, q) in bus.retained_with_qos() {
                    if let Err(e) =
                        client.try_publish(format!("{base}/{topic}"), qos(q), true, payload)
                    {
                        tracing::warn!("Failed to publish retained {topic}: {e}");
                    }
                }
            }
            Ok(Event::Incoming(Packet::Publish(p))) => {
                bus.mqtt_stats().count_received();
                let Some(topic) = p.topic.strip_prefix(&prefix) else {
                    if bus.is_external_subscribed(&p.topic) {
                        bus.receive_external(&p.topic, String::from_utf8_lossy(&p.payload).into());
                    }
                    continue;
                };
                let is_request = topic.starts_with("bridge/request/")
                    || topic.ends_with("/set")
                    || topic.ends_with("/get")
                    || topic.contains("/set/")
                    || topic.contains("/get/");
                if is_request {
                    let payload = parse_payload(&String::from_utf8_lossy(&p.payload));
                    let _ = inbound
                        .send(Inbound {
                            topic: topic.to_string(),
                            payload,
                        })
                        .await;
                }
            }
            Ok(_) => {}
            Err(e) => {
                bus.mqtt_stats().set_connected(false);
                tracing::error!("MQTT error: {e}, reconnecting in 5s");
                tokio::time::sleep(Duration::from_secs(5)).await;
            }
        }
    }
}

fn qos(q: u8) -> QoS {
    if q >= 1 {
        QoS::AtLeastOnce
    } else {
        QoS::AtMostOnce
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mqtt_server_url() {
        let s = MqttSettings {
            server: "mqtt://broker.local:1884".into(),
            ..Default::default()
        };
        let o = mqtt_options(&s).unwrap();
        assert_eq!(o.broker_address(), ("broker.local".to_string(), 1884));
        let s = MqttSettings {
            server: "mqtts://broker".into(),
            ..Default::default()
        };
        assert!(mqtt_options(&s).is_err());
    }
}
