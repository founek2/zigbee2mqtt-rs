//! SONOFF (herdsman-converters `devices/sonoff.ts` `sonoffExtend`): eWeLink cluster extends.

mod eink;
pub mod energy;
mod helpers;
mod irrigation;
mod remote_source;
mod scenes;
mod schedule;
mod sensors;
mod switch;
pub mod thermostat;
mod time;

pub use eink::{current_weather_info_02ul, remote_sensor_data};
pub use irrigation::{
    Cyclic, cyclic_irrigation, irrigation_plan_remove, irrigation_plan_removed_report,
    irrigation_plan_settings_and_report, irrigation_schedule_status, manual_default_settings,
    rain_delay, rain_delay_end_datetime, read_swvzf_record, seasonal_watering_adjustment,
    tz_on_off_fixed_on_time, valve_abnormal_state, valve_alarm_settings, water_flow_unit,
};
pub use remote_source::snzb02dr2_remote_source;
pub use scenes::local_fast_scene_configuration;
pub use schedule::weekly_schedule;
pub use sensors::{
    occupancy_zone_enable, spatial_learning, temperature_humidity_calculated_values,
};
pub use switch::{
    detach_relay_action_event, detach_relay_mode_control, external_switch_actions,
    external_switch_trigger_mode, fault_code_mini_zb1gs, fault_code_mini_zb1gsp,
    inching_control_set, programmable_stepper_sequence,
};

use serde_json::json;

use crate::database::DeviceRecord;
use crate::devices::{Action, CustomAttribute, CustomCluster, Extend, ZclAction};
use crate::protocol::zcl::dt;

pub const CLUSTER: &str = "customClusterEwelink";

/// `Zcl.ManufacturerCode.SHENZHEN_COOLKIT_TECHNOLOGY_CO_LTD`
pub const MANUFACTURER_CODE: u16 = 0x1286;

/// `sonoffExtend.addCustomClusterEwelink()`
pub fn ewelink_cluster() -> Extend {
    let a = |id: u16, name: &str, data_type: u8| CustomAttribute {
        id,
        name: name.into(),
        data_type,
        manufacturer_code: None,
    };
    let mut attributes = vec![
        a(0x0001, "networkLed", dt::BOOL),
        a(0x0002, "backLight", dt::BOOL),
        a(0x0010, "faultCode", dt::INT32),
        a(0x0012, "radioPower", dt::INT16),
    ];
    attributes.push(CustomAttribute {
        manufacturer_code: Some(MANUFACTURER_CODE),
        ..a(0x0012, "radioPowerWithManuCode", dt::INT16)
    });
    attributes.extend([
        a(0x0014, "delayedPowerOnState", dt::BOOL),
        a(0x0015, "delayedPowerOnTime", dt::UINT16),
        a(0x0016, "externalTriggerMode", dt::UINT8),
        a(0x0017, "detachRelayMode", dt::BOOL),
        a(0x0018, "deviceWorkMode", dt::UINT8),
        a(0x0019, "detachRelayMode2", dt::BITMAP8),
        a(0x5001, "motorTravelCalibrationAction", dt::UINT8),
        a(0x5011, "lackWaterCloseValveTimeout", dt::UINT16),
        a(0x5012, "motorTravelCalibrationStatus", dt::UINT8),
        a(0x5013, "motorRunStatus", dt::UINT8),
        a(0x6038, "singleSwitchMode", dt::BOOL),
        a(0x7004, "acCurrentCurrentValue", dt::UINT32),
        a(0x7005, "acCurrentVoltageValue", dt::UINT32),
        a(0x7006, "acCurrentPowerValue", dt::UINT32),
        a(0x7007, "outlet_control_protect", dt::UINT8),
        a(0x7009, "energyToday", dt::UINT32),
        a(0x700a, "energyMonth", dt::UINT32),
        a(0x700b, "energyYesterday", dt::UINT32),
        a(0x001d, "setCalibrationAction", dt::CHAR_STR),
        a(0x001e, "calibrationStatus", dt::UINT8),
        a(0x0020, "calibrationProgress", dt::UINT8),
        a(0x4001, "minBrightnessThreshold", dt::UINT8),
        a(0x4002, "maxBrightnessThreshold", dt::UINT8),
        a(0x4003, "dimmingLightRate", dt::UINT8),
        a(0x001f, "transitionTime", dt::UINT32),
        a(0x4006, "levelForCalibration", dt::UINT8),
        a(0x0022, "programmableStepperSequence", dt::ARRAY),
        a(0x0028, "detachRelayActionEvent", dt::UINT8),
    ]);
    Extend {
        custom_clusters: vec![CustomCluster {
            id: 0xfc11,
            name: CLUSTER.into(),
            attributes,
            manufacturer_code: None,
        }],
        ..Default::default()
    }
}

/// `firmwareSupportFeaturesVersion(version, "higher", {modelID})`
pub fn firmware_at_least(device: &DeviceRecord, version: &str, model_id: Option<&str>) -> bool {
    device.firmware_supports(version, true, model_id)
}

/// `ewelinkBattery()`: 3600/7200 reporting prevents disconnects
pub fn ewelink_battery() -> Extend {
    let mut args = crate::devices::extends::BatteryArgs {
        voltage: true,
        voltage_reporting: true,
        ..Default::default()
    };
    args.percentage_reporting_config = Some(crate::devices::extends::ReportingConfig {
        min: 3600,
        max: 7200,
        change: 2.0,
    });
    args.voltage_reporting_config = Some(crate::devices::extends::ReportingConfig {
        min: 3600,
        max: 7200,
        change: 100.0,
    });
    crate::devices::extends::battery(args)
}

/// `ewelinkAction()`: single / double / long press from genOnOff toggle / on / off
pub fn ewelink_action() -> Extend {
    Extend {
        exposes: vec![crate::devices::exposes::presets::action(vec![
            json!("single"),
            json!("double"),
            json!("long"),
        ])],
        from_zigbee: vec![crate::devices::converters::fz_ewelink_action()],
        configure: vec![Action::ForEachEndpoint {
            endpoints: crate::devices::EndpointSelector::OutputCluster("genOnOff".into()),
            actions: vec![Action::Zcl(ZclAction::Bind {
                endpoint: None,
                cluster: "genOnOff".into(),
            })],
        }],
        ..Default::default()
    }
}
