//! `sunricher::*`: Sunricher's genBasic setting extends (`sunricher.extend.*`).

use rhai::{FuncRegistration, Module};

use crate::devices::vendors::sunricher;

pub(in crate::devices::script) fn sunricher_module() -> Module {
    let mut m = Module::new();
    m.set_var("MANUFACTURER_CODE", i64::from(sunricher::MANUFACTURER_CODE));
    FuncRegistration::new("external_switch_type")
        .set_into_module(&mut m, sunricher::external_switch_type);
    FuncRegistration::new("minimum_pwm").set_into_module(&mut m, sunricher::minimum_pwm);
    m
}
