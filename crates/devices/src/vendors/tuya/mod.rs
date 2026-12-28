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
    Action, EventHook, Extend, Fields, FromZigbee, Meta, Payload, Poll, Responder, ZclAction,
    ZclMessage,
};
use protocol::types::Ieee;
use protocol::zcl::UTC_EPOCH;
use protocol::zcl::specific::ClusterCommand;
use protocol::zcl::specific::manu_specific_tuya::{self, McuGatewayConnectionStatus, McuSyncTime};

mod breakers;
mod buttons;
mod clusters;
mod cover;
mod datapoints;
mod decoders;
mod dp_extends;
pub mod exposes;
mod firmware;
mod holiday_values;
mod inching;
mod led;
mod legacy;
mod light;
mod local;
mod lookups;
mod metering;
mod power_mode;
mod qs_zigbee_c03;
mod schedule_values;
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
    Datapoint, SendCommand, Skip, data_value, datapoint_value, datapoints, datapoints_with,
    dual_rail_datapoints, parse_datapoints, send_datapoint_with, send_datapoints,
};
pub use dp_extends::{
    DpConvert, DpHandler, DpLight, LightDp, NumericExpose, combine_actions, dp_binary,
    dp_enum_lookup, dp_extend, dp_light, dp_numeric,
};
pub use led::{fz_led_controller, tz_led_control, tz_led_controller};
pub use legacy::thermostat::*;
pub use legacy::{
    cover_state_enums, fz_air_quality, fz_dinrail_switch, fz_legacy_cover, fz_legacy_switch,
    fz_moes_switch, fz_nous_lcd_sensor, fz_ts0222, fz_tuya_dimmer, fz_tuya_light_wz5,
    fz_water_leak, fz_zb003x, fz_zb003x_attr, fz_zb003x_occupancy, fz_zb006x_settings,
    is_cover_inverted, legacy_cover, send_legacy_datapoint, tz_data_point_test,
    tz_legacy_cover_control, tz_legacy_cover_options, tz_legacy_switch_state, tz_moes_switch,
    tz_nous_lcd_sensor, tz_tuya_dimmer_level, tz_tuya_dimmer_state, tz_tuya_light_wz5, tz_zb003x,
    tz_zb006x_settings,
};
pub use light::{MinBrightness, TuyaLightArgs, tuya_light, tz_do_not_disturb};
pub use local::{tz_local_led_control, tz_ts0504b_color};
pub use lookups::{ConditionalLookup, LookupCase, LookupTable};
pub use metering::{PollWhen, electricity_measurement_poll, ts011f_electrical_measurement};
pub use qs_zigbee_c03::qs_zigbee_c03_cover;
pub use siren::{fz_ts0216_siren, tz_ts0216_alarm, tz_ts0216_duration, tz_ts0216_volume};
pub use switch::{
    ElectricalMeasurements, Feature, OnOffOptions, fz_backlight_mode_low_medium_high,
    fz_indicator_mode, fz_power_on_behavior_1, fz_power_on_behavior_2, fz_power_outage_memory,
    fz_relay_din_led_indicator, fz_switch_type, led_indicator, on_off,
    tz_backlight_indicator_mode_1, tz_backlight_indicator_mode_2, tz_power_on_behavior_1,
    tz_power_on_behavior_2, tz_relay_din_led_indicator, tz_switch_type,
};
pub use thermostat_values::{ModeMap, ModeState};
pub(crate) use thermostat_values::{ScheduleRange, schedule_from, schedule_to};
pub use ts110e::{
    fz_ts110e, fz_ts110e_light_or_switch_type, fz_ts110e_light_type, fz_ts110e_switch_type,
    tz_ts110e_light_onoff_brightness, tz_ts110e_onoff_brightness, tz_ts110e_options,
};
#[cfg(test)]
pub use value_converters::{DpValue, ToDevice};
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

/// A `manuSpecificTuya` command of herdsman's table, with herdsman's options.
fn tuya_command<C: ClusterCommand>(command: C, options: CommandOptions) -> Action {
    let action = ZclAction::cluster_command(&command)
        .disable_response(options.disable_response)
        .disable_default_response(options.disable_default_response);
    Action::Zcl(action)
}

