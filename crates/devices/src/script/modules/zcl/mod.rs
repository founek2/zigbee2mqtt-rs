//! `zcl::*`: device actions (read / write / command / bind / report / save_attributes / ...).

use rhai::Module;

mod device;
mod flow;
mod options;
mod requests;
mod structured;
#[cfg(test)]
mod tests;

pub(in crate::script) use flow::device_condition;

pub(in crate::script) fn zcl_module() -> Module {
    let mut m = Module::new();
    super::read_then::register(&mut m);
    requests::register(&mut m);
    structured::register(&mut m);
    flow::register(&mut m);
    device::register(&mut m);
    m
}
