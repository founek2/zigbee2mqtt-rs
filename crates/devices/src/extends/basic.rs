//! Basic extends: `m.onOff()`, `m.identify()`, power source and binding quirks.

use serde_json::json;

use crate::converters::{
    cluster_command, fz_lighting_ballast_configuration, fz_on_off, fz_power_on_behavior, read,
    tz_ballast_config, tz_on_off, tz_power_on_behavior,
};
use crate::exposes::{Expose, access, presets};
use crate::extends::{ReportingConfig, expose_endpoints, setup_reporting};
use crate::{
    Action, ClusterSide, DeviceField, Extend, Fields, Payload, SetResult, ToZigbee, ZclAction,
};
use protocol::zcl::specific::{gen_identify, gen_poll_ctrl};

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
    let mut to_zigbee = vec![tz_on_off().with_endpoints(endpoint_names.clone())];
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
            endpoints: crate::EndpointSelector::InputCluster("genOnOff".into()),
            actions: setup_reporting(
                "genOnOff",
                "onOff",
                ReportingConfig {
                    min: 0,
                    max: 65000,
                    change: Some(1.0),
                },
                true,
            ),
        });
        if power_on_behavior {
            configure.push(Action::ForEachEndpoint {
                endpoints: crate::EndpointSelector::InputCluster("genOnOff".into()),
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
        field: DeviceField::PowerSource,
        value: json!(power_source),
        only_if: Some(json!("Unknown")),
    }
}

/// `m.forcePowerSource()`
pub fn force_power_source(power_source: &str) -> Extend {
    let configure = vec![Action::set_device_field(
        DeviceField::PowerSource,
        power_source,
    )];
    Extend {
        configure,
        ..Default::default()
    }
}

/// `m.quirkCheckinInterval()`
pub fn quirk_checkin_interval(seconds: u64) -> Extend {
    let configure = vec![Action::set_device_field(
        DeviceField::CheckinInterval,
        seconds,
    )];
    Extend {
        configure,
        ..Default::default()
    }
}

/// `m.linkQuality({reporting, attribute, reportingConfig})`: publishes the link quality of
/// genBasic messages (no expose: the application adds `linkquality`); with `reporting`, configure
/// reports `attribute` of genBasic so the device sends one regularly.
pub fn link_quality(reporting: Option<(&str, ReportingConfig)>) -> Extend {
    let configure = reporting
        .and_then(|(attribute, cfg)| {
            super::configure_for_reporting("genBasic", attribute, Some(cfg), access::GET, None)
        })
        .into_iter()
        .collect();
    Extend {
        from_zigbee: vec![crate::converters::fz_linkquality_from_basic()],
        configure,
        ..Default::default()
    }
}

/// `m.lightingBallast()`
pub fn lighting_ballast() -> Extend {
    let level = |name: &str, description: &str| {
        Expose::numeric(name, access::ALL)
            .with_value_min(1.into())
            .with_value_max(254.into())
            .with_description(description)
    };
    Extend {
        from_zigbee: vec![fz_lighting_ballast_configuration()],
        to_zigbee: vec![tz_ballast_config()],
        exposes: vec![
            level(
                "ballast_minimum_level",
                "Specifies the minimum light output of the ballast",
            ),
            level(
                "ballast_maximum_level",
                "Specifies the maximum light output of the ballast",
            ),
        ],
        configure: vec![super::configure_for_reading(
            "lightingBallastCfg",
            &["minLevel", "maxLevel"],
            None,
            None,
        )],
        ..Default::default()
    }
}

/// `m.quirkAddEndpointCluster({endpointID, inputClusters, outputClusters})`: records the
/// clusters on the endpoint (nothing when it doesn't exist).
pub fn quirk_add_endpoint_cluster(endpoint: u8, inputs: &[String], outputs: &[String]) -> Extend {
    let attach = |clusters: &[String], side| {
        clusters
            .iter()
            .map(move |c| Action::AttachCluster {
                endpoint,
                cluster: c.clone(),
                side,
            })
            .collect::<Vec<_>>()
    };
    let mut configure = attach(inputs, ClusterSide::Input);
    configure.extend(attach(outputs, ClusterSide::Output));
    Extend {
        configure,
        ..Default::default()
    }
}

/// `m.pollControl({longPollInterval, checkinInterval, endpointId})`: at configure and on every
/// announce, `setLongPollInterval` then the check-in interval, failures only logged.
pub fn poll_control(
    long_poll_interval: u32,
    checkin_interval: Option<u32>,
    endpoint: u8,
) -> Extend {
    let mut actions = vec![cluster_command(gen_poll_ctrl::SetLongPollInterval {
        new_long_poll_interval: long_poll_interval,
    })];
    if let Some(interval) = checkin_interval {
        actions.push(Action::Zcl(ZclAction::write(
            "genPollCtrl",
            vec![("checkinInterval".into(), None, json!(interval))],
        )));
    }
    let apply = Action::Optional(Box::new(Action::ForEachEndpoint {
        endpoints: crate::EndpointSelector::Ids(vec![endpoint]),
        actions,
    }));
    Extend {
        configure: vec![apply.clone()],
        on_event: vec![crate::EventHook::on_announce(vec![apply])],
        ..Default::default()
    }
}

/// `m.reconfigureReportingsOnDeviceAnnounce()`: on every announce, each configured reporting the
/// database records is requested again (a device that loses them with its power).
pub fn reconfigure_reportings_on_device_announce() -> Extend {
    Extend {
        on_event: vec![crate::EventHook::on_announce(vec![Action::Restore(
            crate::Restore::Reporting(None),
        )])],
        ..Default::default()
    }
}

/// `m.bindCluster({cluster, clusterType, endpointNames})`
pub fn bind_cluster(cluster: &str, side: ClusterSide, endpoint_names: Option<&[String]>) -> Extend {
    Extend {
        configure: vec![super::configure_for_binding(cluster, side, endpoint_names)],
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
    let to_zigbee = vec![
        ToZigbee::new(["identify"])
            .with_meta_options()
            .on_set(|_, _, set| {
                let secs = set.meta.options.get_f64("identify_timeout").unwrap_or(3.0) as u16;
                Ok(SetResult {
                    actions: vec![cluster_command(gen_identify::Identify {
                        identifytime: secs,
                    })],
                    state: Payload::new(),
                })
            })
            .with_options(vec![timeout])
            .with_endpoints(endpoint_names),
    ];
    Extend {
        exposes,
        to_zigbee,
        ..Default::default()
    }
}
