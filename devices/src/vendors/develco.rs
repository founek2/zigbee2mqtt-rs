//! Develco / frient (herdsman-converters `lib/develco.ts`, `develcoModernExtend`).

use std::sync::Arc;

use serde_json::{Value as Json, json};

use crate::converters::{fz, fz_metering};
use crate::exposes::{Expose, access, presets};
use crate::extends::{ReportingConfig, setup_attributes};
use crate::utils::get_from_lookup;
use crate::{
    Action, CustomCluster, DeviceField, EndpointSelector, Extend, Fields, Payload, REPORT,
    RespondImpl, Responder, ZclAction,
};
use protocol::zcl::dt;

/// `Zcl.ManufacturerCode.DEVELCO`
pub const MANUFACTURER_CODE: u16 = 0x1015;

/// `addCustomClusterManuSpecificDevelcoGenBasic()`: Develco's genBasic attributes.
pub fn gen_basic_cluster() -> Extend {
    CustomCluster::new(
        0x0000,
        "genBasic",
        &[
            (0x8000, "develcoPrimarySwVersion", dt::OCTET_STR),
            (0x8020, "develcoPrimaryHwVersion", dt::OCTET_STR),
            (0x8100, "develcoLedControl", dt::BITMAP8),
            (0x8101, "develcoTxPower", dt::ENUM8),
        ],
        Some(MANUFACTURER_CODE),
    )
    .into()
}

/// `addCustomClusterManuSpecificDevelcoIasZone()`
pub fn ias_zone_cluster() -> Extend {
    CustomCluster::new(
        0x0500,
        "ssIasZone",
        &[
            (0x8000, "develcoZoneStatusInterval", dt::UINT16),
            (0x8001, "develcoAlarmOffDelay", dt::UINT16),
        ],
        Some(MANUFACTURER_CODE),
    )
    .into()
}

/// `addCustomClusterManuSpecificDevelcoAirQuality()`: the VOC cluster `0xfc03`.
pub fn air_quality_cluster() -> Extend {
    CustomCluster::new(
        0xfc03,
        "manuSpecificDevelcoAirQuality",
        &[
            (0x0000, "measuredValue", dt::UINT16),
            (0x0001, "minMeasuredValue", dt::UINT16),
            (0x0002, "maxMeasuredValue", dt::UINT16),
            (0x0003, "resolution", dt::UINT16),
        ],
        None,
    )
    .manufacturer(MANUFACTURER_CODE)
    .into()
}

/// `addCustomDevelcoSeMeteringCluster()`
pub fn se_metering_cluster() -> Extend {
    CustomCluster::new(
        0x0702,
        "seMetering",
        &[
            (0x0300, "develcoPulseConfiguration", dt::UINT16),
            (0x0301, "develcoCurrentSummation", dt::UINT48),
            (0x0302, "develcoInterfaceMode", dt::ENUM16),
        ],
        Some(MANUFACTURER_CODE),
    )
    .into()
}

/// The bytes of an octet string attribute (`Buffer`).
fn bytes(v: &Json) -> Option<Vec<u64>> {
    v.as_array()?.iter().map(Json::as_u64).collect()
}

