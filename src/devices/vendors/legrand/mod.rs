//! Legrand / BTicino (herdsman-converters `lib/legrand.ts`): the manufacturer specific clusters
//! (`legrandExtend`), `onEvent` and the converters (`fzLegrand`, `tzLegrand`, in `converters`).

mod converters;

pub use converters::{
    fz_binary_input_moving, fz_binary_input_on_off, fz_cluster_fc01, fz_master_switch_center,
    fz_pilot_wire_mode, fz_power_alarm, fz_scenes, stop_poll_on_checkin, tz_auto_mode, tz_identify,
    tz_led_mode, tz_legrand_device_mode, tz_pilot_wire_mode, tz_power_alarm,
};

use super::custom_cluster;
use crate::devices::{Action, EventHook, Extend, ZclAction};
use crate::protocol::zcl::dt;

/// `Zcl.ManufacturerCode.LEGRAND_GROUP`
pub const MANUFACTURER_CODE: u16 = 0x1021;

/// `legrandOptions`: `{manufacturerCode: LEGRAND_GROUP, disableDefaultResponse: true}`.
fn legrand_options(action: ZclAction) -> Action {
    Action::Zcl(
        action
            .manufacturer(MANUFACTURER_CODE)
            .disable_response(true),
    )
}

/// `legrandExtend.addLegrandDevicesCluster()`: `manuSpecificLegrandDevices` (0xfc01).
pub fn devices_cluster() -> Extend {
    custom_cluster(
        0xfc01,
        "manuSpecificLegrandDevices",
        MANUFACTURER_CODE,
        &[
            (0x0000, "deviceMode", dt::DATA16),
            (0x0001, "ledInDark", dt::BOOL),
            (0x0002, "ledIfOn", dt::BOOL),
        ],
    )
}

/// `legrandExtend.addLegrandDevices2Cluster()`: `manuSpecificLegrandDevices2` (0xfc40, pilot
/// wire). Its `command0` is sent raw by [`tz_pilot_wire_mode`].
pub fn devices2_cluster() -> Extend {
    custom_cluster(
        0xfc40,
        "manuSpecificLegrandDevices2",
        MANUFACTURER_CODE,
        &[(0x0000, "pilotWireMode", dt::ENUM8)],
    )
}

/// `legrandExtend.addLegrandDevices3Cluster()`: `manuSpecificLegrandDevices3` (0xfc41), only
/// `command0`, sent raw by [`tz_auto_mode`].
pub fn devices3_cluster() -> Extend {
    custom_cluster(
        0xfc41,
        "manuSpecificLegrandDevices3",
        MANUFACTURER_CODE,
        &[],
    )
}

/// `legrandExtend.addLegrandClosuresWindowCovering()`
pub fn closures_window_covering_cluster() -> Extend {
    custom_cluster(
        0x0102,
        "closuresWindowCovering",
        MANUFACTURER_CODE,
        &[
            (0xf001, "stepPositionLift", dt::ENUM8),
            (0xf002, "calibrationMode", dt::ENUM8),
            (0xf003, "targetPositionTiltPercentage", dt::ENUM8),
            (0xf004, "stepPositionTilt", dt::ENUM8),
        ],
    )
}

/// `legrandExtend.addLegrandHaElectricalMeasurement()`: the power alarm attributes.
pub fn ha_electrical_measurement_cluster() -> Extend {
    custom_cluster(
        0x0b04,
        "haElectricalMeasurement",
        MANUFACTURER_CODE,
        &[
            (0xf001, "powerAlarmEnabled", dt::BOOL),
            (0xf002, "powerAlarmWhThreshold", dt::INT16),
        ],
    )
}

/// `readInitialBatteryState` (`onEvent`): on `deviceAnnounce` read the battery voltage of
/// endpoint 1.
pub fn read_initial_battery_state() -> Extend {
    let read = ZclAction::read("genPowerCfg", ["batteryVoltage"]).endpoint(1);
    Extend {
        on_event: vec![EventHook::on_announce(vec![legrand_options(read)])],
        ..Default::default()
    }
}
