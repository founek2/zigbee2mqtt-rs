//! `fz::*` / `tz::*`: the native converters.

use rhai::{Array, FuncRegistration, Map, Module};

use crate::script::RhaiResult;
use crate::script::convert::{flag, opt_f64};
use crate::script::extend_fns::cover_meta;
use crate::{FromZigbee, converters, light};

/// herdsman's `convert: () => { delete msg.data.x; }`: `fz::remove_attributes(cluster, types,
/// attributes)` takes the attributes out of the message for the converters after it.
fn remove_attributes(cluster: &str, types: Array, attributes: Array) -> RhaiResult<FromZigbee> {
    let types = (types.iter())
        .map(|t| t.to_string().parse::<crate::MessageType>())
        .collect::<Result<_, _>>()
        .map_err(|e| format!("fz::remove_attributes: {e}"))?;
    Ok(FromZigbee {
        cluster: cluster.into(),
        types,
        options: vec![],
        convert: crate::FzImpl::RemoveAttributes(
            attributes.iter().map(ToString::to_string).collect(),
        ),
    })
}

pub(in crate::script) fn fz_module() -> Module {
    let mut m = Module::new();
    FuncRegistration::new("on_off").set_into_module(&mut m, converters::fz_on_off);
    FuncRegistration::new("brightness").set_into_module(&mut m, light::fz_level_brightness);
    FuncRegistration::new("color_colortemp").set_into_module(&mut m, light::fz_color_colortemp);
    // legacy command converters (action, postfixed, action_group)
    {
        use crate::extends as x;
        for (name, cluster, command, action) in [
            ("command_on", "genOnOff", "on", "on"),
            ("command_off", "genOnOff", "off", "off"),
            (
                "command_off_with_effect",
                "genOnOff",
                "offWithEffect",
                "off",
            ),
        ] {
            FuncRegistration::new(name).set_into_module(&mut m, move || {
                x::fz_command_action(cluster, command, action)
            });
        }
        FuncRegistration::new("command_recall")
            .set_into_module(&mut m, || x::fz_command_scene("recall"));
        FuncRegistration::new("command_store")
            .set_into_module(&mut m, || x::fz_command_scene("store"));
        FuncRegistration::new("command_move_to_level")
            .set_into_module(&mut m, || x::level_ctrl_converters().swap_remove(0));
        FuncRegistration::new("command_step")
            .set_into_module(&mut m, || x::level_ctrl_converters().swap_remove(2));
        // the moves publish simulated brightness from a timer: converter + responder
        for (name, i) in [("command_move", 1), ("command_stop", 3)] {
            FuncRegistration::new(name).set_into_module(&mut m, move || crate::Extend {
                from_zigbee: vec![x::level_ctrl_converters().swap_remove(i)],
                responders: vec![x::brightness_move_responder()],
                ..Default::default()
            });
        }
    }
    FuncRegistration::new("remove_attributes").set_into_module(&mut m, remove_attributes);
    FuncRegistration::new("thermostat")
        .set_into_module(&mut m, || converters::thermostat::fz_thermostat(false));
    FuncRegistration::new("thermostat_weekly_schedule")
        .set_into_module(&mut m, converters::thermostat::fz_weekly_schedule);
    FuncRegistration::new("hvac_user_interface")
        .set_into_module(&mut m, converters::thermostat::fz_hvac_user_interface);
    FuncRegistration::new("fan").set_into_module(&mut m, converters::thermostat::fz_fan);
    // meta.thermostat.dontMapPIHeatingDemand
    FuncRegistration::new("thermostat").set_into_module(&mut m, |o: Map| {
        converters::thermostat::fz_thermostat(flag(&o, "dont_map_pi_heating_demand", false))
    });
    FuncRegistration::new("cover_position_tilt").set_into_module(&mut m, || {
        crate::extends::fz_cover_position_tilt(Default::default())
    });
    FuncRegistration::new("cover_position_tilt").set_into_module(&mut m, |o: Map| {
        crate::extends::fz_cover_position_tilt(cover_meta(&o))
    });
    FuncRegistration::new("on_off_skip_duplicate_transaction")
        .set_into_module(&mut m, converters::fz_on_off_skip_duplicate_transaction);
    FuncRegistration::new("electrical_measurement")
        .set_into_module(&mut m, converters::fz_electrical_measurement);
    FuncRegistration::new("metering").set_into_module(&mut m, converters::fz_metering);
    FuncRegistration::new("device_temperature")
        .set_into_module(&mut m, converters::fz_device_temperature);
    FuncRegistration::new("temperature").set_into_module(&mut m, converters::fz_temperature);
    FuncRegistration::new("humidity").set_into_module(&mut m, converters::fz_humidity);
    FuncRegistration::new("pressure").set_into_module(&mut m, converters::fz_pressure);
    FuncRegistration::new("occupancy_with_timeout")
        .set_into_module(&mut m, converters::occupancy_with_timeout);
    FuncRegistration::new("occupancy").set_into_module(&mut m, converters::fz_occupancy);
    FuncRegistration::new("ias_occupancy_alarm_1_with_timeout")
        .set_into_module(&mut m, converters::ias_occupancy_alarm_1_with_timeout);
    FuncRegistration::new("ias_vibration_alarm_1_with_timeout")
        .set_into_module(&mut m, converters::ias_vibration_alarm_1_with_timeout);
    FuncRegistration::new("ias_ace_occupancy_with_timeout")
        .set_into_module(&mut m, converters::ias_ace_occupancy_with_timeout);
    FuncRegistration::new("identify").set_into_module(&mut m, converters::fz_identify);
    FuncRegistration::new("level_config").set_into_module(&mut m, light::fz_level_config);
    FuncRegistration::new("lighting_ballast_configuration")
        .set_into_module(&mut m, converters::fz_lighting_ballast_configuration);
    FuncRegistration::new("ias_smoke_alarm_1")
        .set_into_module(&mut m, converters::fz_ias_smoke_alarm_1);
    // the color commands of remotes (`m.commandsColorCtrl`)
    for (name, converter) in crate::extends::fz_color_commands() {
        FuncRegistration::new(name).set_into_module(&mut m, move || converter.clone());
    }
    FuncRegistration::new("command_toggle").set_into_module(&mut m, converters::fz_command_toggle);
    FuncRegistration::new("linkquality_from_basic")
        .set_into_module(&mut m, converters::fz_linkquality_from_basic);
    FuncRegistration::new("ewelink_action").set_into_module(&mut m, converters::fz_ewelink_action);
    FuncRegistration::new("co2").set_into_module(&mut m, converters::fz_co2);
    FuncRegistration::new("soil_moisture").set_into_module(&mut m, converters::fz_soil_moisture);
    FuncRegistration::new("meter_identification")
        .set_into_module(&mut m, converters::fz_meter_identification);
    FuncRegistration::new("power_source").set_into_module(&mut m, converters::fz_power_source);
    FuncRegistration::new("occupancy_timeout")
        .set_into_module(&mut m, converters::fz_occupancy_timeout);
    FuncRegistration::new("hw_version").set_into_module(&mut m, converters::fz_hw_version);
    FuncRegistration::new("command_on_state")
        .set_into_module(&mut m, || converters::fz_command_state(true));
    FuncRegistration::new("command_off_state")
        .set_into_module(&mut m, || converters::fz_command_state(false));
    FuncRegistration::new("curtain_position_analog_output")
        .set_into_module(&mut m, converters::fz_curtain_position_analog_output);
    FuncRegistration::new("on_off_force_multiendpoint")
        .set_into_module(&mut m, converters::fz_on_off_force_multiendpoint);
    FuncRegistration::new("fan_speed").set_into_module(&mut m, converters::fz_fan_speed);
    FuncRegistration::new("cover_position_via_brightness")
        .set_into_module(&mut m, converters::fz_cover_position_via_brightness);
    FuncRegistration::new("cover_state_via_onoff")
        .set_into_module(&mut m, converters::fz_cover_state_via_onoff);
    for command in ["open", "close", "stop"] {
        FuncRegistration::new(format!("command_cover_{command}"))
            .set_into_module(&mut m, move || crate::extends::fz_command_cover(command));
    }
    for command in ["emergency", "panic"] {
        FuncRegistration::new(format!("command_{command}"))
            .set_into_module(&mut m, move || crate::extends::fz_command_ias_ace(command));
    }
    FuncRegistration::new("command_arm")
        .set_into_module(&mut m, || converters::fz_command_arm(false));
    FuncRegistration::new("command_arm_with_transaction")
        .set_into_module(&mut m, || converters::fz_command_arm(true));
    FuncRegistration::new("command_status_change_notification_action").set_into_module(
        &mut m,
        converters::fz_command_status_change_notification_action,
    );
    FuncRegistration::new("power_on_behavior")
        .set_into_module(&mut m, converters::fz_power_on_behavior);
    FuncRegistration::new("lock").set_into_module(&mut m, crate::extends::fz_lock);
    FuncRegistration::new("lock_operation_event")
        .set_into_module(&mut m, crate::extends::fz_lock_operation_event);
    FuncRegistration::new("lock_programming_event")
        .set_into_module(&mut m, crate::extends::fz_lock_programming_event);
    // a converter that sends `getPinCode`: a responder, in `from_zigbee` as an extend
    FuncRegistration::new("lock_programming_event_read_pincode").set_into_module(&mut m, || {
        crate::Extend {
            responders: vec![crate::extends::lock_programming_event_read_pincode()],
            ..Default::default()
        }
    });
    FuncRegistration::new("lock_set_pin_code_response")
        .set_into_module(&mut m, crate::extends::fz_lock_set_pin_code_response);
    FuncRegistration::new("lock_pin_code_response")
        .set_into_module(&mut m, crate::extends::fz_lock_pin_code_response);
    FuncRegistration::new("lock_user_status_response")
        .set_into_module(&mut m, crate::extends::fz_lock_user_status_response);
    // legacy IAS zone converters
    for (name, property, invert, postfix) in [
        ("ias_occupancy_alarm_1", "occupancy", false, false),
        ("ias_contact_alarm_1", "contact", true, true),
        ("ias_water_leak_alarm_1", "water_leak", false, false),
        ("ias_gas_alarm_1", "gas", false, false),
        (
            "ias_carbon_monoxide_alarm_1",
            "carbon_monoxide",
            false,
            false,
        ),
        ("ias_vibration_alarm_1", "vibration", false, false),
    ] {
        FuncRegistration::new(name).set_into_module(&mut m, move || {
            converters::fz_ias_alarm_1(property, invert, postfix)
        });
        FuncRegistration::new(format!("{name}_report")).set_into_module(&mut m, move || {
            converters::fz_ias_alarm_1_report(property, invert)
        });
    }
    for (name, source, bits) in converters::LEGACY_IAS {
        FuncRegistration::new(name)
            .set_into_module(&mut m, move || converters::fz_ias_zone(source, bits));
    }
    FuncRegistration::new("ias_enroll").set_into_module(&mut m, converters::fz_ias_enroll);
    FuncRegistration::new("battery")
        .set_into_module(&mut m, || converters::fz_battery(None, false));
    FuncRegistration::new("battery").set_into_module(
        &mut m,
        |args: Map| -> RhaiResult<FromZigbee> {
            Ok(converters::fz_battery(
                voltage_to_percentage(&args)?,
                flag(&args, "dont_divide_percentage", false),
            ))
        },
    );
    m
}

