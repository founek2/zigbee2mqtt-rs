//! Sensor extends: calculated temperature / humidity values, occupancy zones, spatial learning.

use std::sync::Arc;

use serde_json::{Value as Json, json};

use crate::devices::converters::fz;
use crate::devices::exposes::{Expose, access};
use crate::devices::{
    Action, Extend, MessageType, Payload, REPORT, SetImpl, SetResult, ToZigbee, ZclAction,
};
use crate::protocol::zcl::dt;

use super::CLUSTER;

/// `sonoffExtend.temperatureHumidityCalculatedValues()`: dew point and vapor pressure deficit
/// from the reported value and the cached other one.
pub fn temperature_humidity_calculated_values() -> Extend {
    fn calculate(t: f64, h: f64) -> Payload {
        let saturated = 0.61078 * ((17.27 * t) / (t + 237.3)).exp();
        let actual = (h / 100.0) * saturated;
        let vpd = crate::devices::precision_round(saturated - actual, 2);
        let mut p = Payload::new();
        if h > 0.0 {
            let alpha = (17.27 * t) / (t + 237.7) + (h / 100.0).ln();
            let dew_point = crate::devices::precision_round((237.7 * alpha) / (17.27 - alpha), 1);
            p.insert("dew_point".into(), crate::devices::number_json(dew_point));
        }
        p.insert("vpd".into(), crate::devices::number_json(vpd));
        p
    }
    let cached =
        |meta: &crate::devices::Meta, key: &str| meta.state.get(key).and_then(Json::as_f64);
    Extend {
        exposes: vec![
            Expose::numeric("dew_point", access::STATE)
                .with_unit("°C")
                .with_description("Calculated dew point temperature"),
            Expose::numeric("vpd", access::STATE)
                .with_unit("kPa")
                .with_description("Calculated vapor pressure deficit"),
        ],
        from_zigbee: vec![
            fz(
                "msTemperatureMeasurement",
                REPORT,
                vec![],
                Arc::new(move |msg, meta| {
                    let t = msg.data.get("measuredValue")?.as_f64()? / 100.0;
                    Some(calculate(t, cached(meta, "humidity")?))
                }),
            ),
            fz(
                "msRelativeHumidity",
                REPORT,
                vec![],
                Arc::new(move |msg, meta| {
                    let h = msg.data.get("measuredValue")?.as_f64()? / 100.0;
                    Some(calculate(cached(meta, "temperature")?, h))
                }),
            ),
        ],
        ..Default::default()
    }
}

