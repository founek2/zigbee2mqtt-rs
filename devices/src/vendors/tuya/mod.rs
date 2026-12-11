//! Tuya (herdsman-converters `lib/tuya.ts`): datapoints, time sync, base extends.

use parking_lot::Mutex;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::json;

use crate::RespondImpl;
use crate::command_types;
use crate::converters::{fz, msg_processed, read};
use crate::exposes::{Expose, access};
use crate::{
    Action, CustomCluster, EventHook, Extend, Fields, FromZigbee, Meta, Payload, Poll, Responder,
    ZclAction, ZclMessage,
};
use protocol::types::Ieee;
use protocol::zcl::specific::ClusterCommand;
use protocol::zcl::specific::manu_specific_tuya::{self, McuGatewayConnectionStatus, McuSyncTime};
use protocol::zcl::{UTC_EPOCH, buffalo, dt};

mod breakers;
mod buttons;
mod cover;
mod datapoints;
mod decoders;
mod dp_extends;
mod firmware;
mod inching;
mod led;
mod legacy;
mod light;
mod local;
mod lookups;
mod metering;
mod siren;
mod switch;
mod text;
mod thermostat_values;
mod thresholds;
mod ts110e;
mod value_converters;
mod value_lookups;
mod weather;

pub use buttons::{
    fz_multi_action, fz_operation_mode, fz_switch_scene, on_off_action_legacy, tz_operation_mode,
};
pub use cover::{
    cover_cluster, cover_switch_type, fz_backlight_mode_off_on, fz_cover_options,
    fz_cover_options_2, fz_switch_type_curtain, fz_ts130f_cover_position, ts130f,
    tz_cover_calibration, tz_cover_reversal, tz_moes_cover_calibration, tz_switch_type_curtain,
    tz_ts130f_cover_position,
};
pub use datapoints::{
    Datapoint, SendCommand, Skip, data_value, datapoints, datapoints_with, parse_datapoints,
    send_datapoint_with,
};
pub use dp_extends::{
    DpConvert, DpHandler, DpLight, LightDp, NumericExpose, combine_actions, dp_binary,
    dp_enum_lookup, dp_light, dp_numeric,
};
pub use led::{fz_led_controller, tz_led_control, tz_led_controller};
pub use legacy::{
    fz_air_quality, fz_dinrail_switch, fz_legacy_cover, fz_legacy_switch, fz_moes_switch,
    fz_ts0222, fz_water_leak, legacy_cover, tz_legacy_cover_control, tz_legacy_cover_options,
    tz_legacy_switch_state, tz_moes_switch,
};
pub use light::{MinBrightness, TuyaLightArgs, tuya_light, tz_do_not_disturb};
pub use local::tz_ts0504b_color;
pub use lookups::{ConditionalLookup, LookupCase, LookupTable};
pub use metering::{PollWhen, electricity_measurement_poll, ts011f_electrical_measurement};
pub use siren::{fz_ts0216_siren, tz_ts0216_alarm, tz_ts0216_duration, tz_ts0216_volume};
pub use switch::{
    ElectricalMeasurements, Feature, OnOffOptions, fz_backlight_mode_low_medium_high,
    fz_indicator_mode, fz_power_on_behavior_1, fz_power_on_behavior_2, fz_power_outage_memory,
    fz_relay_din_led_indicator, fz_switch_type, led_indicator, on_off,
    tz_backlight_indicator_mode_1, tz_backlight_indicator_mode_2, tz_power_on_behavior_1,
    tz_power_on_behavior_2, tz_relay_din_led_indicator, tz_switch_type,
};
pub use thermostat_values::{ModeMap, ModeState};
pub use ts110e::{
    fz_ts110e, fz_ts110e_light_type, fz_ts110e_switch_type, tz_ts110e_light_onoff_brightness,
    tz_ts110e_onoff_brightness, tz_ts110e_options,
};
#[cfg(test)]
pub use value_converters::DpValue;
pub use value_converters::{ENUM_KEY, LookupValue, ValueConverter, enum_of};
pub use weather::{M8PRO_WEATHER_CONDITIONS, WeatherArgs, weather_forecast};

pub const CLUSTER: &str = "manuSpecificTuya";

/// Datapoint types (`dataTypes` of lib/legacy.ts)
pub mod dp_type {
    pub const RAW: u8 = 0;
    pub const BOOL: u8 = 1;
    pub const VALUE: u8 = 2;
    pub const STRING: u8 = 3;
    pub const ENUM: u8 = 4;
    pub const BITMAP: u8 = 5;
}

