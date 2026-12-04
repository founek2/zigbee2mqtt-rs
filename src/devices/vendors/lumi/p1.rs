//! herdsman `lumiP1Battery`, `lumiP1DetectionDistance` and `lumiP1Action` of the Aqara door and
//! window sensor P1.

use std::sync::Arc;

use serde_json::json;

use super::attributes::option_voltage_range;
use super::settings::{lumi_read, lumi_write};
use crate::devices::converters::{VoltageToPercentage, fz, msg_processed, num};
use crate::devices::exposes::{Expose, access, presets};
use crate::devices::utils::{assert_string, get_from_lookup, get_from_lookup_by_value, table};
use crate::devices::{
    Extend, GetImpl, MessageType, Payload, REPORT, SetImpl, SetResult, ToZigbee, number_json,
};

/// `lumiP1Battery`'s `meta.battery.voltageToPercentage`
pub const P1_BATTERY: VoltageToPercentage = VoltageToPercentage::Range(2850.0, 3000.0);

fn battery_voltage_range() -> Expose {
    Expose::composite("battery_voltage_range", "battery_voltage_range", access::SET)
        .with_description(
            "Custom battery voltage range in mV (0% to 100%). Both min and max are required (min < max). Default: 2850-3000 (standard CR123A). Takes effect on next report.",
        )
        .with_feature(
            Expose::numeric("min", access::SET)
                .with_unit("mV")
                .with_description("0% voltage threshold in mV. Default: 2850"),
        )
        .with_feature(
            Expose::numeric("max", access::SET)
                .with_unit("mV")
                .with_description(
                    "100% voltage threshold in mV (sensor max ~3700 mV). Default: 3000",
                ),
        )
}

/// `lumiP1Battery()`: genPowerCfg `batteryVoltage` (100 mV) with the `battery_voltage_range`
/// option. Scripts give the converters reading Lumi attributes [`P1_BATTERY`] themselves.
pub fn p1_battery() -> Extend {
    let from_zigbee = fz(
        "genPowerCfg",
        REPORT,
        vec![],
        Arc::new(|msg, meta| {
            let mut p = Payload::new();
            if let Some(v) = num(&msg.data, "batteryVoltage").filter(|v| *v < 255.0) {
                let voltage = v * 100.0;
                p.insert("voltage".into(), number_json(voltage));
                let curve = option_voltage_range(meta).unwrap_or(P1_BATTERY);
                p.insert("battery".into(), json!(curve.percentage(voltage)));
            }
            Some(p)
        }),
    );
    Extend {
        exposes: vec![presets::battery(), presets::battery_voltage()],
        options: vec![battery_voltage_range()],
        from_zigbee: vec![from_zigbee],
        ..Default::default()
    }
}

fn distances() -> Vec<(String, serde_json::Value)> {
    table(&[("10mm", 1), ("20mm", 2), ("30mm", 3)])
}

/// `lumiP1DetectionDistance()`: manuSpecificLumi `0x010C`.
pub fn p1_detection_distance() -> Extend {
    let expose = Expose::enumeration(
        "detection_distance",
        access::STATE_SET,
        distances().into_iter().map(|(k, _)| json!(k)).collect(),
    )
    .with_description(
        "The sensor will be considered \"off\" within the set distance. Press the device button right before changing this value (this press triggers an \"action: single\" event).",
    );
    let from_zigbee = fz(
        "manuSpecificLumi",
        REPORT,
        vec![],
        Arc::new(|msg, _| {
            let v = msg
                .data
                .get("268")
                .filter(|v| [1, 2, 3].iter().any(|n| *v == &json!(n)))?;
            let distances = distances();
            let name = get_from_lookup_by_value(v, &distances)?;
            Some(Payload::from_iter([(
                "detection_distance".into(),
                json!(name),
            )]))
        }),
    );
    let set = SetImpl::Native(Arc::new(|_, value, _| {
        let name = assert_string(value, Some("detection_distance"))?.to_lowercase();
        let v = get_from_lookup(&json!(name), &distances())?.clone();
        Ok(SetResult {
            actions: vec![lumi_write(0x010c, 0x20, v), lumi_read(0x010c)],
            state: Payload::new(),
        })
    }));
    Extend {
        exposes: vec![expose],
        from_zigbee: vec![from_zigbee],
        to_zigbee: vec![ToZigbee {
            keys: vec!["detection_distance".into()],
            set: Some(set),
            get: Some(GetImpl::Native(Arc::new(|_, _| {
                Ok(vec![lumi_read(0x010c)])
            }))),
            ..Default::default()
        }],
        ..Default::default()
    }
}

/// `lumiP1Action()`: the button press is a genBasic `modelId` report.
pub fn p1_action() -> Extend {
    let from_zigbee = fz(
        "genBasic",
        [MessageType::AttributeReport],
        vec![],
        Arc::new(|msg, meta| {
            if msg_processed(msg, meta) {
                return None;
            }
            (msg.data.get("modelId") == Some(&json!("lumi.magnet.ac01")))
                .then(|| Payload::from_iter([("action".into(), json!("single"))]))
        }),
    );
    Extend {
        exposes: vec![presets::action(vec![json!("single")])],
        from_zigbee: vec![from_zigbee],
        ..Default::default()
    }
}
