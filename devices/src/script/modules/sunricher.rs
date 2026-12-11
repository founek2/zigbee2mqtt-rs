//! `sunricher::*`: Sunricher's extends (`sunricher.extend.*`, `sunricher.tz.setModel`).

use rhai::{FuncRegistration, Module};

use crate::vendors::sunricher;

pub(in crate::script) fn sunricher_module() -> Module {
    let mut m = Module::new();
    m.set_var("MANUFACTURER_CODE", i64::from(sunricher::MANUFACTURER_CODE));
    FuncRegistration::new("external_switch_type")
        .set_into_module(&mut m, sunricher::external_switch_type);
    FuncRegistration::new("minimum_pwm").set_into_module(&mut m, sunricher::minimum_pwm);
    FuncRegistration::new("motor_control").set_into_module(&mut m, sunricher::motor_control);
    FuncRegistration::new("tz_set_model").set_into_module(&mut m, sunricher::tz_set_model);
    m
}
