//! `lumi::*`: Xiaomi / Aqara converters (herdsman `lumi.fromZigbee.*`) and helpers.
//!
//! The converters reading Lumi attributes take herdsman's `meta.battery` as an optional map:
//! `lumi::fz_basic(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } })`.

use rhai::{Array, Dynamic, FuncRegistration, Map, Module};
use serde_json::Value as Json;

use super::converters::voltage_to_percentage;
use crate::devices::script::RhaiResult;
use crate::devices::script::convert::to_dyn;
use crate::devices::vendors::lumi::{self, LumiOptions};
use crate::devices::{Extend, FromZigbee, ToZigbee};
use crate::protocol::zcl;

fn options(args: &Map) -> RhaiResult<LumiOptions> {
    Ok(LumiOptions {
        voltage_to_percentage: voltage_to_percentage(args)?,
    })
}

/// Registers `name()` and `name(#{ voltage_to_percentage })`.
fn with_options(m: &mut Module, name: &str, f: fn(LumiOptions) -> FromZigbee) {
    FuncRegistration::new(name).set_into_module(m, move || f(LumiOptions::default()));
    FuncRegistration::new(name).set_into_module(m, move |args: Map| -> RhaiResult<FromZigbee> {
        Ok(f(options(&args)?))
    });
}

