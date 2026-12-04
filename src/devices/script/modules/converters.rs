//! `fz::*` / `tz::*`: the native converters.

use rhai::{FuncRegistration, Map, Module};

use crate::devices::script::RhaiResult;
use crate::devices::script::convert::{flag, opt_f64};
use crate::devices::script::extend_fns::cover_meta;
use crate::devices::{FromZigbee, converters, light};

pub(in crate::devices::script) fn fz_module() -> Module {
    let mut m = Module::new();
    FuncRegistration::new("on_off").set_into_module(&mut m, converters::fz_on_off);
    FuncRegistration::new("brightness").set_into_module(&mut m, light::fz_level_brightness);
    // legacy command converters (action, postfixed, action_group)
    {
        use crate::devices::extends as x;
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
            FuncRegistration::new(name).set_into_module(&mut m, move || crate::devices::Extend {
                from_zigbee: vec![x::level_ctrl_converters().swap_remove(i)],
                responders: vec![x::brightness_move_responder()],
                ..Default::default()
            });
        }
    }
    FuncRegistration::new("thermostat")
        .set_into_module(&mut m, || converters::thermostat::fz_thermostat(false));
    // meta.thermostat.dontMapPIHeatingDemand
    FuncRegistration::new("thermostat").set_into_module(&mut m, |o: Map| {
        converters::thermostat::fz_thermostat(flag(&o, "dont_map_pi_heating_demand", false))
    });
    FuncRegistration::new("cover_position_tilt").set_into_module(&mut m, || {
        crate::devices::extends::fz_cover_position_tilt(Default::default())
    });
    FuncRegistration::new("cover_position_tilt").set_into_module(&mut m, |o: Map| {
        crate::devices::extends::fz_cover_position_tilt(cover_meta(&o))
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
    FuncRegistration::new("ias_smoke_alarm_1")
        .set_into_module(&mut m, converters::fz_ias_smoke_alarm_1);
    // the color commands of remotes (`m.commandsColorCtrl`)
    for name in [
        "command_move_color_temperature",
        "command_step_color_temperature",
        "command_enhanced_move_to_hue_and_saturation",
        "command_move_to_hue_and_saturation",
        "command_step_hue",
        "command_step_saturation",
        "command_color_loop_set",
        "command_move_to_color_temp",
        "command_move_to_color",
        "command_move_hue",
        "command_move_to_saturation",
        "command_move_to_hue",
        "command_stop_move_step",
    ] {
        FuncRegistration::new(name).set_into_module(&mut m, move || {
            crate::devices::extends::fz_color_command(name).expect("a color command converter")
        });
    }
    FuncRegistration::new("command_toggle").set_into_module(&mut m, converters::fz_command_toggle);
    FuncRegistration::new("linkquality_from_basic")
        .set_into_module(&mut m, converters::fz_linkquality_from_basic);
    FuncRegistration::new("ewelink_action").set_into_module(&mut m, converters::fz_ewelink_action);
    FuncRegistration::new("command_status_change_notification_action").set_into_module(
        &mut m,
        converters::fz_command_status_change_notification_action,
    );
    FuncRegistration::new("power_on_behavior")
        .set_into_module(&mut m, converters::fz_power_on_behavior);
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
pub(in crate::devices::script) fn voltage_to_percentage(
    args: &Map,
) -> RhaiResult<Option<converters::VoltageToPercentage>> {
    Ok(match args.get("voltage_to_percentage") {
        Some(v) if v.is_string() && v.to_string() == "3V_1500_2800" => {
            Some(converters::VoltageToPercentage::Curve3V1500To2800)
        }
        Some(v) if v.is_string() && v.to_string() == "3V_2100" => {
            Some(converters::VoltageToPercentage::Curve3V2100)
        }
        Some(v) => {
            let r = v.clone().try_cast::<Map>().ok_or(
                "voltage_to_percentage: expected #{ min, max }, \"3V_1500_2800\" or \"3V_2100\"",
            )?;
            Some(converters::VoltageToPercentage::Range(
                opt_f64(&r, "min").ok_or("voltage_to_percentage.min missing")?,
                opt_f64(&r, "max").ok_or("voltage_to_percentage.max missing")?,
            ))
        }
        None => None,
    })
}

pub(in crate::devices::script) fn tz_module() -> Module {
    let mut m = Module::new();
    FuncRegistration::new("on_off").set_into_module(&mut m, converters::tz_on_off);
    FuncRegistration::new("power_on_behavior")
        .set_into_module(&mut m, converters::tz_power_on_behavior);
    FuncRegistration::new("electrical_measurement_power")
        .set_into_module(&mut m, converters::tz_electrical_measurement_power);
    FuncRegistration::new("battery_percentage_remaining").set_into_module(&mut m, || {
        converters::tz_read("battery", "genPowerCfg", &["batteryPercentageRemaining"])
    });
    {
        use converters::thermostat as t;
        for (name, f) in [
            (
                "thermostat_local_temperature",
                t::tz_local_temperature as fn() -> crate::devices::ToZigbee,
            ),
            (
                "thermostat_local_temperature_calibration",
                t::tz_local_temperature_calibration,
            ),
            ("thermostat_system_mode", t::tz_system_mode),
            ("thermostat_running_state", t::tz_running_state),
            ("thermostat_pi_heating_demand", t::tz_pi_heating_demand),
            (
                "thermostat_control_sequence_of_operation",
                t::tz_control_sequence_of_operation,
            ),
        ] {
            FuncRegistration::new(name).set_into_module(&mut m, f);
        }
        for key in [
            "occupied_heating_setpoint",
            "unoccupied_heating_setpoint",
            "occupied_cooling_setpoint",
            "unoccupied_cooling_setpoint",
        ] {
            FuncRegistration::new(format!("thermostat_{key}"))
                .set_into_module(&mut m, move || t::tz_setpoint(key).expect("known setpoint"));
        }
    }
    FuncRegistration::new("cover_state")
        .set_into_module(&mut m, crate::devices::extends::tz_cover_state);
    FuncRegistration::new("cover_mode")
        .set_into_module(&mut m, crate::devices::extends::tz_cover_mode);
    FuncRegistration::new("cover_position_tilt").set_into_module(&mut m, || {
        crate::devices::extends::tz_cover_position_tilt(Default::default())
    });
    FuncRegistration::new("cover_position_tilt").set_into_module(&mut m, |o: Map| {
        crate::devices::extends::tz_cover_position_tilt(cover_meta(&o))
    });
    FuncRegistration::new("ignore").set_into_module(&mut m, |key: &str| light::tz_ignore(key));
    FuncRegistration::new("light_brightness_move")
        .set_into_module(&mut m, light::tz_brightness_move);
    FuncRegistration::new("light_onoff_brightness").set_into_module(&mut m, || {
        light::tz_light_onoff_brightness(light::LightMeta::default(), false)
    });
    FuncRegistration::new("light_onoff_brightness").set_into_module(&mut m, tz_onoff_brightness);
    m
}

/// `tz.light_onoff_brightness` with definition meta; `move_to_level_with_on_off_disable` may be a
/// device condition map (a function of the device in herdsman).
fn tz_onoff_brightness(args: Map) -> RhaiResult<crate::devices::ToZigbee> {
    let move_disable_when = match args.get("move_to_level_with_on_off_disable") {
        Some(c) if c.is_map() => Some(super::device_condition(&c.clone().cast::<Map>())?),
        _ => None,
    };
    {
        let lm = light::LightMeta {
            turns_off_at_brightness1: flag(&args, "turns_off_at_brightness1", false),
            move_to_level_with_on_off_disable: flag(
                &args,
                "move_to_level_with_on_off_disable",
                false,
            ),
            no_off_transition_when_off: flag(&args, "no_off_transition_when_off", false).into(),
            ..Default::default()
        };
        Ok(light::tz_light_onoff_brightness_when(
            lm,
            move_disable_when,
            flag(&args, "transition_fix", false),
        ))
    }
}