/// `readGenBasicPrimaryVersions()`: Develco devices keep their versions in their own genBasic
/// attributes instead of `swBuildId`. Configure reads them from the first endpoint with genBasic
/// (failures ignored, sleeping devices); herdsman stores the answer as the device's software
/// build ID (`1.2.3`) and hardware version (`parseInt("12")`). Here the read response does
/// that, through a responder.
pub fn read_gen_basic_primary_versions() -> Extend {
    let read = ZclAction::read(
        "genBasic",
        ["develcoPrimarySwVersion", "develcoPrimaryHwVersion"],
    )
    .manufacturer(MANUFACTURER_CODE);
    let respond = RespondImpl::Native(Arc::new(|msg, _| {
        let mut actions = vec![];
        if let Some(sw) = msg.data.get("develcoPrimarySwVersion").and_then(bytes) {
            let joined: Vec<String> = sw.iter().map(u64::to_string).collect();
            actions.push(Action::set_device_field(
                DeviceField::SwBuildId,
                json!(joined.join(".")),
            ));
        }
        if let Some(hw) = msg.data.get("develcoPrimaryHwVersion").and_then(bytes) {
            // `Number.parseInt(bytes.join(""), 10)`: NaN (no bytes) is stored as null
            let joined: String = hw.iter().map(u64::to_string).collect();
            let version = joined.parse::<u64>().map_or(Json::Null, Json::from);
            actions.push(Action::set_device_field(DeviceField::HwVersion, version));
        }
        actions
    }));
    Extend {
        configure: vec![Action::ForEachEndpoint {
            endpoints: EndpointSelector::FirstInputCluster("genBasic".into()),
            actions: vec![Action::Optional(Box::new(Action::Zcl(read)))],
        }],
        responders: vec![Responder {
            cluster: "genBasic".into(),
            types: REPORT.to_vec(),
            respond,
        }],
        ..Default::default()
    }
}

/// `faultStatus()`: genBinaryInput `reliability` and `statusFlags` of the first endpoint with
/// the cluster.
pub fn fault_status() -> Extend {
    const RELIABILITY: [(i64, &str); 3] = [
        (0, "no_fault_detected"),
        (7, "unreliable_other"),
        (8, "process_error"),
    ];
    let reliability = Expose::enumeration(
        "reliability",
        access::STATE,
        RELIABILITY.iter().map(|(_, k)| json!(k)).collect(),
    )
    .with_description("Indicates reason if any fault");
    let fault = Expose::binary("fault", access::STATE, json!(true), json!(false))
        .with_description("Indicates whether the device are in fault state");
    let convert: crate::NativeFz = Arc::new(|msg, _| {
        let mut p = Payload::new();
        if let Some(v) = msg.data.get("reliability") {
            // `getFromLookup` throws for other values: the message is dropped
            let name = get_from_lookup(v, &RELIABILITY).ok()?;
            p.insert("reliability".into(), json!(name));
        }
        if let Some(v) = msg.data.get("statusFlags") {
            p.insert("fault".into(), json!(v.as_u64() == Some(1)));
        }
        Some(p)
    });
    // MIN / MAX / 0
    let cfg = ReportingConfig {
        min: 0,
        max: 65000,
        change: Some(0.0),
    };
    Extend {
        exposes: vec![reliability, fault],
        from_zigbee: vec![fz("genBinaryInput", REPORT, vec![], convert)],
        configure: vec![Action::ForEachEndpoint {
            endpoints: EndpointSelector::FirstInputCluster("genBinaryInput".into()),
            actions: setup_attributes(
                "genBinaryInput",
                &[("reliability", cfg), ("statusFlags", cfg)],
                true,
            ),
        }],
        ..Default::default()
    }
}

/// `batteryLowAA()`: `battery_low` below 2.5 V of genPowerCfg `batteryVoltage` (2x AA devices).
pub fn battery_low_aa() -> Extend {
    let convert: crate::NativeFz = Arc::new(|msg, _| {
        let v = msg
            .data
            .get("batteryVoltage")?
            .as_f64()
            .filter(|v| *v < 255.0)?;
        Some(Payload::from_iter([(
            "battery_low".to_string(),
            json!(v <= 25.0),
        )]))
    });
    Extend {
        exposes: vec![presets::battery_low()],
        from_zigbee: vec![fz("genPowerCfg", REPORT, vec![], convert)],
        ..Default::default()
    }
}

/// `develco.fz.metering` (devices/develco.ts) as the `fzMetering` of `m.electricityMeter`:
/// `fz.metering`, except for messages whose `currentSummDelivered` is 0.
pub fn metering() -> Extend {
    let inner = fz_metering();
    let convert = inner.native().cloned();
    let converter = inner.with_convert(move |msg, meta| {
        if msg.data.get_f64("currentSummDelivered") == Some(0.0) {
            return None;
        }
        convert.as_ref().and_then(|c| c(msg, meta))
    });
    Extend {
        from_zigbee: vec![converter],
        ..Default::default()
    }
}