pub(in crate::devices::script) fn lumi_module() -> Module {
    let mut m = Module::new();
    m.set_var("MANUFACTURER_CODE", 0x115f_i64);
    super::lumi_extends::register(&mut m);
    FuncRegistration::new("parse_struct").set_into_module(&mut m, |data: Array| -> Dynamic {
        let bytes: Vec<u8> = data
            .iter()
            .filter_map(|b| b.as_int().ok().and_then(|b| u8::try_from(b).ok()))
            .collect();
        to_dyn(&Json::Object(zcl::parse_lumi_struct(&bytes)))
    });
    with_options(&mut m, "fz_basic", lumi::fz_basic);
    with_options(&mut m, "fz_basic_raw", lumi::fz_basic_raw);
    with_options(&mut m, "fz_specific", lumi::fz_specific);
    FuncRegistration::new("fz_power").set_into_module(&mut m, lumi::fz_power);
    FuncRegistration::new("fz_contact").set_into_module(&mut m, lumi::fz_contact);
    FuncRegistration::new("fz_smoke").set_into_module(&mut m, lumi::fz_smoke);
    FuncRegistration::new("fz_door_lock_report").set_into_module(&mut m, lumi::fz_door_lock_report);
    FuncRegistration::new("fz_door_lock_low_battery")
        .set_into_module(&mut m, lumi::fz_door_lock_low_battery);
    FuncRegistration::new("fz_gas_density").set_into_module(&mut m, lumi::fz_gas_density);
    FuncRegistration::new("fz_gas_sensitivity").set_into_module(&mut m, lumi::fz_gas_sensitivity);
    FuncRegistration::new("fz_temperature").set_into_module(&mut m, lumi::fz_temperature);
    FuncRegistration::new("fz_on_off").set_into_module(&mut m, lumi::fz_on_off);
    FuncRegistration::new("fz_action").set_into_module(&mut m, lumi::fz_action);
    FuncRegistration::new("action_multistate")
        .set_into_module(&mut m, || -> Extend { lumi::action_multistate() });
    FuncRegistration::new("prevent_reset").set_into_module(&mut m, lumi::prevent_reset);
    FuncRegistration::new("prevent_leave").set_into_module(&mut m, lumi::prevent_leave);
    FuncRegistration::new("fp1e_spatial_learning")
        .set_into_module(&mut m, lumi::fp1e_spatial_learning);
    FuncRegistration::new("fp1e_restart_device").set_into_module(&mut m, lumi::fp1e_restart_device);
    for (name, f) in [
        (
            "fz_curtain_position",
            lumi::fz_curtain_position as fn() -> FromZigbee,
        ),
        ("fz_curtain_position_tilt", lumi::fz_curtain_position_tilt),
        ("fz_curtain_status", lumi::fz_curtain_status),
        ("fz_curtain_options", lumi::fz_curtain_options),
    ] {
        FuncRegistration::new(name).set_into_module(&mut m, f);
    }
    for (name, f) in [
        (
            "tz_curtain_position_state",
            lumi::tz_curtain_position_state as fn() -> ToZigbee,
        ),
        ("tz_curtain_options", lumi::tz_curtain_options),
        ("tz_curtain_hand_open", lumi::tz_curtain_hand_open),
        ("tz_curtain_reverse", lumi::tz_curtain_reverse),
        (
            "tz_curtain_limits_calibration_zncldj14lm",
            lumi::tz_curtain_limits_calibration_zncldj14lm,
        ),
    ] {
        FuncRegistration::new(name).set_into_module(&mut m, f);
    }
    // lumiReadPositionOnReport("genAnalogOutput" | "genMultistateOutput" | "genBasic")
    FuncRegistration::new("read_position_on_report").set_into_module(
        &mut m,
        |on: &str| -> RhaiResult<Extend> {
            let on = on
                .parse::<lumi::ReadPositionOn>()
                .map_err(|e| e.to_string())?;
            Ok(lumi::read_position_on_report(on))
        },
    );
    FuncRegistration::new("slider").set_into_module(&mut m, lumi::slider);
    FuncRegistration::new("fz_smart_panel").set_into_module(&mut m, lumi::fz_smart_panel);
    FuncRegistration::new("tz_smart_panel").set_into_module(&mut m, lumi::tz_smart_panel);
    FuncRegistration::new("knob_rotation")
        .set_into_module(&mut m, || lumi::knob_rotation(true, None));
    FuncRegistration::new("knob_rotation").set_into_module(&mut m, |args: Map| {
        let with = args
            .get("with_button_state")
            .and_then(|v| v.as_bool().ok())
            .unwrap_or(true);
        let pressed = args
            .get("pressed_endpoint")
            .and_then(|v| v.as_int().ok())
            .and_then(|v| u8::try_from(v).ok());
        lumi::knob_rotation(with, pressed)
    });
    FuncRegistration::new("command_mode").set_into_module(&mut m, || lumi::command_mode(true));
    FuncRegistration::new("command_mode").set_into_module(&mut m, |args: Map| {
        lumi::command_mode(
            args.get("set_event_mode")
                .and_then(|v| v.as_bool().ok())
                .unwrap_or(true),
        )
    });
    FuncRegistration::new("fz_pressure").set_into_module(&mut m, lumi::fz_pressure);
    FuncRegistration::new("occupancy").set_into_module(&mut m, lumi::occupancy);
    FuncRegistration::new("occupancy_illuminance")
        .set_into_module(&mut m, lumi::occupancy_illuminance);
    FuncRegistration::new("illuminance").set_into_module(&mut m, lumi::illuminance);
    FuncRegistration::new("fz_action_wxkg01lm").set_into_module(&mut m, lumi::fz_action_wxkg01lm);
    FuncRegistration::new("tz_detection_interval")
        .set_into_module(&mut m, lumi::tz_detection_interval);
    FuncRegistration::new("tz_motion_sensitivity")
        .set_into_module(&mut m, lumi::tz_motion_sensitivity);
    FuncRegistration::new("tz_trigger_indicator")
        .set_into_module(&mut m, lumi::tz_trigger_indicator);
    FuncRegistration::new("tz_click_mode").set_into_module(&mut m, lumi::tz_click_mode);
    FuncRegistration::new("tz_operation_mode_opple")
        .set_into_module(&mut m, lumi::tz_operation_mode_opple);
    FuncRegistration::new("tz_detection_period").set_into_module(&mut m, lumi::tz_detection_period);
    FuncRegistration::new("fz_action_on").set_into_module(&mut m, || lumi::fz_action_command(true));
    FuncRegistration::new("fz_action_off")
        .set_into_module(&mut m, || lumi::fz_action_command(false));
    FuncRegistration::new("fz_action_analog").set_into_module(&mut m, lumi::fz_action_analog);
    FuncRegistration::new("fz_action_step").set_into_module(&mut m, lumi::fz_action_step);
    FuncRegistration::new("fz_action_move").set_into_module(&mut m, lumi::fz_action_move);
    FuncRegistration::new("fz_action_stop").set_into_module(&mut m, lumi::fz_action_stop);
    FuncRegistration::new("fz_action_step_color_temp")
        .set_into_module(&mut m, lumi::fz_action_step_color_temp);
    FuncRegistration::new("fz_action_move_color_temp")
        .set_into_module(&mut m, lumi::fz_action_move_color_temp);
    for (name, f) in [
        (
            "tz_switch_operation_mode_opple",
            lumi::tz_switch_operation_mode_opple as fn() -> ToZigbee,
        ),
        (
            "tz_switch_power_outage_memory",
            lumi::tz_switch_power_outage_memory,
        ),
        ("tz_flip_indicator_light", lumi::tz_flip_indicator_light),
        ("tz_led_disabled_night", lumi::tz_led_disabled_night),
        ("tz_switch_mode_switch", lumi::tz_switch_mode_switch),
        ("tz_power", lumi::tz_power),
        ("tz_switch_type", lumi::tz_switch_type),
        ("tz_interlock", lumi::tz_interlock),
        ("tz_auto_off", lumi::tz_auto_off),
        ("tz_overload_protection", lumi::tz_overload_protection),
        ("tz_socket_button_lock", lumi::tz_socket_button_lock),
        ("tz_button_switch_mode", lumi::tz_button_switch_mode),
        ("tz_sensitivity", lumi::tz_sensitivity),
        ("tz_dimmer_mode", lumi::tz_dimmer_mode),
        ("tz_selftest", lumi::tz_selftest),
        ("tz_vibration_sensitivity", lumi::tz_vibration_sensitivity),
    ] {
        FuncRegistration::new(name).set_into_module(&mut m, f);
    }
    FuncRegistration::new("tz_detector").set_into_module(
        &mut m,
        |name: &str| -> RhaiResult<ToZigbee> {
            lumi::tz_detector(name)
                .ok_or_else(|| format!("lumi::tz_detector: unknown '{name}'").into())
        },
    );
    FuncRegistration::new("fz_operation_mode_basic")
        .set_into_module(&mut m, || lumi::fz_operation_mode_basic(false));
    FuncRegistration::new("tz_switch_operation_mode_basic")
        .set_into_module(&mut m, || lumi::tz_switch_operation_mode_basic(true));
    FuncRegistration::new("tz_switch_operation_mode_basic").set_into_module(&mut m, |args: Map| {
        lumi::tz_switch_operation_mode_basic(
            args.get("get")
                .and_then(|g| g.as_bool().ok())
                .unwrap_or(true),
        )
    });
    for (name, f) in [
        (
            "manu_specific_cluster",
            lumi::manu_specific_cluster as fn() -> Extend,
        ),
        (
            "outage_count_restore_bind_reporting",
            lumi::outage_count_restore_bind_reporting,
        ),
        ("vibration_analog", lumi::vibration_analog),
        ("p1_action", lumi::p1_action),
        ("p1_battery", lumi::p1_battery),
        ("p1_detection_distance", lumi::p1_detection_distance),
        ("rgb_effect_colors", lumi::rgb_effect_colors),
        ("rgb_effect_segments", lumi::rgb_effect_segments),
        ("segment_colors", lumi::segment_colors),
        ("t1m_effect", lumi::t1m_effect),
    ] {
        FuncRegistration::new(name).set_into_module(&mut m, f);
    }
    FuncRegistration::new("battery")
        .set_into_module(&mut m, || lumi::battery(lumi::BatteryArgs::default()));
    FuncRegistration::new("battery").set_into_module(&mut m, |args: Map| -> RhaiResult<Extend> {
        let d = lumi::BatteryArgs::default();
        let attribute = |key: &str, default: u32| -> RhaiResult<u32> {
            match args.get(key) {
                Some(v) => u32::try_from(v.as_int()?).map_err(|e| e.to_string().into()),
                None => Ok(default),
            }
        };
        Ok(lumi::battery(lumi::BatteryArgs {
            cluster: args.get("cluster").map_or(d.cluster, ToString::to_string),
            percentage_attribute: attribute("percentage_attribute", d.percentage_attribute)?,
            voltage_attribute: attribute("voltage_attribute", d.voltage_attribute)?,
            voltage_to_percentage: voltage_to_percentage(&args)?,
        }))
    });
    FuncRegistration::new("zigbee_ota").set_into_module(&mut m, lumi::zigbee_ota);
    m
}