/// `sonoffExtend.occupancyZoneEnable(deviceZoneCount, zoneStep, mergeFirstTwoZone)`: radar
/// zones on/off in the `occupancyZoneEnable` bitmap (0x2016).
pub fn occupancy_zone_enable(zones: u32, step: f64, merge_first_two: bool) -> Extend {
    let exposed = if merge_first_two { zones - 1 } else { zones };
    let fmt = |v: f64| crate::devices::number_json(v).to_string();
    let range = |i: u32| {
        let (start, end) = if merge_first_two {
            if i == 0 {
                (0.0, step * 2.0)
            } else {
                let s = step * 2.0 + f64::from(i - 1) * step;
                (s, s + step)
            }
        } else {
            let s = f64::from(i) * step;
            (s, s + step)
        };
        format!("{}m-{}m", fmt(start), fmt(end))
    };
    let exposes = (0..exposed)
        .map(|i| {
            Expose::binary(
                &format!("enable_occupancy_zone_{}", i + 1),
                access::ALL,
                json!(true),
                json!(false),
            )
            .with_label(&format!("Zone {} ({})", i + 1, range(i)))
            .with_category("config")
        })
        .collect();
    let bits = move |zone: u32| -> u64 {
        if merge_first_two && zone == 1 {
            0b11
        } else {
            1 << (if merge_first_two { zone } else { zone - 1 })
        }
    };
    let to_zigbee = vec![ToZigbee {
        keys: (1..=exposed)
            .map(|z| format!("enable_occupancy_zone_{z}"))
            .collect(),
        set: Some(SetImpl::Native(Arc::new(move |key, value, meta| {
            let zone: u32 = key
                .rsplit('_')
                .next()
                .and_then(|z| z.parse().ok())
                .unwrap_or(0);
            // rebuild the bitmap from the current states, then apply this change
            let truthy = |v: &Json| {
                v.as_bool()
                    .unwrap_or(!v.is_null() && v != &json!(0) && v != &json!(""))
            };
            let mut bitmap = 0u64;
            for z in 1..=exposed {
                if meta
                    .state
                    .get(&format!("enable_occupancy_zone_{z}"))
                    .is_some_and(truthy)
                {
                    bitmap |= bits(z);
                }
            }
            if truthy(value) {
                bitmap |= bits(zone);
            } else {
                bitmap &= !bits(zone);
            }
            Ok(SetResult {
                actions: vec![Action::Zcl(ZclAction::Write {
                    endpoint: None,
                    cluster: CLUSTER.into(),
                    attributes: vec![("0x2016".into(), Some(dt::BITMAP16), json!(bitmap & 0xffff))],
                    manufacturer_code: None,
                    disable_response: false,
                })],
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        }))),
        ..Default::default()
    }];
    let from_zigbee = vec![fz(
        CLUSTER,
        REPORT,
        vec![],
        Arc::new(move |msg, _| {
            // `if (!msg.data.occupancyZoneEnable) return`: also nothing for 0
            let bitmap = msg
                .data
                .get("occupancyZoneEnable")?
                .as_u64()
                .filter(|b| *b != 0)?;
            let mut p = Payload::new();
            if merge_first_two {
                p.insert("enable_occupancy_zone_1".into(), json!(bitmap & 0b11 != 0));
                for i in 2..=zones {
                    p.insert(
                        format!("enable_occupancy_zone_{i}"),
                        json!(bitmap & (1 << i) != 0),
                    );
                }
            } else {
                for i in 0..zones {
                    p.insert(
                        format!("enable_occupancy_zone_{}", i + 1),
                        json!(bitmap & (1 << i) != 0),
                    );
                }
            }
            Some(p)
        }),
    )];
    Extend {
        exposes,
        from_zigbee,
        to_zigbee,
        ..Default::default()
    }
}

/// `sonoffExtend.spatialLearning()`: radar space learning (command 0x04 of the eWeLink cluster,
/// answered with raw frames).
pub fn spatial_learning() -> Extend {
    let exposes = vec![
        Expose::enumeration(
            "spatial_learning",
            access::SET,
            vec![json!("start_learning")],
        )
        .with_description("Start space learning calibration")
        .with_category("config"),
        Expose::enumeration(
            "spatial_learning_state",
            access::STATE,
            vec![json!("Clear"), json!("Learning"), json!("Failed")],
        )
        .with_description("Current state of space learning"),
    ];
    let to_zigbee = vec![ToZigbee {
        keys: vec!["spatial_learning".into()],
        set: Some(SetImpl::Native(Arc::new(|_, value, _| {
            let mut actions = vec![];
            if value == &json!("start_learning") {
                // sub command 0, then the sequence: the time in ms (uint64 LE)
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX));
                let mut payload = vec![0x00];
                payload.extend_from_slice(&now.to_le_bytes());
                actions.push(Action::Zcl(ZclAction::Command {
                    endpoint: None,
                    cluster: CLUSTER.into(),
                    command: 0x04,
                    cluster_specific: true,
                    payload,
                    manufacturer_code: None,
                    disable_response: false,
                }));
            }
            Ok(SetResult {
                actions,
                state: Payload::from_iter([(
                    "spatial_learning_state".to_string(),
                    json!("Learning"),
                )]),
            })
        }))),
        ..Default::default()
    }];
    let from_zigbee = vec![fz(
        CLUSTER,
        [MessageType::Raw],
        vec![],
        Arc::new(|msg, _| {
            let frame = msg.frame()?;
            if frame.get(2) != Some(&0x04) {
                return None;
            }
            let state = match frame.get(3)? {
                0x01 if frame.len() >= 20 => "Learning",
                0x02 if frame.len() >= 14 => {
                    if frame[12] == 0 && frame[13] == 0 {
                        "Clear"
                    } else {
                        "Failed"
                    }
                }
                _ => return None,
            };
            Some(Payload::from_iter([(
                "spatial_learning_state".to_string(),
                json!(state),
            )]))
        }),
    )];
    Extend {
        exposes,
        from_zigbee,
        to_zigbee,
        ..Default::default()
    }
}