/// `develcoModernExtend.airQuality()`: the VOC level (ppb) of
/// `manuSpecificDevelcoAirQuality.measuredValue` as a level of the AQSZB-110 manual.
pub fn air_quality() -> Extend {
    let levels = [
        "excellent",
        "good",
        "moderate",
        "poor",
        "unhealthy",
        "out_of_range",
        "unknown",
    ];
    let expose = Expose::enumeration(
        "air_quality",
        access::STATE,
        levels.map(Json::from).to_vec(),
    )
    .with_description("Measured air quality");
    let convert: crate::NativeFz = Arc::new(|msg, _| {
        let ppb = protocol::js::parse_float(msg.data.get("measuredValue")?);
        let level = match ppb {
            p if p <= 65.0 => "excellent",
            p if p <= 220.0 => "good",
            p if p <= 660.0 => "moderate",
            p if p <= 2200.0 => "poor",
            p if p <= 5500.0 => "unhealthy",
            p if p > 5500.0 => "out_of_range",
            // NaN
            _ => "unknown",
        };
        Some(Payload::from_iter([(
            "air_quality".to_string(),
            json!(level),
        )]))
    });
    Extend {
        exposes: vec![expose],
        from_zigbee: vec![fz("manuSpecificDevelcoAirQuality", REPORT, vec![], convert)],
        ..Default::default()
    }
}

/// `develcoModernExtend.customPulseTrigger({endpointNames})`: `duration` (seconds, kept in the
/// state) and `trigger: "press"`, an `onWithTimedOff` of that duration (1 s when unset).
/// herdsman's `endpointNames` default is `[]`, which exposes nothing.
pub fn custom_pulse_trigger(endpoint_names: &[String]) -> Extend {
    use crate::converters::cluster_command;
    use crate::extends::expose_endpoints;
    use protocol::js;
    use protocol::js::buffer::{Endian, IntFormat, checked_int};
    use protocol::zcl::specific::gen_on_off::OnWithTimedOff;

    let duration = Expose::numeric("duration", access::STATE_SET)
        .with_label("Pulse duration")
        .with_unit("s")
        .with_value_min(json!(0.0))
        .with_value_max(json!(3600))
        .with_description("Duration of the pulse.");
    let trigger = Expose::enumeration("trigger", access::SET, vec![json!("press")])
        .with_description("Trigger a timed pulse. The length of the pulse is defined by 'Pulse duration'. If the 'Pulse duration' is undefined a default value of 1s will be used.");
    let mut exposes = expose_endpoints(duration, Some(endpoint_names));
    exposes.extend(expose_endpoints(trigger, Some(endpoint_names)));
    let set = crate::ToZigbee::new(["trigger", "duration"]).on_set(|key, value, set| {
        if key == "duration" {
            let seconds = if value.is_null() {
                1.0
            } else {
                js::number(value)
            };
            return Ok(crate::SetResult {
                actions: vec![],
                state: Payload::from_iter([(key.to_string(), crate::number::number_json(seconds))]),
            });
        }
        if value != "press" {
            return Ok(crate::SetResult::default());
        }
        let state_key = match set.endpoint_name {
            Some(ep) => format!("duration_{ep}"),
            None => "duration".to_string(),
        };
        let seconds = set.meta.state.get(&state_key).map_or(1.0, js::number);
        // the ZCL uint16 is written as Node's `writeUInt16LE` does
        let deciseconds = js::number_json(js::math_round(seconds * 10.0));
        let ontime = checked_int(&deciseconds, IntFormat::unsigned(2, Endian::Little))?;
        let command = OnWithTimedOff {
            ctrlbits: 0,
            ontime: u16::try_from(ontime)?,
            offwaittime: 0,
        };
        Ok(crate::SetResult {
            actions: vec![cluster_command(command)],
            state: Payload::from_iter([(key.to_string(), Json::Null)]),
        })
    });
    Extend {
        exposes,
        to_zigbee: vec![set],
        ..Default::default()
    }
}
