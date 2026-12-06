//! On / off, identify, binding, illuminance / occupancy, endpoints and battery helpers.

use rhai::{Engine, Map};

use super::args::{access_value, reporting_config};
use crate::devices::exposes::access;
use crate::devices::extends::{self, ReportingConfig};
use crate::devices::script::RhaiResult;
use crate::devices::script::ScriptExtend;
use crate::devices::script::convert::{endpoint_map, endpoint_names, flag, strings};
use crate::devices::{Extend, converters};

/// On / off, identify and binding.
pub(super) fn register_basic(engine: &mut Engine) {
    engine.register_fn("ias_zone_alarm", |args: Map| -> RhaiResult<Extend> {
        let zone_type = args
            .get("zone_type")
            .map(ToString::to_string)
            .ok_or("ias_zone_alarm: missing zone_type")?;
        let attrs = args.get("zone_attributes").map(strings).unwrap_or_default();
        // `zoneStatusReporting: true | {min, max, change}` over MIN / MAX / 0
        let reporting = match args.get("zone_status_reporting") {
            None => None,
            Some(v) if v.as_bool() == Ok(false) => None,
            Some(v) => Some(reporting_config(
                Some(v),
                ReportingConfig {
                    min: 0,
                    max: 65000,
                    change: 0.0,
                },
            )?),
        };
        extends::ias_zone_alarm(&zone_type, attrs, reporting).map_err(|e| e.to_string().into())
    });
    // m.iasWarning({reversePayload, maxDuration: true | {min, max}})
    engine.register_fn("ias_warning", || extends::ias_warning(false, None));
    engine.register_fn("ias_warning", |m: Map| -> RhaiResult<Extend> {
        let number = |m: &Map, k: &str, default: f64| -> RhaiResult<f64> {
            m.get(k).map_or(Ok(default), |v| {
                v.as_float()
                    .or_else(|_| v.as_int().map(|i| i as f64))
                    .map_err(|_| format!("ias_warning: '{k}' must be a number").into())
            })
        };
        let max_duration = match m.get("max_duration") {
            None => None,
            Some(v) if v.as_bool() == Ok(false) => None,
            Some(v) if v.as_bool() == Ok(true) => Some((0.0, 65534.0)),
            Some(v) => {
                let r = v
                    .clone()
                    .try_cast::<Map>()
                    .ok_or("ias_warning: max_duration must be a bool or #{ min, max }")?;
                Some((number(&r, "min", 0.0)?, number(&r, "max", 65534.0)?))
            }
        };
        Ok(extends::ias_warning(
            flag(&m, "reverse_payload", false),
            max_duration,
        ))
    });
    engine.register_fn("on_off", || extends::on_off(true, true, None, None));
    engine.register_fn("on_off", |m: Map| {
        let description = m.get("description").map(ToString::to_string);
        let mut ext = extends::on_off(
            flag(&m, "power_on_behavior", true),
            flag(&m, "configure_reporting", true),
            description.as_deref(),
            endpoint_names(&m),
        );
        // skipDuplicateTransaction: fz.on_off_skip_duplicate_transaction
        if flag(&m, "skip_duplicate_transaction", false) {
            ext.from_zigbee[0] = converters::fz_on_off_skip_duplicate_transaction();
        }
        ext
    });
    // `...m.light(..).fromZigbee` / `.toZigbee`: an extend's converters without its exposes,
    // options or configure steps
    engine.register_fn("converters", |ext: Extend| Extend {
        from_zigbee: ext.from_zigbee,
        to_zigbee: ext.to_zigbee,
        responders: ext.responders,
        ..Default::default()
    });
    engine.register_fn("identify", || extends::identify(false, None));
    engine.register_fn("identify", |m: Map| {
        extends::identify(flag(&m, "is_sleepy", false), endpoint_names(&m))
    });
    engine.register_fn("bind_cluster", |c: &str| extends::bind_cluster(c));
    // m.bindCluster({cluster, clusterType, endpointNames}): binds on the named endpoints, else on
    // every endpoint with the cluster on that side
    engine.register_fn("bind_cluster", |m: Map| -> RhaiResult<Extend> {
        let cluster = m
            .get("cluster")
            .map(ToString::to_string)
            .ok_or("bind_cluster: missing 'cluster'")?;
        let endpoints = match m.get("endpoint_names") {
            Some(n) => crate::devices::EndpointSelector::Names(strings(n)),
            None if m.get("cluster_type").map(ToString::to_string).as_deref() == Some("output") => {
                crate::devices::EndpointSelector::OutputCluster(cluster.clone())
            }
            None => crate::devices::EndpointSelector::InputCluster(cluster.clone()),
        };
        Ok(Extend {
            configure: vec![crate::devices::Action::ForEachEndpoint {
                endpoints,
                actions: vec![crate::devices::Action::Zcl(
                    crate::devices::ZclAction::Bind {
                        endpoint: None,
                        cluster,
                    },
                )],
            }],
            ..Default::default()
        })
    });
    // an extend without its fromZigbee converters (herdsman `fzConvert: () => {}`)
    engine.register_fn("without_from_zigbee", |mut e: Extend| {
        e.from_zigbee.clear();
        e
    });
    // an extend without its toZigbee converters (`fromZigbee: [tuya.fz.datapoints]` without
    // `tuya.tz.datapoints`)
    engine.register_fn("without_to_zigbee", |mut e: Extend| {
        e.to_zigbee.clear();
        e
    });
    // m.illuminance({reporting}): default reporting 10 s / 1 h / 5
    const ILLUMINANCE_REPORTING: ReportingConfig = ReportingConfig {
        min: 10,
        max: 3600,
        change: 5.0,
    };
    engine.register_fn("illuminance", || {
        extends::illuminance(Some(ILLUMINANCE_REPORTING), access::STATE_GET)
    });
    engine.register_fn("illuminance", |m: Map| -> RhaiResult<Extend> {
        let reporting = match m.get("reporting") {
            Some(r) if r.is_map() => Some(reporting_config(Some(r), ILLUMINANCE_REPORTING)?),
            Some(r) if r.as_bool() == Ok(false) => None,
            _ => Some(ILLUMINANCE_REPORTING),
        };
        let ext =
            extends::illuminance(reporting, access_value(m.get("access"), access::STATE_GET)?);
        Ok(super::attributes::with_value_range(ext, &m))
    });
    // m.occupancy({reporting, reportingConfig, endpointNames})
    const OCCUPANCY_REPORTING: ReportingConfig = ReportingConfig {
        min: 0,
        max: 3600,
        change: 0.0,
    };
    engine.register_fn("occupancy", || {
        extends::occupancy(Some(OCCUPANCY_REPORTING), None)
    });
    engine.register_fn("occupancy", |m: Map| -> RhaiResult<Extend> {
        let reporting = if flag(&m, "reporting", true) {
            Some(reporting_config(
                m.get("reporting_config"),
                OCCUPANCY_REPORTING,
            )?)
        } else {
            None
        };
        Ok(extends::occupancy(reporting, endpoint_names(&m)))
    });
}

