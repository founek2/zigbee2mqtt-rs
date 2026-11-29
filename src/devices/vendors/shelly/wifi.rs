//! `shellyWiFiSetup()`: Wi-Fi configuration through the Wi-Fi setup cluster.

use std::sync::Arc;

use serde_json::{Map, Value as Json, json};

use crate::devices::converters::fz;
use crate::devices::exposes::{Expose, access};
use crate::devices::{Extend, GetImpl, Payload, SetImpl, SetResult, ToZigbee};

use super::write;
use crate::devices::REPORT;
use crate::devices::vendors::shelly::{WIFI_CLUSTER, is_true_or_one, refresh};

/// `shellyModernExtend.shellyWiFiSetup()`
pub fn wifi_setup() -> Extend {
    let exposes = vec![
        Expose::text("wifi_status", access::STATE_GET)
            .with_label("Wi-Fi status")
            .with_description("Current connection status")
            .with_category("diagnostic"),
        Expose::text("ip_address", access::STATE_GET)
            .with_label("IP address")
            .with_description("IP address currently assigned to the device")
            .with_category("diagnostic"),
        Expose::binary("dhcp_enabled", access::STATE_GET, json!(true), json!(false))
            .with_label("DHCP enabled")
            .with_description(
                "Indicates whether DHCP is used to automatically assign network settings",
            )
            .with_category("diagnostic"),
        Expose::composite("wifi_config", "wifi_config", access::ALL)
            .with_feature(
                Expose::binary("enabled", access::STATE_SET, json!(true), json!(false))
                    .with_label("Wi-Fi enabled")
                    .with_description("Enable/disable Wi-Fi connectivity"),
            )
            .with_feature(
                Expose::text("ssid", access::STATE_SET)
                    .with_label("Network")
                    .with_description("Name (SSID) of the Wi-Fi network to connect to"),
            )
            .with_feature(
                Expose::text("password", access::SET)
                    .with_label("Password")
                    .with_description("Password for the selected Wi-Fi network"),
            )
            .with_feature(
                Expose::text("static_ip", access::STATE_SET)
                    .with_label("IPv4 address")
                    .with_description("Manually assigned IP address (used when DHCP is disabled)"),
            )
            .with_feature(
                Expose::text("net_mask", access::STATE_SET)
                    .with_label("Network mask")
                    .with_description("Subnet mask for the static IP configuration"),
            )
            .with_feature(
                Expose::text("gateway", access::STATE_SET)
                    .with_label("Gateway")
                    .with_description("Default gateway address for static IP configuration"),
            )
            .with_feature(
                Expose::text("name_server", access::STATE_SET)
                    .with_label("DNS")
                    .with_description("Name server address for static IP configuration"),
            )
            .with_label("Wi-Fi Configuration")
            .with_category("config"),
    ];
    let from_zigbee = vec![fz(
        WIFI_CLUSTER,
        REPORT,
        vec![],
        Arc::new(|msg, meta| {
            let d = &msg.data;
            let mut state = Payload::new();
            let mut wifi = Map::new();
            if let Some(v) = d.get("status") {
                state.insert("wifi_status".into(), v.clone());
            }
            if let Some(v) = d.get("ip") {
                state.insert("ip_address".into(), v.clone());
            }
            if let Some(v) = d.get("dhcp") {
                state.insert("dhcp_enabled".into(), json!(is_true_or_one(v)));
            }
            if let Some(v) = d.get("enabled") {
                wifi.insert("enabled".into(), json!(is_true_or_one(v)));
            }
            if let Some(reported) = d
                .get("ssid")
                .and_then(Json::as_str)
                .filter(|s| !s.is_empty())
            {
                // the setup cluster may report a shortened SSID: complete it from the option
                // or the SSID known before (herdsman caches it in the device meta)
                let known = meta
                    .options
                    .get("shelly_wifi_ssid")
                    .and_then(Json::as_str)
                    .filter(|s| !s.is_empty())
                    .or_else(|| {
                        meta.state
                            .get("wifi_config")
                            .and_then(|w| w.get("ssid"))
                            .and_then(Json::as_str)
                    });
                let ssid = match known {
                    Some(k) if k.starts_with(reported) => k,
                    _ => reported,
                };
                wifi.insert("ssid".into(), json!(ssid));
            }
            for (attr, key) in [
                ("staticIp", "static_ip"),
                ("netMask", "net_mask"),
                ("gateway", "gateway"),
                ("nameServer", "name_server"),
            ] {
                if let Some(v) = d.get(attr) {
                    // an empty value clears the setting (herdsman drops it as undefined)
                    let v = if v.as_str() == Some("") {
                        Json::Null
                    } else {
                        v.clone()
                    };
                    wifi.insert(key.into(), v);
                }
            }
            if !wifi.is_empty() {
                state.insert("wifi_config".into(), Json::Object(wifi));
            }
            Some(state)
        }),
    )];
    let get = || GetImpl::Native(Arc::new(|_, _| Ok(refresh())));
    let to_zigbee = vec![
        ToZigbee {
            endpoints: None,
            keys: vec![
                "wifi_status".into(),
                "ip_address".into(),
                "dhcp_enabled".into(),
            ],
            options: vec![],
            set: None,
            get: Some(get()),
        },
        ToZigbee {
            endpoints: None,
            keys: vec!["wifi_config".into()],
            options: vec![],
            set: Some(SetImpl::Native(Arc::new(|_, value, _| Ok(set_wifi(value))))),
            get: Some(get()),
        },
    ];
    let options = vec![
        Expose::text("shelly_wifi_ssid", access::SET).with_description(
            "Full Wi-Fi SSID to use when the Shelly Wi-Fi setup cluster reports a shortened network name",
        ),
    ];
    Extend {
        exposes,
        from_zigbee,
        to_zigbee,
        configure: refresh(),
        options,
        ..Default::default()
    }
}

