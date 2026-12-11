//! `develco::*`: Develco / frient extends (`develcoModernExtend`).

use rhai::{FuncRegistration, Map, Module};

use crate::script::convert::strings;

use crate::vendors::develco;

pub(in crate::script) fn develco_module() -> Module {
    let mut m = Module::new();
    m.set_var("MANUFACTURER_CODE", i64::from(develco::MANUFACTURER_CODE));
    FuncRegistration::new("gen_basic_cluster").set_into_module(&mut m, develco::gen_basic_cluster);
    FuncRegistration::new("ias_zone_cluster").set_into_module(&mut m, develco::ias_zone_cluster);
    FuncRegistration::new("air_quality_cluster")
        .set_into_module(&mut m, develco::air_quality_cluster);
    FuncRegistration::new("se_metering_cluster")
        .set_into_module(&mut m, develco::se_metering_cluster);
    FuncRegistration::new("read_gen_basic_primary_versions")
        .set_into_module(&mut m, develco::read_gen_basic_primary_versions);
    FuncRegistration::new("fault_status").set_into_module(&mut m, develco::fault_status);
    FuncRegistration::new("fz_metering").set_into_module(&mut m, develco::metering);
    FuncRegistration::new("battery_low_aa").set_into_module(&mut m, develco::battery_low_aa);
    FuncRegistration::new("air_quality").set_into_module(&mut m, develco::air_quality);
    // customPulseTrigger({endpointNames})
    FuncRegistration::new("custom_pulse_trigger")
        .set_into_module(&mut m, || develco::custom_pulse_trigger(&[]));
    FuncRegistration::new("custom_pulse_trigger").set_into_module(&mut m, |args: Map| {
        let names = args.get("endpoint_names").map(strings).unwrap_or_default();
        develco::custom_pulse_trigger(&names)
    });
    m
}