/// A `manuSpecificTuya` command of herdsman's table.
fn tuya_command<C: ClusterCommand>(command: C, disable_response: bool) -> Action {
    Action::Zcl(ZclAction::cluster_command(&command).disable_response(disable_response))
}

/// `mcuSyncTime`: UTC and local time (big endian u32), counted from 1970 or 2000.
#[expect(
    clippy::cast_possible_truncation,
    reason = "Tuya time sync carries the seconds as a wrapping u32"
)]
pub fn sync_time_command(time_start: &str, utc_now: i64, local_offset_secs: i64) -> McuSyncTime {
    let utc = if time_start == "2000" {
        utc_now - UTC_EPOCH
    } else {
        utc_now
    };
    let local = utc + local_offset_secs;
    let mut payload = (utc as u32).to_be_bytes().to_vec();
    payload.extend_from_slice(&(local as u32).to_be_bytes());
    McuSyncTime {
        payload_size: 8,
        payload,
    }
}

fn sync_time(time_start: &str) -> Action {
    tuya_command(sync_time_now(time_start), false)
}

/// [`sync_time_command`] with the time now.
fn sync_time_now(time_start: &str) -> McuSyncTime {
    sync_time_command(
        time_start,
        model::util::now_ms() / 1000,
        model::util::local_utc_offset_secs(),
    )
}

/// A device's own `mcuSyncTime` answer (counted from 1970) with `disableDefaultResponse`: Rhai
/// `tuya::sync_time()` (tuya.ts ZT08).
#[must_use]
pub fn sync_time_without_default_response() -> Action {
    Action::Zcl(ZclAction::cluster_command(&sync_time_now("1970")).disable_default_response(true))
}

/// `tuyaBase`'s converter: answers `mcuSyncTime` (unless `time_start` is `off`), with
/// `force_time_updates` also sends the time on any Tuya message once an hour, and answers
/// `mcuGatewayConnectionStatus`.
fn respond(
    default_time_start: &str,
    next_update: Option<&Mutex<HashMap<Ieee, Instant>>>,
    msg: &ZclMessage,
    meta: &Meta,
) -> Vec<Action> {
    let ieee = meta.device.ieee_addr;
    let force =
        next_update.is_some_and(|m| m.lock().get(&ieee).is_none_or(|t| *t < Instant::now()));
    let time_start = match meta.options.get_str("time_start") {
        Some(t @ ("1970" | "2000" | "off")) => t,
        Some(other) => {
            tracing::warn!("Invalid option \"{other}\" for {ieee}.time_start, using default");
            default_time_start
        }
        None => default_time_start,
    };
    if time_start != "off" && (msg.msg_type.command_name() == Some("mcuSyncTime") || force) {
        if let Some(m) = next_update {
            m.lock()
                .insert(ieee, Instant::now() + Duration::from_secs(3600));
        }
        return vec![sync_time(time_start)];
    }
    if msg.msg_type.command_name() == Some("mcuGatewayConnectionStatus") {
        // 0x01: the gateway is connected to the internet
        let connected = McuGatewayConnectionStatus {
            payload_size: 1,
            payload: 0x01,
        };
        return vec![tuya_command(connected, true)];
    }
    vec![]
}

/// `tuyaOptions.timeStart(default)`
pub fn time_start_option(default: &str) -> Expose {
    Expose::enumeration("time_start", access::SET, vec![json!("1970"), json!("2000"), json!("off")]).with_description(&format!(
        "Reply to Tuya-specific time synchronization requests: \"1970\" - Reply with seconds since 1970/01/01 (recommended, should stop the device from asking), \"2000\" - Reply with seconds since 2000/01/01 (use if the weekday is wrong with 1970), \"off\" - Don't reply (use if replying causes too much traffic). Default for this device: \"{default}\""
    ))
}

/// `addManuSpecificTuya2Cluster`
fn manu_specific_tuya_2() -> CustomCluster {
    CustomCluster::new(
        0xe002,
        "manuSpecificTuya2",
        &[
            (0xd00a, "alarmTemperatureMax", dt::INT16),
            (0xd00b, "alarmTemperatureMin", dt::INT16),
            (0xd00d, "alarmHumidityMax", dt::INT16),
            (0xd00e, "alarmHumidityMin", dt::INT16),
            (0xd00f, "alarmHumidity", dt::ENUM8),
            (0xd006, "alarmTemperature", dt::ENUM8),
            (0xd010, "unknown", dt::UINT8),
        ],
        None,
    )
}

