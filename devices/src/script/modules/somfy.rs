//! `somfy::*`: Somfy's local extends (devices/somfy.ts).

use rhai::{FuncRegistration, Module};

use crate::vendors::somfy;

pub(in crate::script) fn somfy_module() -> Module {
    let mut m = Module::new();
    FuncRegistration::new("glydea_window_covering")
        .set_into_module(&mut m, somfy::glydea_window_covering);
    m
}
