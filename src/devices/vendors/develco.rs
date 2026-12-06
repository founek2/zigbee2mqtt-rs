//! Develco / frient (herdsman-converters `lib/develco.ts`, `develcoModernExtend`).

use std::sync::Arc;

use serde_json::{Value as Json, json};

use crate::devices::converters::fz;
use crate::devices::exposes::{Expose, access, presets};
use crate::devices::extends::{ReportingConfig, setup_attributes};
use crate::devices::{
    Action, CustomAttribute, CustomCluster, EndpointSelector, Extend, Payload, REPORT, RespondImpl,
    Responder, ZclAction,
};
use crate::protocol::zcl::dt;

/// `Zcl.ManufacturerCode.DEVELCO`
pub const MANUFACTURER_CODE: u16 = 0x1015;

/// A cluster of Develco's attributes (all manufacturer specific), added to the device.
fn custom_cluster(id: u16, name: &str, attributes: &[(u16, &str, u8)]) -> Extend {
    Extend {
        custom_clusters: vec![CustomCluster {
            id,
            name: name.into(),
            attributes: attributes
                .iter()
                .map(|&(id, name, data_type)| CustomAttribute {
                    id,
                    name: name.into(),
                    data_type,
                    manufacturer_code: Some(MANUFACTURER_CODE),
                })
                .collect(),
        }],
        ..Default::default()
    }
}

/// `addCustomClusterManuSpecificDevelcoGenBasic()`: Develco's genBasic attributes.
pub fn gen_basic_cluster() -> Extend {
    custom_cluster(
        0x0000,
        "genBasic",
        &[
            (0x8000, "develcoPrimarySwVersion", dt::OCTET_STR),
            (0x8020, "develcoPrimaryHwVersion", dt::OCTET_STR),
            (0x8100, "develcoLedControl", dt::BITMAP8),
            (0x8101, "develcoTxPower", dt::ENUM8),
        ],
    )
}

/// `addCustomClusterManuSpecificDevelcoIasZone()`
pub fn ias_zone_cluster() -> Extend {
    custom_cluster(
        0x0500,
        "ssIasZone",
        &[
            (0x8000, "develcoZoneStatusInterval", dt::UINT16),
            (0x8001, "develcoAlarmOffDelay", dt::UINT16),
        ],
    )
}

/// `addCustomClusterManuSpecificDevelcoAirQuality()`: the VOC cluster `0xfc03`.
pub fn air_quality_cluster() -> Extend {
    custom_cluster(
        0xfc03,
        "manuSpecificDevelcoAirQuality",
        &[
            (0x0000, "measuredValue", dt::UINT16),
            (0x0001, "minMeasuredValue", dt::UINT16),
            (0x0002, "maxMeasuredValue", dt::UINT16),
            (0x0003, "resolution", dt::UINT16),
        ],
    )
}

/// `addCustomDevelcoSeMeteringCluster()`
pub fn se_metering_cluster() -> Extend {
    custom_cluster(
        0x0702,
        "seMetering",
        &[
            (0x0300, "develcoPulseConfiguration", dt::UINT16),
            (0x0301, "develcoCurrentSummation", dt::UINT48),
            (0x0302, "develcoInterfaceMode", dt::ENUM16),
        ],
    )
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
        let set = |field: &str, value: Json| Action::SetDeviceField {
            field: field.into(),
            value,
            only_if: None,
        };
        let mut actions = vec![];
        if let Some(sw) = msg.data.get("develcoPrimarySwVersion").and_then(bytes) {
            let joined: Vec<String> = sw.iter().map(u64::to_string).collect();
            actions.push(set("swBuildId", json!(joined.join("."))));
        }
        if let Some(hw) = msg.data.get("develcoPrimaryHwVersion").and_then(bytes) {
            // `Number.parseInt(bytes.join(""), 10)`: NaN (no bytes) is stored as null
            let joined: String = hw.iter().map(u64::to_string).collect();
            let version = joined.parse::<u64>().map_or(Json::Null, Json::from);
            actions.push(set("hwVersion", version));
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
    const RELIABILITY: [(u64, &str); 3] = [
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
    let convert: crate::devices::NativeFz = Arc::new(|msg, _| {
        let mut p = Payload::new();
        if let Some(v) = msg.data.get("reliability") {
            // `getFromLookup` throws for other values: the message is dropped
            let name = RELIABILITY
                .iter()
                .find(|(id, _)| v.as_u64() == Some(*id))?
                .1;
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
        change: 0.0,
    };
    Extend {
        exposes: vec![reliability, fault],
        from_zigbee: vec![fz("genBinaryInput", REPORT, vec![], convert)],
        configure: vec![Action::ForEachEndpoint {
            endpoints: EndpointSelector::FirstInputCluster("genBinaryInput".into()),
            actions: setup_attributes(
                "genBinaryInput",
                &[("reliability", cfg), ("statusFlags", cfg)],
            ),
        }],
        ..Default::default()
    }
}

/// `batteryLowAA()`: `battery_low` below 2.5 V of genPowerCfg `batteryVoltage` (2x AA devices).
pub fn battery_low_aa() -> Extend {
    let convert: crate::devices::NativeFz = Arc::new(|msg, _| {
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
