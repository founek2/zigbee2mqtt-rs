//! `legrand::*`: Legrand / BTicino clusters and converters (`lib/legrand.ts`).

use rhai::{FuncRegistration, Module};

use crate::devices::vendors::legrand;

pub(in crate::devices::script) fn legrand_module() -> Module {
    let mut m = Module::new();
    m.set_var("MANUFACTURER_CODE", i64::from(legrand::MANUFACTURER_CODE));
    macro_rules! register {
        ($($name:ident),* $(,)?) => {
            $(FuncRegistration::new(stringify!($name)).set_into_module(&mut m, legrand::$name);)*
        };
    }
    register!(
        devices_cluster,
        devices2_cluster,
        devices3_cluster,
        closures_window_covering_cluster,
        ha_electrical_measurement_cluster,
        read_initial_battery_state,
        fz_cluster_fc01,
        fz_binary_input_on_off,
        fz_binary_input_moving,
        fz_scenes,
        fz_master_switch_center,
        fz_power_alarm,
        fz_pilot_wire_mode,
        stop_poll_on_checkin,
        tz_led_mode,
        tz_identify,
        tz_legrand_device_mode,
        tz_auto_mode,
        tz_pilot_wire_mode,
        tz_power_alarm,
    );
    m
}
