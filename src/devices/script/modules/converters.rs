//! `fz::*` / `tz::*`: the native converters.

use rhai::{FuncRegistration, Map, Module};

use crate::devices::script::RhaiResult;
use crate::devices::script::convert::{flag, opt_f64};
use crate::devices::{FromZigbee, converters, light};

pub(in crate::devices::script) fn fz_module() -> Module {
    let mut m = Module::new();
    FuncRegistration::new("on_off").set_into_module(&mut m, converters::fz_on_off);
    FuncRegistration::new("brightness").set_into_module(&mut m, light::fz_level_brightness);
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
    ] {
        FuncRegistration::new(name).set_into_module(&mut m, move || {
            converters::fz_ias_alarm_1(property, invert, postfix)
        });
        FuncRegistration::new(format!("{name}_report")).set_into_module(&mut m, move || {
            converters::fz_ias_alarm_1_report(property, invert)
        });
    }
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
        Some(v) => {
            let r = v
                .clone()
                .try_cast::<Map>()
                .ok_or("voltage_to_percentage: expected #{ min, max } or \"3V_1500_2800\"")?;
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
            no_off_transition_when_off: flag(&args, "no_off_transition_when_off", false),
            ..Default::default()
        };
        Ok(light::tz_light_onoff_brightness_when(
            lm,
            move_disable_when,
            flag(&args, "transition_fix", false),
        ))
    }
}