/// `voltage_to_percentage: #{ min, max }` or `"3V_1500_2800"` of an argument map (herdsman
/// `meta.battery.voltageToPercentage`).
pub(in crate::script) fn voltage_to_percentage(
    args: &Map,
) -> RhaiResult<Option<converters::VoltageToPercentage>> {
    Ok(match args.get("voltage_to_percentage") {
        Some(v) if v.is_string() => Some(
            converters::VoltageToPercentage::named(&v.to_string())
                .ok_or(format!("voltage_to_percentage: unknown curve '{v}'"))?,
        ),
        Some(v) => {
            let r = v.clone().try_cast::<Map>().ok_or(
                "voltage_to_percentage: expected #{ min, max, v_offset }, \"3V_1500_2800\" or \"3V_2100\"",
            )?;
            Some(converters::VoltageToPercentage::Range(
                opt_f64(&r, "min").ok_or("voltage_to_percentage.min missing")?,
                opt_f64(&r, "max").ok_or("voltage_to_percentage.max missing")?,
                opt_f64(&r, "v_offset").unwrap_or(0.0),
            ))
        }
        None => None,
    })
}

pub(in crate::script) fn tz_module() -> Module {
    let mut m = Module::new();
    FuncRegistration::new("on_off").set_into_module(&mut m, converters::tz_on_off);
    FuncRegistration::new("power_on_behavior")
        .set_into_module(&mut m, converters::tz_power_on_behavior);
    FuncRegistration::new("warning").set_into_module(&mut m, crate::extends::tz_warning);
    FuncRegistration::new("identify").set_into_module(&mut m, converters::tz_identify);
    FuncRegistration::new("squawk").set_into_module(&mut m, converters::tz_squawk);
    FuncRegistration::new("TYZB01_on_off").set_into_module(&mut m, converters::tz_tyzb01_on_off);
    FuncRegistration::new("thermostat_ac_louver_position")
        .set_into_module(&mut m, converters::tz_thermostat_ac_louver_position);
    FuncRegistration::new("fan_speed").set_into_module(&mut m, converters::tz_fan_speed);
    FuncRegistration::new("cover_via_brightness")
        .set_into_module(&mut m, converters::tz_cover_via_brightness);
    FuncRegistration::new("level_config").set_into_module(&mut m, light::tz_level_config);
    FuncRegistration::new("ballast_config").set_into_module(&mut m, converters::tz_ballast_config);
    FuncRegistration::new("arm_mode").set_into_module(&mut m, converters::tz_arm_mode);
    FuncRegistration::new("lock").set_into_module(&mut m, crate::extends::tz_lock);
    FuncRegistration::new("pincode_lock").set_into_module(&mut m, crate::extends::tz_pincode_lock);
    FuncRegistration::new("lock_userstatus")
        .set_into_module(&mut m, crate::extends::tz_lock_userstatus);
    FuncRegistration::new("lock_auto_relock_time")
        .set_into_module(&mut m, crate::extends::tz_lock_auto_relock_time);
    FuncRegistration::new("lock_sound_volume")
        .set_into_module(&mut m, crate::extends::tz_lock_sound_volume);
    FuncRegistration::new("electrical_measurement_power")
        .set_into_module(&mut m, converters::tz_electrical_measurement_power);
    FuncRegistration::new("metering_power").set_into_module(&mut m, converters::tz_metering_power);
    FuncRegistration::new("currentsummdelivered")
        .set_into_module(&mut m, converters::tz_currentsummdelivered);
    FuncRegistration::new("battery_percentage_remaining").set_into_module(&mut m, || {
        converters::tz_read("battery", "genPowerCfg", &["batteryPercentageRemaining"])
    });
    FuncRegistration::new("temperature").set_into_module(&mut m, || {
        converters::tz_read(
            "temperature",
            "msTemperatureMeasurement",
            &["measuredValue"],
        )
    });
    FuncRegistration::new("occupancy_timeout")
        .set_into_module(&mut m, converters::tz_occupancy_timeout);
    FuncRegistration::new("humidity").set_into_module(&mut m, || {
        converters::tz_read("humidity", "msRelativeHumidity", &["measuredValue"])
    });
    // tz.power_source: `charging` too (ZNCLBL01LM's, from the power source)
    FuncRegistration::new("power_source").set_into_module(&mut m, || {
        crate::ToZigbee::new(["power_source", "charging"])
            .get_actions(vec![converters::read("genBasic", &["powerSource"])])
    });
    {
        use converters::thermostat as t;
        for (name, f) in [
            (
                "thermostat_local_temperature",
                t::tz_local_temperature as fn() -> crate::ToZigbee,
            ),
            (
                "thermostat_local_temperature_calibration",
                t::tz_local_temperature_calibration,
            ),
            ("thermostat_system_mode", t::tz_system_mode),
            ("thermostat_running_state", t::tz_running_state),
            ("thermostat_running_mode", t::tz_running_mode),
            ("thermostat_pi_heating_demand", t::tz_pi_heating_demand),
            ("thermostat_outdoor_temperature", t::tz_outdoor_temperature),
            ("thermostat_occupancy", t::tz_occupancy),
            ("thermostat_keypad_lockout", t::tz_keypad_lockout),
            (
                "thermostat_temperature_display_mode",
                t::tz_temperature_display_mode,
            ),
            (
                "thermostat_temperature_setpoint_hold",
                t::tz_temperature_setpoint_hold,
            ),
            (
                "thermostat_temperature_setpoint_hold_duration",
                t::tz_temperature_setpoint_hold_duration,
            ),
            ("thermostat_remote_sensing", t::tz_remote_sensing),
            (
                "thermostat_programming_operation_mode",
                t::tz_programming_operation_mode,
            ),
            (
                "thermostat_setpoint_raise_lower",
                t::tz_setpoint_raise_lower,
            ),
            ("thermostat_relay_status_log", t::tz_relay_status_log),
            ("thermostat_weekly_schedule", t::tz_weekly_schedule),
            (
                "thermostat_clear_weekly_schedule",
                t::tz_clear_weekly_schedule,
            ),
            ("fan_mode", t::tz_fan_mode),
            (
                "thermostat_control_sequence_of_operation",
                t::tz_control_sequence_of_operation,
            ),
        ] {
            FuncRegistration::new(name).set_into_module(&mut m, f);
        }
        for setpoint in t::Setpoint::ALL {
            FuncRegistration::new(format!("thermostat_{}", setpoint.key()))
                .set_into_module(&mut m, move || t::tz_setpoint(setpoint));
        }
        for limit in t::SetpointLimit::ALL {
            FuncRegistration::new(format!("thermostat_{}", limit.key()))
                .set_into_module(&mut m, move || t::tz_setpoint_limit(limit));
        }
    }
    FuncRegistration::new("cover_state").set_into_module(&mut m, crate::extends::tz_cover_state);
    FuncRegistration::new("cover_mode").set_into_module(&mut m, crate::extends::tz_cover_mode);
    FuncRegistration::new("cover_position_tilt").set_into_module(&mut m, || {
        crate::extends::tz_cover_position_tilt(Default::default())
    });
    FuncRegistration::new("cover_position_tilt").set_into_module(&mut m, |o: Map| {
        crate::extends::tz_cover_position_tilt(cover_meta(&o))
    });
    FuncRegistration::new("ignore").set_into_module(&mut m, |key: &str| light::tz_ignore(key));
    // `{...tz.x, endpoints: ["l1", "l2"]}`: the converter only for those endpoints
    FuncRegistration::new("with_endpoints")
        .in_global_namespace()
        .set_into_module(&mut m, |tz: crate::ToZigbee, endpoints: Array| {
            let names = endpoints.iter().map(ToString::to_string).collect();
            tz.with_endpoints(Some(names))
        });
    register_light(&mut m);
    m
}