/// Endpoints of the definition and local extends.
pub(super) fn register_endpoints(engine: &mut Engine) {
    // m.deviceEndpoints({endpoints, multiEndpointSkip})
    engine.register_fn("device_endpoints", |m: Map| -> RhaiResult<Extend> {
        Ok(Extend {
            endpoints: Some(crate::devices::EndpointNames {
                map: endpoint_map(m.get("endpoints"))?,
                existing_only: false,
                multi_endpoint: true,
                skip: m
                    .get("multi_endpoint_skip")
                    .map(strings)
                    .unwrap_or_default(),
            }),
            ..Default::default()
        })
    });
    // a local modern extend: #{ exposes, device_exposes, options, from_zigbee, to_zigbee, configure }
    engine.register_fn("extend", |m: Map| ScriptExtend(m));
}

/// Battery helpers for script converters.
pub(super) fn register_battery_helpers(engine: &mut Engine) {
    engine.register_fn(
        "battery_voltage_to_percentage",
        |v: i64, min: i64, max: i64| {
            converters::battery_voltage_to_percentage(v as f64, min as f64, max as f64)
        },
    );
    engine.register_fn(
        "battery_voltage_to_percentage",
        |v: f64, min: i64, max: i64| {
            converters::battery_voltage_to_percentage(v, min as f64, max as f64)
        },
    );
}
