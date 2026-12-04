//! `m.iasZoneAlarm()`

use std::sync::Arc;

use anyhow::{Result, bail};
use serde_json::json;

use super::{ReportingConfig, setup_reporting};
use crate::devices::MessageType;
use crate::devices::converters::fz;
use crate::devices::exposes::{Expose, access};
use crate::devices::{Action, EndpointSelector, Extend, Payload};

/// `IAS_EXPOSE_LOOKUP` subset.
fn ias_expose(name: &str) -> Result<Expose> {
    let b = |n: &str, d: &str| {
        Expose::binary(n, access::STATE, json!(true), json!(false)).with_description(d)
    };
    Ok(match name {
        "contact" => Expose::binary("contact", access::STATE, json!(false), json!(true))
            .with_description("Indicates whether the device is opened or closed"),
        "occupancy" => b(
            "occupancy",
            "Indicates whether the device detected occupancy",
        ),
        "water_leak" => b(
            "water_leak",
            "Indicates whether the device detected a water leak",
        ),
        "smoke" => b("smoke", "Indicates whether the device detected smoke"),
        "vibration" => b(
            "vibration",
            "Indicates whether the device detected vibration",
        ),
        "tamper" => {
            b("tamper", "Indicates whether the device is tampered").with_category("diagnostic")
        }
        "battery_low" => b(
            "battery_low",
            "Indicates whether the battery of the device is almost empty",
        )
        .with_category("diagnostic"),
        "trouble" => b(
            "trouble",
            "Indicates whether the device is currently having trouble",
        )
        .with_category("diagnostic"),
        "water" => b("water", "Indicates whether the device detects water"),
        "carbon_monoxide" => b(
            "carbon_monoxide",
            "Indicates whether the device detected carbon monoxide",
        ),
        "sos" => b("sos", "Indicates whether the SOS alarm is triggered").with_label("SOS"),
        "alarm" => b("alarm", "Indicates whether the alarm is triggered"),
        "gas" => b("gas", "Indicates whether the device detected gas"),
        "alarm_1" => b("alarm_1", "Indicates whether IAS Zone alarm 1 is active"),
        "alarm_2" => b("alarm_2", "Indicates whether IAS Zone alarm 2 is active"),
        "rain" => b("rain", "Indicates whether the device detected rainfall"),
        "pressure" => b("pressure", "Indicates whether the device detected pressure"),
        "supervision_reports" => b(
            "supervision_reports",
            "Indicates whether the device issues reports on zone operational status",
        )
        .with_category("diagnostic"),
        "restore_reports" => b(
            "restore_reports",
            "Indicates whether the device issues reports on alarm no longer being present",
        )
        .with_category("diagnostic"),
        "ac_status" => b(
            "ac_status",
            "Indicates whether the device mains voltage supply is at fault",
        )
        .with_category("diagnostic"),
        "test" => b(
            "test",
            "Indicates whether the device is currently performing a test",
        )
        .with_category("diagnostic"),
        "battery_defect" => b(
            "battery_defect",
            "Indicates whether the device battery is defective",
        )
        .with_category("diagnostic"),
        other => bail!("unsupported IAS zone attribute '{other}'"),
    })
}

/// `m.iasZoneAlarm()` (without alarm timeouts); `zone_status_reporting` sets up reporting of
/// `zoneStatus` on every endpoint with the cluster (`zoneStatusReporting`).
pub fn ias_zone_alarm(
    zone_type: &str,
    zone_attributes: Vec<String>,
    zone_status_reporting: Option<ReportingConfig>,
) -> Result<Extend> {
    let both = zone_attributes.iter().any(|a| a == "alarm_1")
        && zone_attributes.iter().any(|a| a == "alarm_2");
    let mut exposes = vec![];
    let (alarm1, alarm2) = if zone_type == "generic" {
        // every zone attribute as it is (`alarm_1` / `alarm_2` included)
        for a in &zone_attributes {
            exposes.push(ias_expose(a)?);
        }
        ("alarm_1".to_string(), "alarm_2".to_string())
    } else if both {
        let base = ias_expose(zone_type)?;
        let desc = base.description.clone().unwrap_or_default();
        for n in ["alarm_1", "alarm_2"] {
            exposes.push(
                Expose::binary(
                    &format!("{zone_type}_{n}"),
                    access::STATE,
                    json!(true),
                    json!(false),
                )
                .with_description(&format!("{desc} ({n})")),
            );
        }
        (
            format!("{zone_type}_alarm_1"),
            format!("{zone_type}_alarm_2"),
        )
    } else {
        exposes.push(ias_expose(zone_type)?);
        (zone_type.to_string(), zone_type.to_string())
    };
    if zone_type != "generic" {
        for a in &zone_attributes {
            if a != "alarm_1" && a != "alarm_2" {
                exposes.push(ias_expose(a)?);
            }
        }
    }
    let invert = zone_type == "contact";
    let attrs = zone_attributes.clone();
    let from_zigbee = vec![fz(
        "ssIasZone",
        [
            MessageType::command("statusChangeNotification"),
            MessageType::AttributeReport,
            MessageType::ReadResponse,
        ],
        vec![],
        Arc::new(move |msg, _| {
            let status = msg
                .data
                .get("zonestatus")
                .or_else(|| msg.data.get("zoneStatus"))?
                .as_u64()?;
            let bit = |n: u32| status & (1 << n) != 0;
            let mut p = Payload::new();
            let has = |n: &str| attrs.iter().any(|a| a == n);
            if has("alarm_1") {
                p.insert(alarm1.clone(), json!(bit(0) != invert));
            }
            if has("alarm_2") {
                p.insert(alarm2.clone(), json!(bit(1) != invert));
            }
            for (name, n) in [
                ("tamper", 2),
                ("battery_low", 3),
                ("supervision_reports", 4),
                ("restore_reports", 5),
                ("trouble", 6),
                ("ac_status", 7),
                ("test", 8),
                ("battery_defect", 9),
            ] {
                if has(name) {
                    p.insert(name.into(), json!(bit(n)));
                }
            }
            Some(p)
        }),
    )];
    let configure = zone_status_reporting
        .map(|cfg| Action::ForEachEndpoint {
            endpoints: EndpointSelector::InputCluster("ssIasZone".into()),
            actions: setup_reporting("ssIasZone", "zoneStatus", cfg, true),
        })
        .into_iter()
        .collect();
    Ok(Extend {
        exposes,
        from_zigbee,
        configure,
        ..Default::default()
    })
}
