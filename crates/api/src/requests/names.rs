//! Which `bridge/request/<name>` zigbee2mqtt answers, and on which `bridge/response/..` topic.
//! A name no extension of zigbee2mqtt takes gets no answer, so a client can't make the bridge
//! publish on a topic of its choosing.

/// The bridge extension's `requestLookup` (`Z/extension/bridge.js`): matched in any case and
/// answered on the name as the request gave it.
const LOOKUP: &[&str] = &[
    "device/options",
    "device/configure_reporting",
    "device/reporting/configure",
    "device/reporting/read",
    "device/remove",
    "device/interview",
    "device/generate_external_definition",
    "device/rename",
    "group/add",
    "group/options",
    "group/remove",
    "group/rename",
    "permit_join",
    "restart",
    "backup",
    "touchlink/factory_reset",
    "touchlink/identify",
    "install_code/add",
    "touchlink/scan",
    "health_check",
    "coordinator_check",
    "options",
    "action",
];

/// The names of the other extensions (bind, configure, network map, groups, external converters
/// and extensions), matched as they are. zigbee2mqtt's bind and external JS patterns take any
/// name that starts with one of theirs (`device/bindings` is a bind); only the names themselves
/// are answered here.
const EXACT: &[&str] = &[
    "device/bind",
    "device/unbind",
    "device/binds/clear",
    "device/configure",
    "networkmap",
    "group/members/add",
    "group/members/remove",
    "group/members/remove_all",
    "converter/save",
    "converter/remove",
    "extension/save",
    "extension/remove",
];

/// A request of the OTA extension: `device/ota_update/(update|check|schedule|unschedule)/?
/// (downgrade|abort)?`, matched at the start and in any case (`Z/extension/otaUpdate.js`).
#[derive(Debug, PartialEq, Eq)]
pub(super) struct OtaName {
    pub(super) kind: &'static str,
    pub(super) modifier: Option<&'static str>,
}

impl OtaName {
    pub(super) fn parse(name: &str) -> Option<Self> {
        let lower = name.to_lowercase();
        let rest = lower.strip_prefix("device/ota_update/")?;
        let kind = ["update", "check", "schedule", "unschedule"]
            .into_iter()
            .find(|k| rest.starts_with(k))?;
        let rest = &rest[kind.len()..];
        let rest = rest.strip_prefix('/').unwrap_or(rest);
        let modifier = ["downgrade", "abort"]
            .into_iter()
            .find(|m| rest.starts_with(m));
        Some(Self { kind, modifier })
    }

    /// The request as the OTA handler reads it, `<kind>[/<modifier>]`.
    pub(super) fn request(&self) -> String {
        match self.modifier {
            Some(m) => format!("{}/{m}", self.kind),
            None => self.kind.to_string(),
        }
    }
}

/// The topic zigbee2mqtt answers `bridge/request/<name>` on, after a request that succeeded
/// (`ok`) or failed; `None` when no extension takes the name.
pub(super) fn response_topic(name: &str, ok: bool) -> Option<String> {
    if let Some(ota) = OtaName::parse(name) {
        // the OTA extension answers on fixed topics: a downgrade on its kind's, an abort on
        // `update/abort` (an abort that fails on `update`)
        let abort = if ok && ota.modifier == Some("abort") {
            "/abort"
        } else {
            ""
        };
        return Some(format!(
            "bridge/response/device/ota_update/{}{abort}",
            ota.kind
        ));
    }
    let lower = name.to_lowercase();
    (LOOKUP.contains(&lower.as_str()) || EXACT.contains(&name))
        .then(|| format!("bridge/response/{name}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn topic(name: &str) -> Option<String> {
        response_topic(name, true)
    }

    #[test]
    fn only_zigbee2mqtts_names_are_answered() {
        assert_eq!(
            topic("health_check").unwrap(),
            "bridge/response/health_check"
        );
        // `requestLookup` in any case, answered on the name as given
        assert_eq!(
            topic("Health_Check").unwrap(),
            "bridge/response/Health_Check"
        );
        assert_eq!(topic("device/bind").unwrap(), "bridge/response/device/bind");
        // the other extensions match their names as they are
        assert_eq!(topic("Device/Bind"), None);
        assert_eq!(topic("NetworkMap"), None);
        // a name zigbee2mqtt has and zigbee2mqtt-rs may not support is still answered
        assert!(topic("extension/save").is_some());
        assert!(topic("device/generate_external_definition").is_some());
        for unknown in ["device/nope", "", "bridge/\u{1}", &"x".repeat(70_000)] {
            assert_eq!(topic(unknown), None, "{unknown:.20}");
        }
    }

    /// zigbee2mqtt's OTA extension: a prefix in any case, answered on its fixed topics.
    #[test]
    fn ota_requests_are_answered_on_their_kind() {
        let ota = |name| OtaName::parse(name).map(|o| o.request());
        assert_eq!(ota("device/ota_update/check").unwrap(), "check");
        assert_eq!(
            ota("Device/OTA_Update/Check/Downgrade").unwrap(),
            "check/downgrade"
        );
        assert_eq!(
            ota("device/ota_update/updatedowngrade").unwrap(),
            "update/downgrade"
        );
        assert_eq!(ota("device/ota_update/unschedule").unwrap(), "unschedule");
        assert_eq!(ota("device/ota_update/nope"), None);
        assert_eq!(
            topic("device/ota_update/check/downgrade").unwrap(),
            "bridge/response/device/ota_update/check"
        );
        assert_eq!(
            topic("device/ota_update/update/abort").unwrap(),
            "bridge/response/device/ota_update/update/abort"
        );
        assert_eq!(
            response_topic("device/ota_update/update/abort", false).unwrap(),
            "bridge/response/device/ota_update/update"
        );
    }
}
