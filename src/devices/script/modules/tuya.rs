//! `tuya::*`: Tuya extends and datapoints.

use rhai::{Dynamic, FuncRegistration, Map, Module};

use crate::devices::script::RhaiResult;
use crate::devices::script::convert::{err, flag, to_dyn, to_json};
use crate::devices::script::extend_fns::light_args;
use crate::devices::{Action, Extend};
use crate::devices::{light, vendors};

pub(in crate::devices::script) fn tuya_module() -> Module {
    let mut m = Module::new();
    FuncRegistration::new("base").set_into_module(&mut m, || vendors::tuya::base("off", false));
    FuncRegistration::new("base").set_into_module(&mut m, |args: Map| -> RhaiResult<Extend> {
        let time_start = args
            .get("time_start")
            .map_or_else(|| "off".to_string(), ToString::to_string);
        if !["1970", "2000", "off"].contains(&time_start.as_str()) {
            return err(format!("tuya::base: invalid time_start '{time_start}'"));
        }
        Ok(vendors::tuya::base(
            &time_start,
            flag(&args, "force_time_updates", false),
        ))
    });
    FuncRegistration::new("electricity_measurement_poll").set_into_module(&mut m, || {
        vendors::tuya::electricity_measurement_poll(true, false)
    });
    FuncRegistration::new("electricity_measurement_poll").set_into_module(&mut m, |args: Map| {
        vendors::tuya::electricity_measurement_poll(
            flag(&args, "electrical_measurement", true),
            flag(&args, "metering", false),
        )
    });
    FuncRegistration::new("light").set_into_module(&mut m, |args: Map| -> RhaiResult<Extend> {
        // tuyaLight defaults: no power on behavior, color temperature without startup, red fix
        let mut a = light_args(&args, false, true)?;
        a.power_on_behavior = false;
        Ok(light::tuya_light(
            &a,
            flag(&args, "do_not_disturb", true),
            flag(&args, "color_power_on_behavior", true),
        ))
    });
    // datapoints
    for (name, v) in [
        ("DP_RAW", vendors::tuya::dp_type::RAW),
        ("DP_BOOL", vendors::tuya::dp_type::BOOL),
        ("DP_VALUE", vendors::tuya::dp_type::VALUE),
        ("DP_STRING", vendors::tuya::dp_type::STRING),
        ("DP_ENUM", vendors::tuya::dp_type::ENUM),
        ("DP_BITMAP", vendors::tuya::dp_type::BITMAP),
    ] {
        m.set_var(name, i64::from(v));
    }
    FuncRegistration::new("dp_value").set_into_module(&mut m, |dp: Dynamic| {
        to_dyn(&vendors::tuya::data_value(&to_json(&dp)))
    });
    FuncRegistration::new("send_dp").set_into_module(
        &mut m,
        |dp: i64, datatype: i64, value: Dynamic| -> RhaiResult<Action> {
            let (dp, datatype) = (
                u8::try_from(dp).map_err(|_| "dp out of range")?,
                u8::try_from(datatype).map_err(|_| "datatype out of range")?,
            );
            vendors::tuya::send_datapoint(dp, datatype, &to_json(&value))
                .map_err(|e| e.to_string().into())
        },
    );
    m
}
