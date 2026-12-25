//! `nodon::*`: NodOn's code shared with other brands (lib/nodon.ts).

use rhai::{FuncRegistration, Module};

use crate::vendors::nodon;

pub(in crate::script) fn nodon_module() -> Module {
    let mut m = Module::new();
    FuncRegistration::new("pilot_wire").set_into_module(&mut m, nodon::pilot_wire);
    m
}
