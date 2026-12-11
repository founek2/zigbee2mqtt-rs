//! `schneider_electric::*`: Schneider Electric's local converters (devices/schneider_electric.ts).

use rhai::{FuncRegistration, Module};

use crate::vendors::schneider_electric;

pub(in crate::script) fn schneider_electric_module() -> Module {
    let mut m = Module::new();
    FuncRegistration::new("powertag").set_into_module(&mut m, schneider_electric::powertag);
    m
}
