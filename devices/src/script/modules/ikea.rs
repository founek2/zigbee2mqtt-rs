//! `ikea::*`: IKEA extends (lib/ikea.ts).

use rhai::{FuncRegistration, Map, Module};

use crate::Extend;
use crate::script::RhaiResult;
use crate::script::convert::{flag, strings};
use crate::vendors::ikea;

pub(in crate::script) fn ikea_module() -> Module {
    let mut m = Module::new();
    FuncRegistration::new("battery").set_into_module(&mut m, ikea::ikea_battery);
    FuncRegistration::new("smart_plug_led_enable")
        .set_into_module(&mut m, ikea::smart_plug_led_enable);
    FuncRegistration::new("configure_remote").set_into_module(&mut m, ikea::ikea_configure_remote);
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
    // ikeaDotsClick({endpointNames, dotsPrefix})
    FuncRegistration::new("dots_click").set_into_module(&mut m, |args: Map| {
        let names = args.get("endpoint_names").map(strings).unwrap_or_default();
        ikea::dots_click(&names, flag(&args, "dots_prefix", false))
    });
    m
}