/// `addTuyaGenBasicCluster`, `addTuyaGenGroupsCluster`, `addTuyaGenLevelCtrlCluster`: commands
/// added to a standard cluster.
fn commands_cluster(id: u16, name: &str, commands: serde_json::Value) -> CustomCluster {
    CustomCluster::new(id, name, &[], None).with_commands(commands, json!({}))
}

/// `addManuSpecificTuya3Cluster`
fn manu_specific_tuya_3() -> CustomCluster {
    CustomCluster::new(
        0xe001,
        "manuSpecificTuya3",
        &[
            (0xd010, "powerOnBehavior", dt::ENUM8),
            (0xd020, "switchMode", dt::ENUM8),
            (0xd030, "switchType", dt::ENUM8),
        ],
        None,
    )
    .with_commands(
        json!({
            "setOptions1": {"name": "setOptions1", "ID": 0xe5,
                            "parameters": [{"name": "data", "type": buffalo::BUFFER}]},
            "setOptions2": {"name": "setOptions2", "ID": 0xe6,
                            "parameters": [{"name": "data", "type": buffalo::BUFFER}]},
            "setOptions3": {"name": "setOptions3", "ID": 0xe7,
                            "parameters": [{"name": "data", "type": buffalo::BUFFER}]},
        }),
        json!({}),
    )
}

/// `addTuyaCommonPrivateCluster` (`tuya::common_private_cluster()`)
pub fn common_private_cluster() -> Extend {
    Extend {
        custom_clusters: vec![CustomCluster::new(
            0xe000,
            "manuSpecificTuya4",
            &[
                (0xd001, "random_timing", dt::CHAR_STR),
                (0xd002, "cycle_timing", dt::CHAR_STR),
                (0xd003, "inching", dt::CHAR_STR),
            ],
            None,
        )
        .with_commands(
            json!({
                "setRandomTiming": {"name": "setRandomTiming", "ID": 0xf7,
                                    "parameters": [{"name": "payload", "type": buffalo::BUFFER}]},
                "setCycleTiming": {"name": "setCycleTiming", "ID": 0xf8,
                                   "parameters": [{"name": "payload", "type": buffalo::BUFFER}]},
                "setInchingSwitch": {"name": "setInchingSwitch", "ID": 0xfb,
                                     "parameters": [{"name": "payload", "type": buffalo::BUFFER}]},
            }),
            json!({}),
        )],
        ..Default::default()
    }
}

/// `addTuyaGenOnOffCluster`
fn gen_on_off_cluster() -> CustomCluster {
    CustomCluster::new(
        0x0006,
        "genOnOff",
        &[
            (0x5000, "tuyaBacklightSwitch", dt::ENUM8),
            (0x8001, "tuyaBacklightMode", dt::ENUM8),
            (0x8002, "moesStartUpOnOff", dt::ENUM8),
            (0x8004, "tuyaOperationMode", dt::ENUM8),
        ],
        None,
    )
    .with_commands(
        json!({
            "tuyaCountdown": {"name": "tuyaCountdown", "ID": 0xf0,
                              "parameters": [{"name": "data", "type": buffalo::BUFFER}]},
            "tuyaAction2": {"name": "tuyaAction2", "ID": 0xfc,
                            "parameters": [{"name": "value", "type": dt::UINT8, "max": 0xff}]},
            "tuyaAction": {"name": "tuyaAction", "ID": 0xfd, "parameters": [
                {"name": "value", "type": dt::UINT8, "max": 0xff},
                {"name": "data", "type": buffalo::BUFFER}]},
        }),
        json!({}),
    )
}

/// Options of `tuya.modernExtend.tuyaBase()` (`dp` is [`datapoints`]).
#[derive(Clone, Debug, Default)]
pub struct BaseOptions {
    pub time_start: String,
    pub force_time_updates: bool,
    /// `queryOnConfigure`: a `dataQuery` makes the device start reporting
    pub query_on_configure: bool,
    /// `bindBasicOnConfigure`
    pub bind_basic_on_configure: bool,
    /// `queryOnDeviceAnnounce`: a `dataQuery` when the device announces itself
    pub query_on_device_announce: PollWhen,
    /// `queryIntervalSeconds`: a `dataQuery` this often
    pub query_interval_secs: Option<i64>,
}

