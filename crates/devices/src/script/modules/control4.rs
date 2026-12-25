//! `control4::*`: Control4's local code (devices/control4.ts).

use rhai::{FuncRegistration, Module};

use crate::vendors::control4;

pub(in crate::script) fn control4_module() -> Module {
    let mut m = Module::new();
    FuncRegistration::new("sr260_identity").set_into_module(&mut m, control4::sr260_identity);
    m
}