/// herdsman's legacy light converters (`tz.light_*`, `tz.effect`), which read the definition's
/// meta (`turnsOffAtBrightness1`, `supportsHueAndSaturation`, ..): here the options map.
fn register_light(m: &mut Module) {
    FuncRegistration::new("light_brightness_move").set_into_module(m, light::tz_brightness_move);
    FuncRegistration::new("light_onoff_brightness")
        .set_into_module(m, || tz_onoff_brightness(&Map::new()));
    FuncRegistration::new("light_onoff_brightness")
        .set_into_module(m, |args: Map| tz_onoff_brightness(&args));
    type WithMeta = fn(light::LightMeta) -> crate::ToZigbee;
    type Plain = fn() -> crate::ToZigbee;
    let with_meta: [(&str, WithMeta); 4] = [
        ("light_brightness_step", light::tz_brightness_step),
        ("light_color", |lm| light::tz_color(lm, true, false)),
        ("light_colortemp", |lm| light::tz_color(lm, false, true)),
        ("light_color_colortemp", |lm| {
            light::tz_color(lm, true, true)
        }),
    ];
    for (name, f) in with_meta {
        FuncRegistration::new(name).set_into_module(m, move || f(light::LightMeta::default()));
        FuncRegistration::new(name).set_into_module(m, move |args: Map| -> RhaiResult<_> {
            Ok(f(light_meta(&args)?.0))
        });
    }
    let plain: [(&str, Plain); 8] = [
        ("light_colortemp_move", light::tz_colortemp_move),
        ("light_colortemp_step", light::tz_colortemp_step),
        ("light_colortemp_startup", light::tz_colortemp_startup),
        ("light_hue_saturation_move", light::tz_hue_saturation_move),
        ("light_hue_saturation_step", light::tz_hue_saturation_step),
        ("light_color_mode", light::tz_color_mode),
        ("light_color_options", light::tz_color_options),
        ("effect", light::tz_effect),
    ];
    for (name, f) in plain {
        FuncRegistration::new(name).set_into_module(m, f);
    }
}