/// `tuya.modernExtend.tuyaBase()`: time sync / gateway status replies, `time_start` option,
/// Tuya cluster attributes and the configure steps ("magic packet" read, query, genBasic bind).
pub fn base(o: &BaseOptions) -> Extend {
    let (time_start, force_time_updates) = (o.time_start.as_str(), o.force_time_updates);
    let default = time_start.to_string();
    let next_update = force_time_updates.then(|| Arc::new(Mutex::new(HashMap::new())));
    let types = command_types([
        "mcuSyncTime",
        "mcuGatewayConnectionStatus",
        "dataResponse",
        "dataReport",
        "dataReportAlt",
        "activeStatusReport",
        "activeStatusReportAlt",
    ]);
    Extend {
        options: vec![time_start_option(time_start)],
        responders: vec![
            Responder {
                cluster: CLUSTER.into(),
                types: types.to_vec(),
                respond: RespondImpl::Native(Arc::new(move |msg, meta| {
                    respond(&default, next_update.as_deref(), msg, meta)
                })),
            },
            firmware::mcu_version_responder(),
        ],
        configure: base_configure(o),
        on_event: o
            .query_on_device_announce
            .wrap(data_query())
            .map(|a| EventHook::on_announce(vec![a]))
            .into_iter()
            .collect(),
        poll: o
            .query_interval_secs
            .map(|interval_secs| Poll {
                interval_secs,
                option: None,
                actions: vec![data_query()],
            })
            .into_iter()
            .collect(),
        custom_clusters: vec![
            commands_cluster(
                0x0000,
                "genBasic",
                json!({
                    "tuyaSetup": {"name": "tuyaSetup", "ID": 0xf0, "parameters": []},
                }),
            ),
            commands_cluster(
                0x0004,
                "genGroups",
                json!({
                    "miboxerSetZones": {"name": "miboxerSetZones", "ID": 0xf0,
                                        "parameters": [{"name": "zones", "type": buffalo::LIST_MIBOXER_ZONES}]},
                }),
            ),
            gen_on_off_cluster(),
            commands_cluster(
                0x0008,
                "genLevelCtrl",
                json!({
                    "moveToLevelTuya": {"name": "moveToLevelTuya", "ID": 0xf0, "parameters": [
                        {"name": "level", "type": dt::UINT16, "max": 0xffff},
                        {"name": "transtime", "type": dt::UINT16, "max": 0xffff},
                    ]},
                }),
            ),
            manu_specific_tuya_2(),
            manu_specific_tuya_3(),
        ],
        ..Default::default()
    }
}

/// `tuyaMagicPacket()`: only `configureMagicPacket`.
pub fn magic_packet() -> Extend {
    Extend {
        configure: base_configure(&BaseOptions::default())
            .into_iter()
            .take(1)
            .collect(),
        ..Default::default()
    }
}

/// `configureMagicPacket` (unsupported attributes are ignored), `configureQuery`,
/// `configureBindBasic`. (`tuyaFirmwareId`, the MCU version as firmware, isn't ported.)
/// `dataQuery` to the first endpoint: the device reports all its datapoints.
fn data_query() -> Action {
    tuya_command(manu_specific_tuya::DataQuery, false).with_default_endpoint(1)
}

fn base_configure(o: &BaseOptions) -> Vec<Action> {
    let mut configure = vec![Action::Optional(Box::new(read(
        "genBasic",
        &[
            "manufacturerName",
            "zclVersion",
            "appVersion",
            "modelId",
            "powerSource",
            "65534",
        ],
    )))];
    if o.query_on_configure {
        configure.push(data_query());
    }
    configure.push(firmware::firmware_id());
    if o.bind_basic_on_configure {
        configure.push(Action::Zcl(ZclAction::Bind {
            endpoint: Some(1),
            cluster: "genBasic".into(),
            to: None,
        }));
    }
    configure
}

/// `tuya.fz.on_off_action`: button clicks (genOnOff `tuyaAction`), prefixed with the button
/// number on devices with several endpoints (but not TS0041 / TS0041A).
pub fn fz_on_off_action() -> FromZigbee {
    fz(
        "genOnOff",
        command_types(["tuyaAction"]),
        vec![],
        Arc::new(|msg, meta| {
            if msg_processed(msg, meta) {
                return None;
            }
            let click = match msg.data.get_u64("value") {
                Some(0) => "single",
                Some(1) => "double",
                Some(2) => "hold",
                _ => "undefined",
            };
            let single_button = meta.device.ep_list.len() == 1
                || matches!(meta.device.model_id.as_deref(), Some("TS0041A" | "TS0041"));
            let button = match msg.endpoint {
                _ if single_button => String::new(),
                ep @ 1..=8 => format!("{ep}_"),
                _ => "undefined_".into(),
            };
            Some(Payload::from_iter([(
                "action".to_string(),
                json!(format!("{button}{click}")),
            )]))
        }),
    )
}
