//! `zcl::` actions on the device record and its endpoints: clusters, IAS enrollment, fields.

use rhai::{Dynamic, FuncRegistration, Map, Module};

use super::options::Options;
use crate::script::RhaiResult;
use crate::script::convert::to_json;
use crate::{Action, ClusterSide, DeviceField};

pub(super) fn register(m: &mut Module) {
    for (name, side) in [
        ("attach_input_cluster", ClusterSide::Input),
        ("attach_output_cluster", ClusterSide::Output),
    ] {
        FuncRegistration::new(name).set_into_module(
            m,
            move |c: &str, o: Map| -> RhaiResult<Action> {
                let o = Options::new(name, &o, &[&["endpoint"]])?;
                Ok(Action::AttachCluster {
                    endpoint: o.endpoint()?.ok_or(format!("{name}: missing endpoint"))?,
                    cluster: c.into(),
                    side,
                })
            },
        );
    }
    FuncRegistration::new("ensure_ias_enrollment").set_into_module(
        m,
        |endpoint: i64| -> RhaiResult<Action> {
            u8::try_from(endpoint)
                .map(|endpoint| Action::EnsureIasEnrollment { endpoint })
                .map_err(|_| format!("invalid endpoint {endpoint}").into())
        },
    );
    // `device.endpoints.splice(device.endpoints.indexOf(device.getEndpoint(n)), 1); device.save()`
    FuncRegistration::new("remove_endpoint").set_into_module(
        m,
        |endpoint: i64| -> RhaiResult<Action> {
            u8::try_from(endpoint)
                .map(|endpoint| Action::RemoveEndpoint { endpoint })
                .map_err(|_| format!("invalid endpoint {endpoint}").into())
        },
    );
    // `for (const c of endpoint.configuredReportings) await endpoint.configureReporting(..)`: the
    // reportings recorded when the step runs, configured again; the first failure ends it
    FuncRegistration::new("restore_reporting")
        .set_into_module(m, || Action::Restore(crate::Restore::Reporting(None)));
    FuncRegistration::new("restore_reporting").set_into_module(
        m,
        |endpoint: i64| -> RhaiResult<Action> {
            u8::try_from(endpoint)
                .map(|endpoint| Action::Restore(crate::Restore::Reporting(Some(endpoint))))
                .map_err(|_| format!("invalid endpoint {endpoint}").into())
        },
    );
    // `endpoint.readReportingConfig(cluster, [{attribute}, ..])`: recorded as the device answers
    let read_reporting = |cluster: &str, attributes: rhai::Array, o: &Map| -> RhaiResult<Action> {
        let o = Options::new("read_reporting_config", o, &[&["endpoint"]])?;
        Ok(Action::Zcl(crate::ZclAction::ReadReportingConfig {
            endpoint: o.endpoint()?,
            cluster: cluster.into(),
            attributes: attributes
                .iter()
                .map(crate::script::convert::attr_name)
                .collect(),
        }))
    };
    FuncRegistration::new("read_reporting_config")
        .set_into_module(m, move |c: &str, a: rhai::Array| {
            read_reporting(c, a, &Map::new())
        });
    FuncRegistration::new("read_reporting_config")
        .set_into_module(m, move |c: &str, a: rhai::Array, o: Map| {
            read_reporting(c, a, &o)
        });
    FuncRegistration::new("set_power_source").set_into_module(m, |p: &str| {
        Action::set_device_field(DeviceField::PowerSource, p)
    });
    // `device.modelID = ..; device.save()`
    FuncRegistration::new("set_model_id").set_into_module(m, |id: &str| {
        Action::set_device_field(DeviceField::ModelId, id)
    });
    // `device.softwareBuildID = ..; device.save()`
    FuncRegistration::new("set_sw_build_id").set_into_module(m, |id: &str| {
        Action::set_device_field(DeviceField::SwBuildId, id)
    });
    // `meta.deviceExposesChanged()`
    FuncRegistration::new("exposes_changed").set_into_module(m, || Action::ExposesChanged);
    // `await device.interview()` / `device.interview(ignoreCache)`
    FuncRegistration::new("interview").set_into_module(m, || Action::Interview {
        ignore_cache: false,
    });
    FuncRegistration::new("interview")
        .set_into_module(m, |ignore_cache: bool| Action::Interview { ignore_cache });
    // `device.meta[key] = value; device.save()`
    FuncRegistration::new("set_device_meta").set_into_module(m, |key: &str, v: Dynamic| {
        Action::set_device_field(DeviceField::Meta(key.into()), to_json(&v))
    });
    // `if (device.powerSource === "Unknown") { device.powerSource = ..; device.save(); }`
    FuncRegistration::new("set_power_source_when_unknown").set_into_module(m, |p: &str| {
        crate::extends::set_power_source_when_unknown(p)
    });
}