/// The options herdsman sends a Tuya command with (`{}` by default).
#[derive(Clone, Copy, Default)]
struct CommandOptions {
    disable_response: bool,
    disable_default_response: bool,
}

/// `{disableDefaultResponse: true}`: how `sendDataPoints` sends datapoints.
const NO_DEFAULT_RESPONSE: CommandOptions = CommandOptions {
    disable_response: false,
    disable_default_response: true,
};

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
    tuya_command(sync_time_now(time_start), CommandOptions::default())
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
        // `{disableResponse: true, disableDefaultResponse: true}`
        let options = CommandOptions {
            disable_response: true,
            disable_default_response: true,
        };
        return vec![tuya_command(connected, options)];
    }
    vec![]
}

/// `tuyaOptions.timeStart(default)`
pub fn time_start_option(default: &str) -> Expose {
    Expose::enumeration("time_start", access::SET, vec![json!("1970"), json!("2000"), json!("off")]).with_description(&format!(
        "Reply to Tuya-specific time synchronization requests: \"1970\" - Reply with seconds since 1970/01/01 (recommended, should stop the device from asking), \"2000\" - Reply with seconds since 2000/01/01 (use if the weekday is wrong with 1970), \"off\" - Don't reply (use if replying causes too much traffic). Default for this device: \"{default}\""
    ))
}

/// `addTuyaCommonPrivateCluster` (`tuya::common_private_cluster()`)
pub fn common_private_cluster() -> Extend {
    Extend {
        custom_clusters: vec![clusters::manu_specific_tuya_4()],
        ..Default::default()
    }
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
    /// `dp`: the query interval is the device option `data_query_interval`
    pub dp: bool,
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
        options: [time_start_option(time_start)]
            .into_iter()
            .chain(
                o.query_interval_secs
                    .filter(|_| o.dp)
                    .map(data_query_interval_option),
            )
            .collect(),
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
                option: o.dp.then(|| "data_query_interval".into()),
                actions: vec![data_query()],
            })
            .into_iter()
            .collect(),
        custom_clusters: vec![
            clusters::gen_basic(),
            clusters::gen_groups(),
            clusters::gen_on_off(),
            clusters::gen_level_ctrl(),
            clusters::manu_specific_tuya_2(),
            clusters::manu_specific_tuya_3(),
        ],
        ..Default::default()
    }
}

/// `tuya.options.dataQueryInterval(defaultSeconds)`
fn data_query_interval_option(default_seconds: i64) -> Expose {
    Expose::numeric("data_query_interval", access::SET)
        .with_unit("s")
        .with_value_max(json!(20 * 24 * 60 * 60))
        .with_description(&format!("Interval between Tuya datapoint queries (useful if your device does not automatically report data). Set to 0 or a negative value to disable polling. Default for this device: {default_seconds}"))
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

/// [`configure_magic_packet`], `configureQuery`,
/// `configureBindBasic`. (`tuyaFirmwareId`, the MCU version as firmware, isn't ported.)
/// `dataQuery` to the first endpoint: the device reports all its datapoints.
fn data_query() -> Action {
    tuya_command(manu_specific_tuya::DataQuery, CommandOptions::default()).with_default_endpoint(1)
}

/// `tuya.configureMagicPacket`: the genBasic read that makes a Tuya device talk, on its first
/// endpoint. As herdsman's `utils.ignoreUnsupportedAttribute`, an unsupported or unreportable
/// attribute is no error; any other failure (no answer) fails configure.
pub fn configure_magic_packet() -> Action {
    use protocol::zcl::status::{UNREPORTABLE_ATTRIBUTE, UNSUPPORTED_ATTRIBUTE};
    let attributes = [
        "manufacturerName",
        "zclVersion",
        "appVersion",
        "modelId",
        "powerSource",
        "65534",
    ];
    Action::OnStatus {
        actions: vec![read("genBasic", &attributes)],
        on_status: vec![
            (UNSUPPORTED_ATTRIBUTE, vec![]),
            (UNREPORTABLE_ATTRIBUTE, vec![]),
        ],
    }
}

fn base_configure(o: &BaseOptions) -> Vec<Action> {
    let mut configure = vec![configure_magic_packet()];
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
