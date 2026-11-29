//! Tuya (herdsman-converters `lib/tuya.ts`): datapoints, time sync, base extends.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{Value as Json, json};

use crate::devices::RespondImpl;
use crate::devices::command_types;
use crate::devices::converters::{fz, msg_processed, read};
use crate::devices::exposes::{Expose, access, presets};
use crate::devices::{
    Action, CustomAttribute, CustomCluster, Extend, FromZigbee, Meta, Payload, Poll, Responder,
    ZclAction, ZclMessage,
};
use crate::protocol::zcl::dt;

mod datapoints;
mod decoders;
mod thresholds;
mod value_converters;

pub use datapoints::{Datapoint, data_value, datapoints, parse_datapoints, send_datapoint};
pub use value_converters::{LookupValue, ValueConverter};

pub const CLUSTER: &str = "manuSpecificTuya";
/// `dataRequest`
const DATA_REQUEST: u8 = 0x00;
/// `dataQuery`
const DATA_QUERY: u8 = 0x03;
const MCU_SYNC_TIME: u8 = 0x24;
const MCU_GATEWAY_CONNECTION_STATUS: u8 = 0x25;
/// `constants.OneJanuary2000` in seconds.
const ONE_JANUARY_2000: i64 = 946_684_800;

/// Datapoint types (`dataTypes` of lib/legacy.ts)
pub mod dp_type {
    pub const RAW: u8 = 0;
    pub const BOOL: u8 = 1;
    pub const VALUE: u8 = 2;
    pub const STRING: u8 = 3;
    pub const ENUM: u8 = 4;
    pub const BITMAP: u8 = 5;
}

fn command(id: u8, payload: Vec<u8>, disable_response: bool) -> Action {
    Action::Zcl(ZclAction::Command {
        endpoint: None,
        cluster: CLUSTER.into(),
        command: id,
        cluster_specific: true,
        payload,
        manufacturer_code: None,
        disable_response,
    })
}

/// Payload of `mcuSyncTime`: `payloadSize` (uint16) + UTC and local time (big endian u32),
/// counted from 1970 or 2000.
#[expect(
    clippy::cast_possible_truncation,
    reason = "Tuya time sync carries the seconds as a wrapping u32"
)]
pub fn sync_time_payload(time_start: &str, utc_now: i64, local_offset_secs: i64) -> Vec<u8> {
    let utc = if time_start == "2000" {
        utc_now - ONE_JANUARY_2000
    } else {
        utc_now
    };
    let local = utc + local_offset_secs;
    let mut p = 8u16.to_le_bytes().to_vec();
    p.extend_from_slice(&(utc as u32).to_be_bytes());
    p.extend_from_slice(&(local as u32).to_be_bytes());
    p
}

fn sync_time(time_start: &str) -> Action {
    let now = chrono::Local::now();
    command(
        MCU_SYNC_TIME,
        sync_time_payload(
            time_start,
            now.timestamp(),
            now.offset().local_minus_utc().into(),
        ),
        false,
    )
}

/// `tuyaBase`'s converter: answers `mcuSyncTime` (unless `time_start` is `off`), with
/// `force_time_updates` also sends the time on any Tuya message once an hour, and answers
/// `mcuGatewayConnectionStatus`.
fn respond(
    default_time_start: &str,
    next_update: Option<&Mutex<HashMap<String, Instant>>>,
    msg: &ZclMessage,
    meta: &Meta,
) -> Vec<Action> {
    let ieee = &meta.device.ieee_addr;
    let force = next_update.is_some_and(|m| {
        m.lock()
            .expect("poisoned")
            .get(ieee)
            .is_none_or(|t| *t < Instant::now())
    });
    let time_start = match meta.options.get("time_start").and_then(Json::as_str) {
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
                .expect("poisoned")
                .insert(ieee.clone(), Instant::now() + Duration::from_secs(3600));
        }
        return vec![sync_time(time_start)];
    }
    if msg.msg_type.command_name() == Some("mcuGatewayConnectionStatus") {
        // 0x01: the gateway is connected to the internet
        return vec![command(
            MCU_GATEWAY_CONNECTION_STATUS,
            vec![0x01, 0x00, 0x01],
            true,
        )];
    }
    vec![]
}

/// `tuyaOptions.timeStart(default)`
pub fn time_start_option(default: &str) -> Expose {
    Expose::enumeration("time_start", access::SET, vec![json!("1970"), json!("2000"), json!("off")]).with_description(&format!(
        "Reply to Tuya-specific time synchronization requests: \"1970\" - Reply with seconds since 1970/01/01 (recommended, should stop the device from asking), \"2000\" - Reply with seconds since 2000/01/01 (use if the weekday is wrong with 1970), \"off\" - Don't reply (use if replying causes too much traffic). Default for this device: \"{default}\""
    ))
}

/// `addTuyaGenOnOffCluster`
fn gen_on_off_cluster() -> CustomCluster {
    let attr = |id: u16, name: &str| CustomAttribute {
        id,
        name: name.into(),
        data_type: dt::ENUM8,
        manufacturer_code: None,
    };
    CustomCluster {
        id: 0x0006,
        name: "genOnOff".into(),
        attributes: vec![
            attr(0x5000, "tuyaBacklightSwitch"),
            attr(0x8001, "tuyaBacklightMode"),
            attr(0x8002, "moesStartUpOnOff"),
            attr(0x8004, "tuyaOperationMode"),
        ],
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
        responders: vec![Responder {
            cluster: CLUSTER.into(),
            types: types.to_vec(),
            respond: RespondImpl::Native(Arc::new(move |msg, meta| {
                respond(&default, next_update.as_deref(), msg, meta)
            })),
        }],
        configure: base_configure(o),
        custom_clusters: vec![gen_on_off_cluster()],
        ..Default::default()
    }
}

/// `configureMagicPacket` (unsupported attributes are ignored), `configureQuery`,
/// `configureBindBasic`. (`tuyaFirmwareId`, the MCU version as firmware, isn't ported.)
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
        configure.push(command(DATA_QUERY, vec![], false).with_default_endpoint(1));
    }
    if o.bind_basic_on_configure {
        configure.push(Action::Zcl(ZclAction::Bind {
            endpoint: Some(1),
            cluster: "genBasic".into(),
        }));
    }
    configure
}

/// `tuya.modernExtend.electricityMeasurementPoll()`
pub fn electricity_measurement_poll(electrical_measurement: bool, metering: bool) -> Extend {
    let mut actions = vec![];
    if electrical_measurement {
        actions.push(read(
            "haElectricalMeasurement",
            &["rmsVoltage", "rmsCurrent", "activePower"],
        ));
    }
    if metering {
        actions.push(read("seMetering", &["currentSummDelivered"]));
    }
    Extend {
        options: vec![presets::measurement_poll_interval()],
        poll: vec![Poll {
            interval_secs: 60,
            option: Some("measurement_poll_interval".into()),
            actions,
        }],
        ..Default::default()
    }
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
            let click = match msg.data.get("value").and_then(Json::as_u64) {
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
