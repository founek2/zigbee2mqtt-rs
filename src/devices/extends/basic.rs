//! Basic extends: `m.onOff()`, `m.identify()`, power source and binding quirks.

use std::sync::Arc;

use serde_json::{Value as Json, json};

use crate::devices::converters::{
    cluster_command, fz_on_off, fz_power_on_behavior, read, tz_on_off, tz_power_on_behavior,
};
use crate::devices::exposes::{Expose, access, presets};
use crate::devices::extends::{ReportingConfig, expose_endpoints, setup_reporting};
use crate::devices::{Action, Extend, Payload, SetImpl, SetResult, ToZigbee, ZclAction};
use crate::protocol::zcl::specific::gen_identify;

/// `m.onOff()`
pub fn on_off(
    power_on_behavior: bool,
    configure_reporting: bool,
    description: Option<&str>,
    endpoint_names: Option<Vec<String>>,
) -> Extend {
    let names = endpoint_names.as_deref();
    let mut exposes = expose_endpoints(
        description.map_or_else(presets::switch, Expose::switch),
        names,
    );
    let mut from_zigbee = vec![fz_on_off()];
    let mut to_zigbee = vec![ToZigbee {
        endpoints: endpoint_names.clone(),
        ..tz_on_off()
    }];
    if power_on_behavior {
        exposes.extend(expose_endpoints(
            presets::power_on_behavior(&["off", "on", "toggle", "previous"]),
            names,
        ));
        from_zigbee.push(fz_power_on_behavior());
        to_zigbee.push(tz_power_on_behavior());
    }
    let mut configure = vec![];
    if configure_reporting {
        // setupAttributes(device, ...): every endpoint with genOnOff
        configure.push(Action::ForEachEndpoint {
            endpoints: crate::devices::EndpointSelector::InputCluster("genOnOff".into()),
            actions: setup_reporting(
                "genOnOff",
                "onOff",
                ReportingConfig {
                    min: 0,
                    max: 65000,
                    change: 1.0,
                },
                true,
            ),
        });
        if power_on_behavior {
            configure.push(Action::ForEachEndpoint {
                endpoints: crate::devices::EndpointSelector::InputCluster("genOnOff".into()),
                actions: vec![Action::Optional(Box::new(read(
                    "genOnOff",
                    &["startUpOnOff"],
                )))],
            });
        }
        configure.push(set_power_source_when_unknown("Mains (single phase)"));
    }
    Extend {
        exposes,
        from_zigbee,
        to_zigbee,
        configure,
        ..Default::default()
    }
}

/// `configureSetPowerSourceWhenUnknown`
pub fn set_power_source_when_unknown(power_source: &str) -> Action {
    Action::SetDeviceField {
        field: "powerSource".into(),
        value: json!(power_source),
        only_if: Some(json!("Unknown")),
    }
}

/// `m.forcePowerSource()`
pub fn force_power_source(power_source: &str) -> Extend {
    let configure = vec![Action::SetDeviceField {
        field: "powerSource".into(),
        value: json!(power_source),
        only_if: None,
    }];
    Extend {
        configure,
        ..Default::default()
    }
}

/// `m.quirkCheckinInterval()`
pub fn quirk_checkin_interval(seconds: u64) -> Extend {
    let configure = vec![Action::SetDeviceField {
        field: "checkinInterval".into(),
        value: json!(seconds),
        only_if: None,
    }];
    Extend {
        configure,
        ..Default::default()
    }
}

/// `m.bindCluster()`
pub fn bind_cluster(cluster: &str) -> Extend {
    Extend {
        configure: vec![Action::Zcl(ZclAction::Bind {
            endpoint: None,
            cluster: cluster.into(),
        })],
        ..Default::default()
    }
}

/// `m.identify({isSleepy, endpointNames})`
#[expect(
    clippy::cast_possible_truncation,
    reason = "float to integer conversion of converter math, saturating like JavaScript numbers"
)]
pub fn identify(is_sleepy: bool, endpoint_names: Option<Vec<String>>) -> Extend {
    let description = if is_sleepy {
        "Initiate device identification. This device is asleep by default.You may need to wake it up first before sending the identify command."
    } else {
        "Initiate device identification"
    };
    let expose = Expose::enumeration("identify", access::SET, vec![json!("identify")])
        .with_description(description)
        .with_category("config");
    let exposes = expose_endpoints(expose, endpoint_names.as_deref());
    let timeout = Expose::numeric("identify_timeout", access::SET)
        .with_description("Sets the duration of the identification procedure in seconds (i.e., how long the device would flash).The value ranges from 1 to 30 seconds (default: 3).")
        .with_value_min(json!(1))
        .with_value_max(json!(30));
    let to_zigbee = vec![ToZigbee {
        endpoints: endpoint_names,
        keys: vec!["identify".into()],
        options: vec![timeout],
        set: Some(SetImpl::Native(Arc::new(|_, _, set| {
            let secs = set
                .meta
                .options
                .get("identify_timeout")
                .and_then(Json::as_f64)
                .unwrap_or(3.0) as u16;
            Ok(SetResult {
                actions: vec![cluster_command(gen_identify::Identify {
                    identifytime: secs,
                })],
                state: Payload::new(),
            })
        }))),
        get: None,
    }];
    Extend {
        exposes,
        to_zigbee,
        ..Default::default()
    }
}
