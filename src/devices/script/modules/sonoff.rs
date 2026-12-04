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
    register_thermostat(&mut m);
    register_irrigation(&mut m);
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
    FuncRegistration::new("remote_sensor_data")
        .set_into_module(&mut m, vendors::sonoff::remote_sensor_data);
    FuncRegistration::new("current_weather_info_02ul")
        .set_into_module(&mut m, vendors::sonoff::current_weather_info_02ul);
    FuncRegistration::new("cyclic_timed_irrigation").set_into_module(&mut m, || {
        vendors::sonoff::cyclic_irrigation(vendors::sonoff::Cyclic::Timed)
    });
    FuncRegistration::new("cyclic_quantitative_irrigation").set_into_module(&mut m, || {
        vendors::sonoff::cyclic_irrigation(vendors::sonoff::Cyclic::Quantitative)
    });
    FuncRegistration::new("tz_on_off_fixed_on_time")
        .set_into_module(&mut m, vendors::sonoff::tz_on_off_fixed_on_time);
    // swvznGenTimeCompatResponse(): genTime read requests answered with DST start / end 0
    FuncRegistration::new("swvzn_gen_time_compat_response").set_into_module(&mut m, || Extend {
        time_response: Some(crate::devices::TimeResponse::ZeroDst),
        ..Default::default()
    });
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

/// A native extend without arguments.
type Plain = fn() -> Extend;

/// The TRV-ZBT / TRV-ZBL / TP-WGZBA extends (`vendors::sonoff::thermostat`); the ones both
/// families have take the model they are for, `"TRV-ZBT"` or `"TP-WGZBA"`.
fn register_thermostat(m: &mut Module) {
    use crate::devices::vendors::sonoff::thermostat::{self as t, Panel};
    type PerPanel = fn(Panel) -> Extend;
    let per_panel: [(&str, PerPanel); 6] = [
        ("thermostat_weekly_schedule", t::weekly_schedule),
        (
            "thermostat_read_schedule_on_configure",
            t::read_schedule_on_configure,
        ),
        ("thermostat_temporary_mode", t::temporary_mode),
        (
            "thermostat_temperature_control_history",
            t::temperature_control_history,
        ),
        ("thermostat_hvac_notification", t::hvac_notification),
        ("remote_temperature_source", t::remote_temperature_source),
    ];
    for (name, f) in per_panel {
        FuncRegistration::new(name).set_into_module(m, move |panel: &str| -> RhaiResult<Extend> {
            Ok(f(panel.parse::<Panel>().map_err(|e| e.to_string())?))
        });
    }
    let plain: [(&str, Plain); 8] = [
        ("trvzbt_fault_code", t::fault_code),
        (
            "motor_travel_calibration_status",
            t::motor_travel_calibration_status,
        ),
        ("trvzbt_bluetooth_pairing", t::bluetooth_pairing),
        (
            "trvzbt_remote_temperature_linkage",
            t::remote_temperature_linkage,
        ),
        ("tp_wgzba_temperature_hysteresis", t::temperature_hysteresis),
        ("tp_wgzba_relay_output", t::relay_output),
        ("tp_wgzba_factory_reset", t::factory_reset),
        ("tp_wgzba_ntc_temperature", t::ntc_temperature),
    ];
    for (name, f) in plain {
        FuncRegistration::new(name).set_into_module(m, f);
    }
    // tpWgzbaTimePeriod(key, attribute, description)
    FuncRegistration::new("tp_wgzba_time_period").set_into_module(
        m,
        |key: &str, attribute: &str, description: &str| -> RhaiResult<Extend> {
            t::time_period(key, attribute, description).map_err(|e| e.to_string().into())
        },
    );
}

/// The SWV-ZF / SWV-ZN irrigation extends (`vendors::sonoff::irrigation`); `endpoint_names` is
/// herdsman's optional `endpointNames` argument.
fn register_irrigation(m: &mut Module) {
    use crate::devices::vendors::sonoff as s;
    let names = |o: &Map| o.get("endpoint_names").map(strings);
    let flow = |o: &Map| flag(o, "has_flow_meter", false);
    let plain: [(&str, Plain); 5] = [
        ("rain_delay", s::rain_delay),
        ("rain_delay_end_datetime", s::rain_delay_end_datetime),
        (
            "seasonal_watering_adjustment",
            s::seasonal_watering_adjustment,
        ),
        ("valve_alarm_settings", s::valve_alarm_settings),
        ("water_flow_unit", s::water_flow_unit),
    ];
    for (name, f) in plain {
        FuncRegistration::new(name).set_into_module(m, f);
    }
    FuncRegistration::new("valve_abnormal_state").set_into_module(m, move |o: Map| {
        s::valve_abnormal_state(flag(&o, "dual_channel", false))
    });
    FuncRegistration::new("manual_default_settings")
        .set_into_module(m, move |o: Map| s::manual_default_settings(flow(&o)));
    FuncRegistration::new("irrigation_plan_settings_and_report")
        .set_into_module(m, move |o: Map| {
            s::irrigation_plan_settings_and_report(flow(&o), names(&o))
        });
    FuncRegistration::new("irrigation_plan_remove")
        .set_into_module(m, move |o: Map| s::irrigation_plan_remove(names(&o)));
    FuncRegistration::new("irrigation_plan_removed_report").set_into_module(m, move |o: Map| {
        s::irrigation_plan_removed_report(names(&o))
    });
    FuncRegistration::new("irrigation_schedule_status").set_into_module(m, move |o: Map| {
        s::irrigation_schedule_status(flow(&o), names(&o))
    });
    FuncRegistration::new("read_swvzf_record").set_into_module(m, move |o: Map| {
        s::read_swvzf_record(flow(&o), flag(&o, "dual_channel", false))
    });
}

fn number(d: &Dynamic) -> f64 {
    d.as_float()
        .ok()
        .or_else(|| d.as_int().ok().map(|i| i as f64))
        .unwrap_or(f64::NAN)
}