/// The light flags of the definition meta, and `move_to_level_with_on_off_disable` when it is a
/// device condition map (a function of the device in herdsman).
fn light_meta(args: &Map) -> RhaiResult<(light::LightMeta, Option<crate::DeviceCondition>)> {
    let move_disable_when = match args.get("move_to_level_with_on_off_disable") {
        Some(c) if c.is_map() => Some(super::device_condition(&c.clone().cast::<Map>())?),
        _ => None,
    };
    let lm = light::LightMeta {
        turns_off_at_brightness1: flag(args, "turns_off_at_brightness1", false),
        move_to_level_with_on_off_disable: flag(args, "move_to_level_with_on_off_disable", false),
        supports_hue_and_saturation: flag(args, "supports_hue_and_saturation", false),
        apply_red_fix: flag(args, "apply_red_fix", false),
        no_off_transition_when_off: flag(args, "no_off_transition_when_off", false).into(),
    };
    Ok((lm, move_disable_when))
}

/// `tz.light_onoff_brightness` with definition meta.
fn tz_onoff_brightness(args: &Map) -> RhaiResult<crate::ToZigbee> {
    let (lm, move_disable_when) = light_meta(args)?;
    let fix = if flag(args, "transition_fix", false) {
        light::OnOffBrightnessFix::Ts0505bTransition
    } else if flag(args, "dim_before_off", false) {
        light::OnOffBrightnessFix::DimBeforeOff
    } else {
        light::OnOffBrightnessFix::None
    };
    Ok(light::tz_light_onoff_brightness_when(
        lm,
        move_disable_when,
        fix,
    ))
}
