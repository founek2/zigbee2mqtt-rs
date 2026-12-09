//! The payloads of `bridge/event`, `bridge/state`, `<name>/availability` and `bridge/info`, as
//! zigbee2mqtt's bridge extension publishes them (keys it leaves `undefined` are left out).

use serde::Serialize;
use serde_json::Value as Json;

use crate::adapter::NetworkInfo;
use crate::config::LogLevel;
use crate::devices::DefinitionPayload;
use protocol::types::Ieee;

/// `bridge/event`: `{"type": .., "data": ..}`.
#[derive(Serialize)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
#[expect(clippy::enum_variant_names, reason = "zigbee2mqtt's event types")]
pub(super) enum BridgeEvent<'a> {
    DeviceJoined(DeviceRef),
    DeviceAnnounce(DeviceRef),
    DeviceLeave(DeviceRef),
    DeviceInterview(Interview<'a>),
}

/// The device of a `bridge/event`.
#[derive(Serialize)]
pub(super) struct DeviceRef {
    pub friendly_name: String,
    pub ieee_address: Ieee,
}

/// `device_interview`: the definition only once the interview succeeded.
#[derive(Serialize)]
pub(super) struct Interview<'a> {
    #[serde(flatten)]
    pub device: DeviceRef,
    pub status: InterviewStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supported: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub definition: Option<DefinitionPayload<'a>>,
}

#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum InterviewStatus {
    Started,
    Successful,
    Failed,
}

impl From<crate::core::InterviewStatus> for InterviewStatus {
    fn from(status: crate::core::InterviewStatus) -> Self {
        use crate::core::InterviewStatus as S;
        match status {
            S::Started => Self::Started,
            S::Successful => Self::Successful,
            S::Failed => Self::Failed,
        }
    }
}

/// `bridge/state` and `<name>/availability`: `{"state": "online"}` or `{"state": "offline"}`.
pub(crate) fn online_payload(online: bool) -> String {
    #[derive(Serialize)]
    struct State {
        state: &'static str,
    }
    let state = if online { "online" } else { "offline" };
    serde_json::to_string(&State { state }).expect("a state serializes")
}

/// `bridge/info`. `config` (the settings in effect) and `config_schema` are open.
#[derive(Serialize)]
pub(super) struct Info<'a> {
    pub os: Os<'a>,
    pub mqtt: Mqtt<'a>,
    pub version: &'static str,
    pub commit: String,
    pub zigbee_herdsman_converters: Version,
    pub zigbee_herdsman: Version,
    pub coordinator: Coordinator<'a>,
    pub network: Network<'a>,
    pub log_level: LogLevel,
    pub permit_join: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permit_join_end: Option<i64>,
    pub restart_required: bool,
    pub config: Json,
    pub config_schema: &'a Json,
}

#[derive(Serialize)]
pub(super) struct Os<'a> {
    pub version: &'static str,
    pub node_version: &'static str,
    pub cpus: &'a str,
    pub memory_mb: u64,
}

#[derive(Serialize)]
pub(super) struct Mqtt<'a> {
    pub server: &'a str,
    pub version: u8,
}

#[derive(Serialize)]
pub(super) struct Version {
    pub version: &'static str,
}

#[derive(Serialize)]
pub(super) struct Coordinator<'a> {
    pub ieee_address: Ieee,
    #[serde(rename = "type")]
    pub coordinator_type: &'static str,
    pub meta: CoordinatorMeta<'a>,
}

#[derive(Serialize)]
pub(super) struct CoordinatorMeta<'a> {
    pub revision: &'a str,
}

#[derive(Serialize)]
pub(super) struct Network<'a> {
    pub pan_id: u16,
    pub extended_pan_id: &'a str,
    pub channel: u8,
}

impl<'a> Network<'a> {
    pub(super) fn of(n: &'a NetworkInfo) -> Self {
        Self {
            pan_id: n.pan_id,
            extended_pan_id: &n.extended_pan_id,
            channel: n.channel,
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn event(e: &BridgeEvent<'_>) -> Json {
        serde_json::to_value(e).unwrap()
    }

    /// zigbee2mqtt bridge.ts `onDeviceJoined` / `onDeviceInterview` / `onDeviceLeave` /
    /// `onDeviceAnnounce`.
    #[test]
    fn bridge_events_like_zigbee2mqtt() {
        let device = || DeviceRef {
            friendly_name: "plug".into(),
            ieee_address: Ieee(0x0017_8801_0123_4567),
        };
        let data = json!({"friendly_name": "plug", "ieee_address": "0x0017880101234567"});
        for (e, kind) in [
            (BridgeEvent::DeviceJoined(device()), "device_joined"),
            (BridgeEvent::DeviceAnnounce(device()), "device_announce"),
            (BridgeEvent::DeviceLeave(device()), "device_leave"),
        ] {
            assert_eq!(event(&e), json!({"type": kind, "data": data}));
        }
        let interview = |status, supported| {
            BridgeEvent::DeviceInterview(Interview {
                device: device(),
                status,
                supported,
                definition: None,
            })
        };
        assert_eq!(
            event(&interview(InterviewStatus::Started, None)),
            json!({"type": "device_interview",
                   "data": {"friendly_name": "plug", "ieee_address": "0x0017880101234567", "status": "started"}})
        );
        // `definition: undefined` (no definition) is left out
        assert_eq!(
            event(&interview(InterviewStatus::Successful, Some(false))),
            json!({"type": "device_interview",
                   "data": {"friendly_name": "plug", "ieee_address": "0x0017880101234567",
                            "status": "successful", "supported": false}})
        );
    }

    #[test]
    fn online_payload_is_a_state() {
        assert_eq!(online_payload(true), r#"{"state":"online"}"#);
        assert_eq!(online_payload(false), r#"{"state":"offline"}"#);
    }
}
