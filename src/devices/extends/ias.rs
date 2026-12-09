//! `m.iasZoneAlarm()`

use std::sync::Arc;

use anyhow::{Result, bail};
use serde_json::{Value as Json, json};

use super::{ReportingConfig, setup_reporting};
use crate::devices::converters::fz;
use crate::devices::exposes::{Expose, access};
use crate::devices::{
    Action, EndpointSelector, Extend, Fields, MessageType, Payload, RespondImpl, Responder,
};
use protocol::js;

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

/// A `manufacturerZoneAttributes` entry: a zone status bit exposed as a binary.
#[derive(Clone, Debug)]
pub struct ManufacturerZoneAttribute {
    pub name: String,
    pub bit: u32,
    pub value_on: Json,
    pub value_off: Json,
    pub description: String,
    pub entity_category: Option<String>,
}

/// `m.iasZoneAlarm(args)` (`keepAliveTimeout`, a function, is not ported).
#[derive(Clone, Debug, Default)]
pub struct IasZoneArgs {
    pub zone_type: String,
    pub zone_attributes: Vec<String>,
    /// `zoneStatusReporting`: reporting of `zoneStatus` on every endpoint with the cluster
    pub zone_status_reporting: Option<ReportingConfig>,
    /// `description`: replaces the description of the `generic` zone's exposes
    pub description: Option<String>,
    pub invert_alarm: bool,
    /// `endpointId`: only messages of this endpoint
    pub endpoint_id: Option<u8>,
    /// `alarmTimeout`: the alarms are cleared `<zone>_timeout` seconds (default 90) after a message
    pub alarm_timeout: bool,
    pub manufacturer_zone_attributes: Vec<ManufacturerZoneAttribute>,
}

/// The exposes and the names of alarm 1 / alarm 2.
fn zone_exposes(args: &IasZoneArgs) -> Result<(Vec<Expose>, String, String)> {
    let zone_type = &args.zone_type;
    let has = |n: &str| args.zone_attributes.iter().any(|a| a == n);
    let mut exposes = vec![];
    let names = if zone_type == "generic" {
        // every zone attribute as it is (`alarm_1` / `alarm_2` included)
        for a in &args.zone_attributes {
            let e = ias_expose(a)?;
            exposes.push(match &args.description {
                Some(d) => e.with_description(d),
                None => e,
            });
        }
        ("alarm_1".to_string(), "alarm_2".to_string())
    } else if has("alarm_1") && has("alarm_2") {
        let base = ias_expose(zone_type)?;
        let desc = base.description.clone().unwrap_or_default();
        for n in ["alarm_1", "alarm_2"] {
            let name = format!("{zone_type}_{n}");
            exposes.push(
                Expose::binary(&name, access::STATE, json!(true), json!(false))
                    .with_description(&format!("{desc} ({n})")),
            );
        }
        (
            format!("{zone_type}_alarm_1"),
            format!("{zone_type}_alarm_2"),
        )
    } else {
        exposes.push(ias_expose(zone_type)?);
        (zone_type.clone(), zone_type.clone())
    };
    if zone_type != "generic" {
        for a in &args.zone_attributes {
            if a != "alarm_1" && a != "alarm_2" {
                exposes.push(ias_expose(a)?);
            }
        }
    }
    for attr in &args.manufacturer_zone_attributes {
        let mut e = Expose::binary(
            &attr.name,
            access::STATE,
            attr.value_on.clone(),
            attr.value_off.clone(),
        )
        .with_description(&attr.description);
        if let Some(c) = &attr.entity_category {
            e = e.with_category(c);
        }
        exposes.push(e);
    }
    Ok((exposes, names.0, names.1))
}

fn zone_message_types() -> Vec<MessageType> {
    vec![
        MessageType::command("statusChangeNotification"),
        MessageType::AttributeReport,
        MessageType::ReadResponse,
    ]
}

/// `alarmTimeout`: on every message, cancel the endpoint's timer and start one clearing both
/// alarms after `<zone>_timeout` seconds (90 by default, none for 0).
fn alarm_timeout(args: &IasZoneArgs, alarm1: &str, alarm2: &str) -> Responder {
    let (property, endpoint_id) = (format!("{}_timeout", args.zone_type), args.endpoint_id);
    let clear = Payload::from_iter([
        (alarm1.to_string(), json!(false)),
        (alarm2.to_string(), json!(false)),
    ]);
    Responder {
        cluster: "ssIasZone".into(),
        types: zone_message_types(),
        respond: RespondImpl::Native(Arc::new(move |msg, meta| {
            if endpoint_id.is_some_and(|id| id != msg.endpoint) {
                return vec![];
            }
            // `options[x] != null ? Number(options[x]) : 90` (NaN fires at once, like setTimeout)
            let timeout = meta.options.defined(&property).map_or(90.0, js::number);
            let key = format!("ias_alarm_timeout_{}", msg.endpoint);
            let mut actions = vec![Action::CancelTimers { key: key.clone() }];
            if timeout != 0.0 {
                actions.push(Action::Timer {
                    key,
                    #[expect(clippy::cast_possible_truncation, reason = "milliseconds of a timer")]
                    ms: (timeout * 1000.0).max(0.0) as u64,
                    action: Box::new(Action::PublishState(clear.clone())),
                });
            }
            actions
        })),
    }
}

/// `m.iasZoneAlarm(args)`
pub fn ias_zone_alarm(args: IasZoneArgs) -> Result<Extend> {
    let (exposes, alarm1, alarm2) = zone_exposes(&args)?;
    let invert = (args.zone_type == "contact") != args.invert_alarm;
    let options = if args.alarm_timeout {
        vec![
            Expose::numeric(&format!("{}_timeout", args.zone_type), access::SET)
                .with_value_min(0.into())
                .with_description(&format!(
                    "Time in seconds after which {} is cleared after detecting it (default 90 seconds).",
                    args.zone_type
                )),
        ]
    } else {
        vec![]
    };
    let responders = if args.alarm_timeout {
        vec![alarm_timeout(&args, &alarm1, &alarm2)]
    } else {
        vec![]
    };
    let (attrs, manufacturer, endpoint_id) = (
        args.zone_attributes.clone(),
        args.manufacturer_zone_attributes.clone(),
        args.endpoint_id,
    );
    let from_zigbee = vec![fz(
        "ssIasZone",
        zone_message_types(),
        options,
        Arc::new(move |msg, _| {
            if endpoint_id.is_some_and(|id| id != msg.endpoint) {
                return None;
            }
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
            for attr in &manufacturer {
                p.insert(attr.name.clone(), json!(bit(attr.bit)));
            }
            Some(p)
        }),
    )];
    let configure = args
        .zone_status_reporting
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
        responders,
        ..Default::default()
    })
}
