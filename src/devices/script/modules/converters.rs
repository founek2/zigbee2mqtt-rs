//! `fz::*` / `tz::*`: the native converters.

use rhai::{FuncRegistration, Map, Module};

use crate::devices::script::RhaiResult;
use crate::devices::script::convert::{flag, opt_f64};
use crate::devices::{FromZigbee, converters, light};

pub(in crate::devices::script) fn fz_module() -> Module {
    let mut m = Module::new();
    FuncRegistration::new("on_off").set_into_module(&mut m, converters::fz_on_off);
    FuncRegistration::new("electrical_measurement")
        .set_into_module(&mut m, converters::fz_electrical_measurement);
    FuncRegistration::new("metering").set_into_module(&mut m, converters::fz_metering);
    FuncRegistration::new("device_temperature")
        .set_into_module(&mut m, converters::fz_device_temperature);
    FuncRegistration::new("temperature").set_into_module(&mut m, converters::fz_temperature);
    FuncRegistration::new("humidity").set_into_module(&mut m, converters::fz_humidity);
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
    FuncRegistration::new("battery")
        .set_into_module(&mut m, || converters::fz_battery(None, false));
    FuncRegistration::new("battery").set_into_module(
        &mut m,
        |args: Map| -> RhaiResult<FromZigbee> {
            let vtp = match args
                .get("voltage_to_percentage")
                .and_then(|v| v.clone().try_cast::<Map>())
            {
                Some(r) => Some((
                    opt_f64(&r, "min").ok_or("voltage_to_percentage.min missing")?,
                    opt_f64(&r, "max").ok_or("voltage_to_percentage.max missing")?,
                )),
                None => None,
            };
            Ok(converters::fz_battery(
                vtp,
                flag(&args, "dont_divide_percentage", false),
            ))
        },
    );
    m
}

pub(in crate::devices::script) fn tz_module() -> Module {
    let mut m = Module::new();
    FuncRegistration::new("on_off").set_into_module(&mut m, converters::tz_on_off);
    FuncRegistration::new("power_on_behavior")
        .set_into_module(&mut m, converters::tz_power_on_behavior);
    FuncRegistration::new("light_onoff_brightness").set_into_module(&mut m, || {
        light::tz_light_onoff_brightness(light::LightMeta::default(), false)
    });
    FuncRegistration::new("light_onoff_brightness").set_into_module(&mut m, |args: Map| {
        let lm = light::LightMeta {
            turns_off_at_brightness1: flag(&args, "turns_off_at_brightness1", false),
            move_to_level_with_on_off_disable: flag(
                &args,
                "move_to_level_with_on_off_disable",
                false,
            ),
            ..Default::default()
        };
        light::tz_light_onoff_brightness(lm, flag(&args, "transition_fix", false))
    });
    m
}
