//! `sonoff::*`: SONOFF eWeLink cluster extends.

use std::sync::Arc;

use rhai::{Array, Dynamic, FuncRegistration, Map, Module};

use crate::devices::script::convert::{attr_name, flag, to_json};
use crate::devices::script::{RhaiResult, strings};
use crate::devices::{Action, Extend, extends, vendors};

pub(in crate::devices::script) fn sonoff_module() -> Module {
    let mut m = Module::new();
    m.set_var(
        "MANUFACTURER_CODE",
        i64::from(vendors::sonoff::MANUFACTURER_CODE),
    );
    m.set_var("CLUSTER", vendors::sonoff::CLUSTER);
    FuncRegistration::new("weekly_schedule")
        .set_into_module(&mut m, vendors::sonoff::weekly_schedule);
    FuncRegistration::new("ewelink_cluster")
        .set_into_module(&mut m, vendors::sonoff::ewelink_cluster);
    register_energy(&mut m);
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
    FuncRegistration::new("snzb02dr2_remote_source")
        .set_into_module(&mut m, vendors::sonoff::snzb02dr2_remote_source);
    FuncRegistration::new("ewelink_battery")
        .set_into_module(&mut m, vendors::sonoff::ewelink_battery);
    FuncRegistration::new("ewelink_action")
        .set_into_module(&mut m, vendors::sonoff::ewelink_action);
    // withConditionalExpose(extend, firmwareSupportFeaturesVersion(version, type, {modelID}),
    //     {exposeOnDummy}); `not: true` for a gate that is the negation of one
    //     (`(device) => !firmwareSupportFeaturesVersion(..)(device)`)
    FuncRegistration::new("when_firmware").set_into_module(
        &mut m,
        |ext: Extend, version: &str, o: Map| -> RhaiResult<Extend> {
            let (higher, model) = firmware_gate(&o)?;
            let negate = o.get("not").and_then(|v| v.as_bool().ok()).unwrap_or(false);
            let version = version.to_string();
            let predicate = Arc::new(move |d: &crate::database::DeviceRecord| {
                d.firmware_supports(&version, higher, model.as_deref()) != negate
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
    FuncRegistration::new("if_firmware")
        .set_into_module(&mut m, |version: &str, o: Map, actions: Array| {
            if_firmware(version, &o, actions, Array::new())
        });
    // `... } else { ...otherwise }`
    FuncRegistration::new("if_firmware").set_into_module(
        &mut m,
        |version: &str, o: Map, actions: Array, otherwise: Array| {
            if_firmware(version, &o, actions, otherwise)
        },
    );
    // withConditionalEnumValues(extend, gatedValues, firmwareSupportFeaturesVersion(..))
    FuncRegistration::new("when_firmware_values").set_into_module(
        &mut m,
        |ext: Extend, gated: Array, version: &str, o: Map| -> RhaiResult<Extend> {
            let (higher, model) = firmware_gate(&o)?;
            let version = version.to_string();
            let predicate = Arc::new(move |d: &crate::database::DeviceRecord| {
                d.firmware_supports(&version, higher, model.as_deref())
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

fn if_firmware(version: &str, o: &Map, actions: Array, otherwise: Array) -> RhaiResult<Action> {
    let (higher, model_id) = firmware_gate(o)?;
    let cast = |list: Array| {
        list.into_iter()
            .map(|a| {
                a.try_cast::<Action>()
                    .ok_or_else(|| "if_firmware: expected actions".into())
            })
            .collect::<RhaiResult<Vec<_>>>()
    };
    Ok(Action::IfFirmware {
        version: version.into(),
        higher,
        model_id,
        actions: cast(actions)?,
        otherwise: cast(otherwise)?,
    })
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

/// The power monitoring plug extends and converters (`vendors::sonoff_energy`).
fn register_energy(m: &mut Module) {
    use crate::devices::vendors::sonoff::energy;
    FuncRegistration::new("overload_protection").set_into_module(
        m,
        |power: Dynamic, current: Dynamic| {
            energy::overload_protection(number(&power), number(&current))
        },
    );
    FuncRegistration::new("clear_consumption_history")
        .set_into_module(m, energy::clear_consumption_history);
    FuncRegistration::new("read_consumption_record")
        .set_into_module(m, energy::read_consumption_record);
    FuncRegistration::new("read_record_with_multi_consumption")
        .set_into_module(m, || energy::read_record_with_multi_consumption(false));
    FuncRegistration::new("read_record_with_multi_consumption").set_into_module(m, |o: Map| {
        energy::read_record_with_multi_consumption(flag(&o, "with_cost", false))
    });
    FuncRegistration::new("local_fast_scene_configuration").set_into_module(m, |o: Map| {
        vendors::sonoff::local_fast_scene_configuration(flag(&o, "has_switch", false))
    });
    FuncRegistration::new("fz_on_off_clear_electricity")
        .set_into_module(m, energy::fz_on_off_clear_electricity);
    FuncRegistration::new("fz_total_energy_consumption")
        .set_into_module(m, energy::fz_total_energy_consumption);
    // readAttributesInBatches(cluster, attributes, endpoint)
    FuncRegistration::new("read_attributes_in_batches").set_into_module(
        m,
        |cluster: &str, attributes: Array| Action::ReadInBatches {
            endpoint: None,
            cluster: cluster.into(),
            attributes: attributes.iter().map(attr_name).collect(),
        },
    );
}

fn number(d: &Dynamic) -> f64 {
    d.as_float()
        .ok()
        .or_else(|| d.as_int().ok().map(|i| i as f64))
        .unwrap_or(f64::NAN)
}
