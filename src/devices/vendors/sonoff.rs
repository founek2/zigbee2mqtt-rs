//! SONOFF (herdsman-converters `devices/sonoff.ts` `sonoffExtend`): eWeLink cluster extends.

use std::sync::Arc;

use anyhow::anyhow;
use serde_json::{Value as Json, json};

use crate::database::DeviceRecord;
use crate::devices::MessageType;
use crate::devices::REPORT;
use crate::devices::converters::{fz, fz_command_toggle};
use crate::devices::exposes::{Expose, access};
use crate::devices::{
    Action, CustomAttribute, CustomCluster, Extend, GetImpl, Payload, SetImpl, SetResult, ToZigbee,
    ZclAction,
};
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
        a(0x0028, "detachRelayActionEvent", dt::UINT8),
    ]);
    Extend {
        custom_clusters: vec![CustomCluster {
            id: 0xfc11,
            name: CLUSTER.into(),
            attributes,
        }],
        ..Default::default()
    }
}

const TRIGGER_MODES: [(&str, u64); 4] = [
    ("edge", 0),
    ("pulse", 1),
    ("following(off)", 2),
    ("following(on)", 130),
];

/// `sonoffExtend.externalSwitchTriggerMode()`
pub fn external_switch_trigger_mode() -> Extend {
    let values: Vec<Json> = TRIGGER_MODES.iter().map(|(k, _)| json!(k)).collect();
    let names: Vec<&str> = TRIGGER_MODES.iter().map(|(k, _)| *k).collect();
    let description = format!(
        "External trigger mode, which can be one of {}. The appropriate triggering mode can be selected according to the type of external switch to achieve a better use experience.",
        names.join(", ")
    );
    let expose = Expose::enumeration("external_trigger_mode", access::ALL, values)
        .with_description(&description)
        .with_category("config");
    let from_zigbee = vec![fz(
        CLUSTER,
        REPORT,
        vec![],
        Arc::new(|msg, _| {
            let v = msg.data.get("externalTriggerMode")?.as_u64()?;
            let name = TRIGGER_MODES
                .iter()
                .find(|(_, id)| *id == v)
                .map_or("edge", |(k, _)| k);
            Some(Payload::from_iter([(
                "external_trigger_mode".to_string(),
                json!(name),
            )]))
        }),
    )];
    let read = Action::Zcl(ZclAction::Read {
        endpoint: None,
        cluster: CLUSTER.into(),
        attributes: vec!["externalTriggerMode".into()],
        manufacturer_code: None,
    });
    let to_zigbee = vec![ToZigbee {
        endpoints: None,
        keys: vec!["external_trigger_mode".into()],
        options: vec![],
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            let v = value
                .as_str()
                .ok_or_else(|| anyhow!("'{key}' must be a string"))?
                .to_lowercase();
            let id = TRIGGER_MODES
                .iter()
                .find(|(k, _)| *k == v)
                .map(|(_, id)| *id)
                .ok_or_else(|| {
                    anyhow!(
                        "Value '{v}' is not allowed, expected one of {}",
                        TRIGGER_MODES.map(|(k, _)| k).join(", ")
                    )
                })?;
            Ok(SetResult {
                actions: vec![crate::devices::converters::write(
                    CLUSTER,
                    "externalTriggerMode",
                    json!(id),
                )],
                state: Payload::from_iter([(key.to_string(), json!(v))]),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(move |_, _| {
            Ok(vec![read.clone()])
        }))),
    }];
    Extend {
        exposes: vec![expose],
        from_zigbee,
        to_zigbee,
        ..Default::default()
    }
}

