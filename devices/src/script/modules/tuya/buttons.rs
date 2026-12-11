//! `tuya::*` converters of buttons and sirens on standard clusters: the operation mode, the
//! click and rotation commands, the backlight and the TS0216 siren
//! (`vendors::tuya::{buttons, siren}`), and `tuya::on_off_action_legacy(#{ actions,
//! endpoint_names })`.

use rhai::{FuncRegistration, Map, Module};

use crate::script::RhaiResult;
use crate::script::convert::strings;
use crate::vendors::tuya;
use crate::{Extend, FromZigbee, ToZigbee};

pub(super) fn register(m: &mut Module) {
    for (name, f) in [
        (
            "fz_operation_mode",
            tuya::fz_operation_mode as fn() -> FromZigbee,
        ),
        ("fz_multi_action", tuya::fz_multi_action),
        ("fz_switch_scene", tuya::fz_switch_scene),
        (
            "fz_backlight_mode_low_medium_high",
            tuya::fz_backlight_mode_low_medium_high,
        ),
        ("fz_ts0216_siren", tuya::fz_ts0216_siren),
    ] {
        FuncRegistration::new(name).set_into_module(m, f);
    }
    for (name, f) in [
        (
            "tz_operation_mode",
            tuya::tz_operation_mode as fn() -> ToZigbee,
        ),
        ("tz_ts0216_alarm", tuya::tz_ts0216_alarm),
        ("tz_ts0216_duration", tuya::tz_ts0216_duration),
        ("tz_ts0216_volume", tuya::tz_ts0216_volume),
    ] {
        FuncRegistration::new(name).set_into_module(m, f);
    }
    FuncRegistration::new("on_off_action_legacy").set_into_module(
        m,
        |a: Map| -> RhaiResult<Extend> {
            let actions = a
                .get("actions")
                .map(strings)
                .ok_or("tuya::on_off_action_legacy: needs actions")?;
            let names = a.get("endpoint_names").map(strings);
            Ok(tuya::on_off_action_legacy(&actions, names.as_deref()))
        },
    );
}
