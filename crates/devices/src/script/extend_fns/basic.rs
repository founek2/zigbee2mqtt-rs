//! On / off, identify, binding, illuminance / occupancy, endpoints and battery helpers.

use rhai::{Engine, Map};

use super::args::{access_value, reporting_config};
use crate::exposes::access;
use crate::extends::{self, ReportingConfig};
use crate::script::RhaiResult;
use crate::script::ScriptExtend;
use crate::script::convert::{endpoint_map, endpoint_names, flag, opt_int, strings};
use crate::{ClusterSide, Extend, converters};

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
                    change: Some(0.0),
                },
            )?),
        };
        let manufacturer_zone_attributes = args
            .get("manufacturer_zone_attributes")
            .map(|a| {
                a.clone()
                    .into_typed_array::<Map>()
                    .map_err(|_| "ias_zone_alarm: manufacturer_zone_attributes must be maps")?
                    .iter()
                    .map(manufacturer_zone_attribute)
                    .collect::<RhaiResult<Vec<_>>>()
            })
            .transpose()?
            .unwrap_or_default();
        let endpoint_id = opt_int(&args, "endpoint_id", "ias_zone_alarm")?;
        extends::ias_zone_alarm(extends::IasZoneArgs {
            zone_type,
            zone_attributes: attrs,
            zone_status_reporting: reporting,
            description: args.get("description").map(ToString::to_string),
            invert_alarm: flag(&args, "invert_alarm", false),
            endpoint_id,
            alarm_timeout: flag(&args, "alarm_timeout", false),
            manufacturer_zone_attributes,
        })
        .map_err(|e| e.to_string().into())
    });
    // m.iasWarning({reversePayload, maxDuration: true | {min, max}})
    engine.register_fn("ias_warning", || extends::ias_warning(false, None));
    engine.register_fn("ias_warning", |m: Map| -> RhaiResult<Extend> {
        let number = |m: &Map, k: &str, default: f64| -> RhaiResult<f64> {
            m.get(k).map_or(Ok(default), |v| {
                crate::script::convert::number(v)
                    .ok_or_else(|| format!("ias_warning: '{k}' must be a number").into())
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
    engine.register_fn("generic_green_power", extends::generic_green_power);
    engine.register_fn("identify", || extends::identify(false, None));
    engine.register_fn("identify", |m: Map| {
        extends::identify(flag(&m, "is_sleepy", false), endpoint_names(&m))
    });
    engine.register_fn("bind_cluster", |c: &str| {
        extends::bind_cluster(c, ClusterSide::Input, None)
    });
    engine.register_fn("lighting_ballast", extends::lighting_ballast);
    // m.bindCluster({cluster, clusterType, endpointNames}): binds on the named endpoints, else on
    // every endpoint with the cluster on that side
    engine.register_fn("bind_cluster", |m: Map| -> RhaiResult<Extend> {
        let cluster = m
            .get("cluster")
            .map(ToString::to_string)
            .ok_or("bind_cluster: missing 'cluster'")?;
        let side = match m.get("cluster_type").map(ToString::to_string).as_deref() {
            None | Some("input") => ClusterSide::Input,
            Some("output") => ClusterSide::Output,
            Some(t) => return Err(format!("bind_cluster: unknown cluster_type '{t}'").into()),
        };
        Ok(extends::bind_cluster(
            &cluster,
            side,
            endpoint_names(&m).as_deref(),
        ))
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
    // an extend without its exposes (a local wrapper changing the exposes of an `m.*` result:
    // `without_exposes(ext)`, then an extend with the changed ones)
    engine.register_fn("without_exposes", |mut e: Extend| {
        e.exposes.clear();
        e
    });
    // `ext.exposes.find((e) => e.name === name)?.withLabel(label)` for each `name: label`; a
    // name the extend doesn't expose is skipped
    engine.register_fn("with_labels", |mut e: Extend, labels: Map| {
        for (name, label) in &labels {
            let found = (e.exposes.iter_mut()).find(|x| x.name.as_deref() == Some(name.as_str()));
            if let Some(x) = found {
                *x = std::mem::take(x).with_label(&label.to_string());
            }
        }
        e
    });
    // an extend without its configure steps (`{...m.binary(args), configure}` replacing them)
    engine.register_fn("without_configure", |mut e: Extend| {
        e.configure.clear();
        e
    });
    // exposes shown only when the device's softwareBuildID compares to `version` by `op` ("gt",
    // "gte", "lt", "lte"): `exposes = [(device) => !isDummyDevice(device) && device.softwareBuildID
    // && semver.valid(sw) && semver.gt(sw, version) ? [...] : []]`; `#{ loose: true }` for
    // `semver.*(.., true)`, `expose_on_dummy: true` to show them on the dummy device
    engine.register_fn(
        "when_sw_build",
        |ext: Extend, op: &str, version: &str, o: Map| -> RhaiResult<Extend> {
            use std::cmp::Ordering::{Equal, Greater, Less};
            let accepted: &'static [std::cmp::Ordering] = match op {
                "gt" => &[Greater],
                "gte" => &[Greater, Equal],
                "lt" => &[Less],
                "lte" => &[Less, Equal],
                _ => return Err(format!("when_sw_build: unknown comparison '{op}'").into()),
            };
            let loose = flag(&o, "loose", false);
            // `semver.gt(sw, version)` throws on an invalid version
            if !crate::semver::valid(version, loose) {
                return Err(format!("when_sw_build: Invalid Version: {version}").into());
            }
            let version = version.to_string();
            let predicate = std::sync::Arc::new(move |d: &model::database::DeviceRecord| {
                d.sw_build_id
                    .as_deref()
                    .and_then(|sw| crate::semver::compare_versions(sw, &version, loose))
                    .is_some_and(|o| accepted.contains(&o))
            });
            Ok(extends::with_conditional_expose(
                ext,
                predicate,
                flag(&o, "expose_on_dummy", false),
            ))
        },
    );
    // stuckatprototype `whenClusterPresent(cluster, extend)` → `when_cluster_present(ext, cluster)`
    engine.register_fn(
        "when_cluster_present",
        |ext: Extend, cluster: &str| -> RhaiResult<Extend> {
            let id = protocol::zcl::resolve_cluster(cluster)
                .ok_or_else(|| format!("when_cluster_present: unknown cluster '{cluster}'"))?;
            Ok(extends::when_cluster_present(ext, id))
        },
    );
    // `device.customReadResponse = (frame) => frame.isCluster(cluster)`: the device's reads of the
    // cluster get no answer
    engine.register_fn(
        "ignore_read_requests",
        |cluster: &str| -> RhaiResult<Extend> {
            let id = protocol::zcl::resolve_cluster(cluster)
                .ok_or_else(|| format!("ignore_read_requests: unknown cluster '{cluster}'"))?;
            Ok(Extend {
                read_response: Some(crate::CustomReadResponse::Ignore(id)),
                ..Extend::default()
            })
        },
    );
    // m.illuminance({reporting}): default reporting 10 s / 1 h / 5
    const ILLUMINANCE_REPORTING: ReportingConfig = ReportingConfig {
        min: 10,
        max: 3600,
        change: Some(5.0),
    };
    let illuminance = |reporting, access, endpoint_names, scale| {
        extends::illuminance(extends::IlluminanceArgs {
            reporting,
            access,
            endpoint_names,
            scale,
        })
    };
    engine.register_fn("illuminance", move || {
        illuminance(Some(ILLUMINANCE_REPORTING), access::STATE_GET, None, None)
    });
    // `scale: "raw"`: herdsman's `scale: (v) => v`, the attribute is in lux already; another
    // scale function is a closure `|v, meta| ..`
    engine.register_fn("illuminance", move |m: Map| -> RhaiResult<Extend> {
        let reporting = match m.get("reporting") {
            Some(r) if r.is_map() => Some(reporting_config(Some(r), ILLUMINANCE_REPORTING)?),
            Some(r) if r.as_bool() == Ok(false) => None,
            _ => Some(ILLUMINANCE_REPORTING),
        };
        let scale = super::attributes::scale_fn(&m, "illuminance")?;
        let access = access_value(m.get("access"), access::STATE_GET)?;
        let ext = illuminance(reporting, access, endpoint_names(&m), scale);
        Ok(super::attributes::with_value_range(ext, &m))
    });
    // m.occupancy({reporting, reportingConfig, pirConfig, endpointNames})
    const OCCUPANCY_REPORTING: ReportingConfig = ReportingConfig {
        min: 0,
        max: 3600,
        change: Some(0.0),
    };
    engine.register_fn("occupancy", || {
        extends::occupancy(
            extends::OccupancyReporting::Report(OCCUPANCY_REPORTING),
            &[],
            None,
        )
    });
    engine.register_fn("occupancy", |m: Map| -> RhaiResult<Extend> {
        let config = m.get("reporting_config");
        let reporting = if !flag(&m, "reporting", true) {
            extends::OccupancyReporting::Off
        } else if config.is_some_and(|c| c.as_bool() == Ok(false)) {
            extends::OccupancyReporting::ReadOnly
        } else {
            extends::OccupancyReporting::Report(reporting_config(config, OCCUPANCY_REPORTING)?)
        };
        let pir_config = m.get("pir_config").map(strings).unwrap_or_default();
        Ok(extends::occupancy(
            reporting,
            &pir_config,
            endpoint_names(&m),
        ))
    });
}

/// Endpoints of the definition and local extends.
pub(super) fn register_endpoints(engine: &mut Engine) {
    // m.deviceEndpoints({endpoints, multiEndpointSkip})
    engine.register_fn("device_endpoints", |m: Map| -> RhaiResult<Extend> {
        Ok(Extend {
            endpoints: Some(crate::EndpointNames {
                map: endpoint_map(m.get("endpoints"))?,
                existing_only: false,
                multi_endpoint: true,
                skip: m
                    .get("multi_endpoint_skip")
                    .map(strings)
                    .unwrap_or_default(),
                ..Default::default()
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
    // a named curve of herdsman's `batteryVoltageToPercentage` ("3V_2100", "3V_1500_2800")
    fn on_curve(v: f64, curve: &str) -> RhaiResult<i64> {
        let curve = converters::VoltageToPercentage::named(curve)
            .ok_or_else(|| format!("battery_voltage_to_percentage: unknown curve '{curve}'"))?;
        Ok(curve.percentage(v))
    }
    engine.register_fn("battery_voltage_to_percentage", on_curve);
    #[expect(clippy::cast_precision_loss, reason = "a voltage in mV")]
    engine.register_fn("battery_voltage_to_percentage", |v: i64, curve: &str| {
        on_curve(v as f64, curve)
    });
}

/// A `manufacturer_zone_attributes` entry: `#{ name, bit, value_on, value_off, description,
/// entity_category }`.
fn manufacturer_zone_attribute(m: &Map) -> RhaiResult<extends::ManufacturerZoneAttribute> {
    let text = |k: &str| m.get(k).map(ToString::to_string);
    let value = |k: &str| {
        m.get(k)
            .map(crate::script::convert::to_json)
            .ok_or_else(|| format!("manufacturer_zone_attributes: missing '{k}'"))
    };
    Ok(extends::ManufacturerZoneAttribute {
        name: text("name").ok_or("manufacturer_zone_attributes: missing 'name'")?,
        bit: m
            .get("bit")
            .and_then(|b| b.as_int().ok())
            .and_then(|b| u32::try_from(b).ok())
            .filter(|b| *b < 16)
            .ok_or("manufacturer_zone_attributes: invalid 'bit'")?,
        value_on: value("value_on")?,
        value_off: value("value_off")?,
        description: text("description").unwrap_or_default(),
        entity_category: text("entity_category"),
    })
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use crate::{DeviceStore, Extend};

    /// herdsman `batteryVoltageToPercentage(2900, "3V_2100")` is 42; an unknown curve is an error.
    #[test]
    fn named_voltage_curves() {
        let (engine, _) = crate::script::engine(Arc::new(DeviceStore::default()));
        let p = engine.eval::<i64>(r#"battery_voltage_to_percentage(2900.0, "3V_2100")"#);
        assert_eq!(p.unwrap(), 42);
        let err = engine
            .eval::<i64>(r#"battery_voltage_to_percentage(2900.0, "3V")"#)
            .unwrap_err();
        assert!(
            err.to_string()
                .contains("battery_voltage_to_percentage: unknown curve '3V'"),
            "{err}"
        );
    }

    /// `semver.gt(sw, version)` throws `Invalid Version` for an invalid version: an error when
    /// the script loads instead of exposes that are never shown.
    #[test]
    fn when_sw_build_checks_the_version() {
        let (engine, _) = crate::script::engine(Arc::new(DeviceStore::default()));
        let script = |version: &str, loose: bool| {
            format!(r#"when_sw_build(identify(), "gt", "{version}", #{{ loose: {loose} }})"#)
        };
        assert!(engine.eval::<Extend>(&script("3.4.0", false)).is_ok());
        let err = engine
            .eval::<Extend>(&script("3.4", false))
            .err()
            .expect("an invalid version");
        assert!(
            err.to_string()
                .contains("when_sw_build: Invalid Version: 3.4"),
            "{err}"
        );
        // valid only in loose mode
        assert!(engine.eval::<Extend>(&script("3.04.0", false)).is_err());
        assert!(engine.eval::<Extend>(&script("3.04.0", true)).is_ok());
    }
}