/// `sonoffExtend.inchingControlSet()`
#[expect(
    clippy::cast_possible_truncation,
    reason = "float to integer conversion of converter math, saturating like JavaScript numbers"
)]
pub fn inching_control_set(max_time: f64) -> Extend {
    let expose = Expose::composite("inching_control_set", "inching_control_set", access::SET)
        .with_category("config")
        .with_description("Device Inching function Settings. The device will automatically turn off (turn on) after each turn on (turn off) for a specified period of time.")
        .with_feature(Expose::binary("inching_control", access::SET, json!("ENABLE"), json!("DISABLE")).with_description("Enable/disable inching function."))
        .with_feature(
            Expose::numeric("inching_time", access::SET)
                .with_description("Delay time for executing a inching action.")
                .with_unit("seconds")
                .with_value_min(json!(0.5))
                .with_value_max(crate::devices::number_json(max_time))
                .with_value_step(json!(0.5)),
        )
        .with_feature(
            Expose::binary("inching_mode", access::SET, json!("ON"), json!("OFF"))
                .with_description("Set inching off or inching on mode.")
                .with_value_toggle(json!("ON")),
        );
    let to_zigbee = vec![ToZigbee {
        endpoints: None,
        keys: vec!["inching_control_set".into()],
        options: vec![],
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            let time = value
                .get("inching_time")
                .and_then(Json::as_f64)
                .unwrap_or(f64::NAN);
            let tmp_time = (time * 2.0).round() as i64 as u16;
            let mut p = [0u8; 11];
            p[..4].copy_from_slice(&[0x01, 0x17, 0x07, 0x80]);
            if value.get("inching_control") != Some(&json!("DISABLE")) {
                p[4] |= 0x80;
            }
            if value.get("inching_mode") != Some(&json!("OFF")) {
                p[4] |= 0x01;
            }
            p[5] = 0x00; // channel 1
            p[6..8].copy_from_slice(&tmp_time.to_le_bytes());
            p[10] = p[..usize::from(p[2]) + 3].iter().fold(0, |acc, b| acc ^ b);
            Ok(SetResult {
                actions: vec![Action::Zcl(ZclAction::Command {
                    endpoint: None,
                    cluster: CLUSTER.into(),
                    command: 0x01, // protocolData
                    cluster_specific: true,
                    payload: p.to_vec(),
                    manufacturer_code: Some(MANUFACTURER_CODE),
                    disable_response: false,
                })],
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        }))),
        get: None,
    }];
    Extend {
        exposes: vec![expose],
        to_zigbee,
        ..Default::default()
    }
}

/// `firmwareSupportFeaturesVersion(version, "higher", {modelID})`
pub fn firmware_at_least(device: &DeviceRecord, version: &str, model_id: Option<&str>) -> bool {
    if model_id.is_some_and(|m| device.model_id.as_deref() != Some(m)) {
        return false;
    }
    let Some(current) = device.sw_build_id.as_deref() else {
        return false;
    };
    let parse = |s: &str| {
        s.split('.')
            .map(|p| p.parse::<f64>().ok())
            .collect::<Vec<_>>()
    };
    let (cur, target) = (parse(current), parse(version));
    for i in 0..cur.len().max(target.len()) {
        let c = cur.get(i).copied().flatten().unwrap_or(0.0);
        let t = target.get(i).copied().flatten().unwrap_or(0.0);
        if c < t {
            return false;
        }
        if c > t {
            return true;
        }
    }
    true
}

const ACTIONS: [(u64, &str); 4] = [
    (2, "double_click"),
    (3, "long_press"),
    (4, "switch_on"),
    (5, "switch_off"),
];

/// `sonoffExtend.externalSwitchActions()`; `gate` = minimum firmware (and model) for the
/// extra actions.
pub fn external_switch_actions(version: &str, model_id: Option<&str>) -> Extend {
    let (v1, m1) = (version.to_string(), model_id.map(String::from));
    let (v2, m2) = (v1.clone(), m1.clone());
    let exposes = Arc::new(move |device: Option<&DeviceRecord>| {
        // nothing for herdsman's dummy device (as before endpoints were supported)
        let Some(device) = device else {
            return vec![];
        };
        let mut actions = vec![json!("toggle")];
        if firmware_at_least(device, &v1, m1.as_deref()) {
            actions.extend(ACTIONS.iter().map(|(_, a)| json!(a)));
        }
        vec![
            Expose::enumeration("action", access::STATE, actions)
                .with_description("Triggered action (e.g. a button click)"),
        ]
    });
    let converter = fz(
        CLUSTER,
        [MessageType::AttributeReport],
        vec![],
        Arc::new(move |msg, meta| {
            if !firmware_at_least(meta.device, &v2, m2.as_deref()) {
                return None;
            }
            let v = msg.data.get("detachRelayActionEvent")?.as_u64()?;
            let action = ACTIONS.iter().find(|(id, _)| *id == v)?.1;
            Some(Payload::from_iter([("action".to_string(), json!(action))]))
        }),
    );
    Extend {
        dynamic_exposes: vec![exposes],
        from_zigbee: vec![fz_command_toggle(), converter],
        ..Default::default()
    }
}
