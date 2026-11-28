//! `sonoff::*`: SONOFF eWeLink cluster extends.

use rhai::{FuncRegistration, Map, Module};

use crate::devices::script::RhaiResult;
use crate::devices::{Extend, vendors};

pub(in crate::devices::script) fn sonoff_module() -> Module {
    let mut m = Module::new();
    m.set_var(
        "MANUFACTURER_CODE",
        i64::from(vendors::sonoff::MANUFACTURER_CODE),
    );
    m.set_var("CLUSTER", vendors::sonoff::CLUSTER);
    FuncRegistration::new("ewelink_cluster")
        .set_into_module(&mut m, vendors::sonoff::ewelink_cluster);
    FuncRegistration::new("external_switch_trigger_mode")
        .set_into_module(&mut m, vendors::sonoff::external_switch_trigger_mode);
    FuncRegistration::new("inching_control_set")
        .set_into_module(&mut m, || vendors::sonoff::inching_control_set(3599.5));
    FuncRegistration::new("inching_control_set")
        .set_into_module(&mut m, vendors::sonoff::inching_control_set);
    FuncRegistration::new("external_switch_actions").set_into_module(
        &mut m,
        |args: Map| -> RhaiResult<Extend> {
            let version = args
                .get("min_version")
                .map(ToString::to_string)
                .ok_or("external_switch_actions: missing min_version")?;
            let model = args.get("model_id").map(ToString::to_string);
            Ok(vendors::sonoff::external_switch_actions(
                &version,
                model.as_deref(),
            ))
        },
    );
    m
}
