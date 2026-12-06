//! `ikea::*`: IKEA extends (lib/ikea.ts).

use rhai::{FuncRegistration, Module};

use crate::devices::Extend;
use crate::devices::script::RhaiResult;
use crate::devices::vendors::ikea;

pub(in crate::devices::script) fn ikea_module() -> Module {
    let mut m = Module::new();
    FuncRegistration::new("battery").set_into_module(&mut m, ikea::ikea_battery);
    // ikeaConfigureGenPollCtrl({endpointId})
    FuncRegistration::new("configure_gen_poll_ctrl")
        .set_into_module(&mut m, || ikea::ikea_configure_gen_poll_ctrl(1));
    FuncRegistration::new("configure_gen_poll_ctrl").set_into_module(
        &mut m,
        |endpoint: i64| -> RhaiResult<Extend> {
            let endpoint = u8::try_from(endpoint).map_err(|_| "endpoint out of range")?;
            Ok(ikea::ikea_configure_gen_poll_ctrl(endpoint))
        },
    );
    m
}
