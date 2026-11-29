//! `sonoff::*`: SONOFF eWeLink cluster extends.

use std::sync::Arc;

use rhai::{Array, FuncRegistration, Map, Module};

use crate::devices::script::convert::to_json;
use crate::devices::script::{RhaiResult, strings};
use crate::devices::{Extend, extends, vendors};

pub(in crate::devices::script) fn sonoff_module() -> Module {
    let mut m = Module::new();
    m.set_var(
        "MANUFACTURER_CODE",
        i64::from(vendors::sonoff::MANUFACTURER_CODE),
    );
    m.set_var("CLUSTER", vendors::sonoff::CLUSTER);
    FuncRegistration::new("ewelink_cluster")
        .set_into_module(&mut m, vendors::sonoff::ewelink_cluster);
    FuncRegistration::new("external_switch_trigger_mode").set_into_module(&mut m, || {
        vendors::sonoff::external_switch_trigger_mode(None, None)
    });
    FuncRegistration::new("external_switch_trigger_mode").set_into_module(&mut m, |a: Map| {
        vendors::sonoff::external_switch_trigger_mode(
            a.get("values").map(strings),
            a.get("endpoint_names").map(strings),
        )
    });
    FuncRegistration::new("detach_relay_mode_control").set_into_module(&mut m, |n: i64| {
        vendors::sonoff::detach_relay_mode_control(u8::try_from(n).unwrap_or(0))
    });
    FuncRegistration::new("programmable_stepper_sequence").set_into_module(&mut m, |s: Array| {
        vendors::sonoff::programmable_stepper_sequence(s.iter().map(ToString::to_string).collect())
    });
    FuncRegistration::new("temperature_humidity_calculated_values").set_into_module(
        &mut m,
        vendors::sonoff::temperature_humidity_calculated_values,
    );
    FuncRegistration::new("fault_code_mini_zb1gs")
        .set_into_module(&mut m, vendors::sonoff::fault_code_mini_zb1gs);
    FuncRegistration::new("fault_code_mini_zb1gsp").set_into_module(&mut m, |a: Map| {
        vendors::sonoff::fault_code_mini_zb1gsp(
            a.get("has_switch")
                .and_then(|v| v.as_bool().ok())
                .unwrap_or(false),
        )
    });
    FuncRegistration::new("detach_relay_action_event")
        .set_into_module(&mut m, vendors::sonoff::detach_relay_action_event);
    FuncRegistration::new("occupancy_zone_enable").set_into_module(
        &mut m,
        |zones: i64, step: f64, merge: bool| {
            vendors::sonoff::occupancy_zone_enable(u32::try_from(zones).unwrap_or(0), step, merge)
        },
    );
    FuncRegistration::new("spatial_learning")
        .set_into_module(&mut m, vendors::sonoff::spatial_learning);
    FuncRegistration::new("ewelink_battery")
        .set_into_module(&mut m, vendors::sonoff::ewelink_battery);
    FuncRegistration::new("ewelink_action")
        .set_into_module(&mut m, vendors::sonoff::ewelink_action);
    // withConditionalExpose(extend, firmwareSupportFeaturesVersion(version, type, {modelID}),
    //     {exposeOnDummy})
    FuncRegistration::new("when_firmware").set_into_module(
        &mut m,
        |ext: Extend, version: &str, o: Map| -> RhaiResult<Extend> {
            let (higher, model) = firmware_gate(&o)?;
            let version = version.to_string();
            let predicate = Arc::new(move |d: &crate::database::DeviceRecord| {
                vendors::sonoff::firmware_supports(d, &version, higher, model.as_deref())
            });
            Ok(extends::with_conditional_expose(
                ext,
                predicate,
                o.get("expose_on_dummy")
                    .and_then(|v| v.as_bool().ok())
                    .unwrap_or(true),
            ))
        },
    );
    // `if (firmwareSupportFeaturesVersion(version, type, {modelID})(device)) { ...actions }`
    FuncRegistration::new("if_firmware").set_into_module(
        &mut m,
        |version: &str, o: Map, actions: Array| -> RhaiResult<crate::devices::Action> {
            let (higher, model_id) = firmware_gate(&o)?;
            let actions = actions
                .into_iter()
                .map(|a| {
                    a.try_cast::<crate::devices::Action>()
                        .ok_or_else(|| "if_firmware: expected actions".into())
                })
                .collect::<RhaiResult<Vec<_>>>()?;
            Ok(crate::devices::Action::IfFirmware {
                version: version.into(),
                higher,
                model_id,
                actions,
            })
        },
    );
    // withConditionalEnumValues(extend, gatedValues, firmwareSupportFeaturesVersion(..))
    FuncRegistration::new("when_firmware_values").set_into_module(
        &mut m,
        |ext: Extend, gated: Array, version: &str, o: Map| -> RhaiResult<Extend> {
            let (higher, model) = firmware_gate(&o)?;
            let version = version.to_string();
            let predicate = Arc::new(move |d: &crate::database::DeviceRecord| {
                vendors::sonoff::firmware_supports(d, &version, higher, model.as_deref())
            });
            Ok(extends::with_conditional_enum_values(
                ext,
                gated.iter().map(to_json).collect(),
                predicate,
            ))
        },
    );
    FuncRegistration::new("inching_control_set").set_into_module(&mut m, || {
        vendors::sonoff::inching_control_set(3599.5, None)
    });
    FuncRegistration::new("inching_control_set").set_into_module(&mut m, |t: f64| {
        vendors::sonoff::inching_control_set(t, None)
    });
    // inchingControlSet({endpointNames}, maxTime)
    FuncRegistration::new("inching_control_set").set_into_module(&mut m, |a: Map| {
        let max = a
            .get("max_time")
            .and_then(|v| {
                v.as_float()
                    .ok()
                    .or_else(|| v.as_int().ok().map(|i| i as f64))
            })
            .unwrap_or(3599.5);
        vendors::sonoff::inching_control_set(max, a.get("endpoint_names").map(strings))
    });
    FuncRegistration::new("external_switch_actions").set_into_module(
        &mut m,
        |args: Map| -> RhaiResult<Extend> {
            let version = args
                .get("min_version")
                .map(ToString::to_string)
                .ok_or("external_switch_actions: missing min_version")?;
            let model = args.get("model_id").map(ToString::to_string);
            Ok(vendors::sonoff::external_switch_actions(
                &version,
                model.as_deref(),
            ))
        },
    );
    m
}

/// `#{ type: "higher" | "lower", model_id }` of a firmware gate.
fn firmware_gate(o: &Map) -> RhaiResult<(bool, Option<String>)> {
    let higher = match o.get("type").map(ToString::to_string).as_deref() {
        None | Some("higher") => true,
        Some("lower") => false,
        Some(other) => return Err(format!("firmware gate: unknown type '{other}'").into()),
    };
    Ok((higher, o.get("model_id").map(ToString::to_string)))
}