/// `wifi_config` convertSet: stage only the fields given (ssid / password never empty),
/// write them in herdsman's groups, then apply with `actionCode` 1.
fn set_wifi(value: &Json) -> SetResult {
    let text = |k: &str| value.get(k).and_then(Json::as_str);
    let mut staged: Vec<(&str, &str, Json)> = vec![];
    if let Some(b) = value.get("enabled").and_then(Json::as_bool) {
        staged.push(("enabled", "enabled", json!(b)));
    }
    if let Some(s) = text("ssid").filter(|s| !s.is_empty()) {
        staged.push(("ssid", "ssid", json!(s)));
    }
    if let Some(s) = text("password").filter(|s| !s.is_empty()) {
        staged.push(("password", "password", json!(s)));
    }
    for (key, attr) in [
        ("static_ip", "staticIp"),
        ("net_mask", "netMask"),
        ("gateway", "gateway"),
        ("name_server", "nameServer"),
    ] {
        if let Some(s) = text(key) {
            staged.push((attr, key, json!(s)));
        }
    }
    if staged.is_empty() {
        return SetResult {
            actions: vec![],
            state: Payload::new(),
        };
    }
    let groups: [&[&str]; 4] = [
        &["enabled", "ssid"],
        &["password"],
        &["staticIp", "netMask"],
        &["gateway", "nameServer"],
    ];
    let mut actions = vec![];
    for group in groups {
        let attrs: Vec<(&str, Json)> = group
            .iter()
            .filter_map(|a| {
                staged
                    .iter()
                    .find(|s| s.0 == *a)
                    .map(|s| (s.0, s.2.clone()))
            })
            .collect();
        if !attrs.is_empty() {
            actions.push(write(WIFI_CLUSTER, attrs));
        }
    }
    actions.push(write(WIFI_CLUSTER, vec![("actionCode", json!(1))]));
    // optimistic state: what was written, the password stays write only
    let written: Map<String, Json> = staged
        .iter()
        .filter(|s| s.0 != "password")
        .map(|s| (s.1.to_string(), s.2.clone()))
        .collect();
    SetResult {
        actions,
        state: Payload::from_iter([("wifi_config".to_string(), Json::Object(written))]),
    }
}
