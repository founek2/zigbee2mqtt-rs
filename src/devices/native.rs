//! Native building blocks — ports of herdsman-converters `fz.*`, `tz.*` and modern extends.

use std::sync::Arc;

use anyhow::{Result, bail};
use serde_json::{Value as Json, json};

use super::exposes::{Expose, access, presets};
use super::{Action, Extend, FromZigbee, FzImpl, GetImpl, Meta, NativeFz, Payload, SetImpl, SetResult, ToZigbee, ZclMessage, number_json};

const REPORT: [&str; 2] = ["attributeReport", "readResponse"];

fn fz(cluster: &str, types: &[&str], options: Vec<Expose>, f: NativeFz) -> FromZigbee {
    FromZigbee {
        cluster: cluster.into(),
        types: types.iter().map(|t| (*t).to_string()).collect(),
        options,
        convert: FzImpl::Native(f),
    }
}

fn num(data: &Payload, key: &str) -> Option<f64> {
    data.get(key).and_then(Json::as_f64)
}

/// Reads a cached attribute value of the endpoint the message came from.
fn cached(meta: &Meta, msg: &ZclMessage, cluster: &str, attr: &str) -> Option<f64> {
    meta.device.endpoint(msg.endpoint)?.cached_attribute(cluster, attr)?.as_f64()
}

// --- fromZigbee ---------------------------------------------------------------------------

pub fn fz_on_off() -> FromZigbee {
    fz(
        "genOnOff",
        &REPORT,
        vec![presets::state_action()],
        Arc::new(|msg, meta| {
            let on_off = num(&msg.data, "onOff")?;
            let state = if on_off == 1.0 { "ON" } else { "OFF" };
            let mut p = Payload::new();
            p.insert("state".into(), json!(state));
            if meta.options.get("state_action").and_then(Json::as_bool) == Some(true) {
                p.insert("action".into(), json!(state.to_lowercase()));
            }
            Some(p)
        }),
    )
}

pub fn fz_device_temperature() -> FromZigbee {
    fz(
        "genDeviceTempCfg",
        &REPORT,
        vec![],
        Arc::new(|msg, _| {
            let v = msg.data.get("currentTemperature")?;
            Some(Payload::from_iter([("device_temperature".to_string(), v.clone())]))
        }),
    )
}

pub fn fz_electrical_measurement() -> FromZigbee {
    const LOOKUP: &[(&str, &str, &str)] = &[
        ("activePower", "power", "acPower"),
        ("apparentPower", "power_apparent", "acPower"),
        ("reactivePower", "power_reactive", "acPower"),
        ("rmsCurrent", "current", "acCurrent"),
        ("neutralCurrent", "current_neutral", "acCurrent"),
        ("rmsVoltage", "voltage", "acVoltage"),
        ("acFrequency", "ac_frequency", "acFrequency"),
        ("dcPower", "power", "dcPower"),
        ("dcCurrent", "current", "dcCurrent"),
        ("dcVoltage", "voltage", "dcVoltage"),
    ];
    fz(
        "haElectricalMeasurement",
        &REPORT,
        vec![],
        Arc::new(|msg, meta| {
            let factor = |key: &str| -> f64 {
                let m = cached(meta, msg, "haElectricalMeasurement", &format!("{key}Multiplier"));
                let d = cached(meta, msg, "haElectricalMeasurement", &format!("{key}Divisor"));
                match (m, d) {
                    (Some(m), Some(d)) if m != 0.0 && d != 0.0 => m / d,
                    _ => 1.0,
                }
            };
            let mut p = Payload::new();
            for (key, name, factor_key) in LOOKUP {
                if let Some(v) = num(&msg.data, key) {
                    p.insert((*name).into(), number_json(v * factor(factor_key)));
                }
            }
            if let Some(pf) = num(&msg.data, "powerFactor") {
                p.insert("power_factor".into(), number_json(super::precision_round(pf / 100.0, 2)));
            }
            Some(p)
        }),
    )
}

pub fn fz_metering() -> FromZigbee {
    fz(
        "seMetering",
        &REPORT,
        vec![],
        Arc::new(|msg, meta| {
            let m = cached(meta, msg, "seMetering", "multiplier");
            let d = cached(meta, msg, "seMetering", "divisor");
            let factor = match (m, d) {
                (Some(m), Some(d)) if m != 0.0 && d != 0.0 => Some(m / d),
                _ => None,
            };
            let mut p = Payload::new();
            if let Some(v) = num(&msg.data, "instantaneousDemand") {
                p.insert("power".into(), number_json(factor.map_or(v, |f| v * f * 1000.0)));
            }
            if let Some(v) = num(&msg.data, "currentSummDelivered") {
                p.insert("energy".into(), number_json(v * factor.unwrap_or(1.0)));
            }
            if let Some(v) = num(&msg.data, "currentSummReceived") {
                p.insert("produced_energy".into(), number_json(v * factor.unwrap_or(1.0)));
            }
            Some(p)
        }),
    )
}

// --- toZigbee -----------------------------------------------------------------------------

pub fn tz_on_off() -> ToZigbee {
    ToZigbee {
        keys: vec!["state".into(), "on_time".into(), "off_wait_time".into()],
        options: vec![],
        set: Some(SetImpl::Native(Arc::new(|key, value, meta| {
            if key != "state" {
                bail!("'{key}' is not supported by this PoC");
            }
            let state = value.as_str().map(str::to_lowercase).unwrap_or_default();
            let command = match state.as_str() {
                "off" => 0,
                "on" => 1,
                "toggle" => 2,
                _ => bail!("Invalid state '{value}', expected ON, OFF or TOGGLE"),
            };
            let new_state = match state.as_str() {
                "toggle" => match meta.state.get("state").and_then(Json::as_str) {
                    Some("ON") => Some("OFF"),
                    Some("OFF") => Some("ON"),
                    _ => None,
                },
                "on" => Some("ON"),
                _ => Some("OFF"),
            };
            Ok(SetResult {
                actions: vec![Action::Command {
                    endpoint: None,
                    cluster: "genOnOff".into(),
                    command,
                    cluster_specific: true,
                    payload: vec![],
                    manufacturer_code: None,
                }],
                state: new_state.map(|s| Payload::from_iter([("state".to_string(), json!(s))])).unwrap_or_default(),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, _| Ok(vec![read("genOnOff", &["onOff"])])))),
    }
}

pub fn read(cluster: &str, attributes: &[&str]) -> Action {
    Action::Read {
        endpoint: None,
        cluster: cluster.into(),
        attributes: attributes.iter().map(|a| (*a).to_string()).collect(),
        manufacturer_code: None,
    }
}

/// `setupAttributes`: bind + configure reporting (+ read when the expose is gettable).
fn setup_reporting(cluster: &str, attribute: &str, cfg: ReportingConfig, read_after: bool) -> Vec<Action> {
    let mut v = vec![
        Action::Bind { endpoint: None, cluster: cluster.into() },
        Action::ConfigureReporting {
            endpoint: None,
            cluster: cluster.into(),
            attribute: attribute.into(),
            min: cfg.min,
            max: cfg.max,
            change: json!(cfg.change),
        },
    ];
    if read_after {
        v.push(read(cluster, &[attribute]));
    }
    v
}

#[derive(Clone, Copy, Debug)]
pub struct ReportingConfig {
    pub min: u16,
    pub max: u16,
    pub change: i64,
}

// --- extends ------------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct BatteryArgs {
    pub percentage: bool,
    pub voltage: bool,
    pub low_status: bool,
    pub percentage_reporting: bool,
    pub voltage_reporting: bool,
    pub dont_divide_percentage: bool,
    pub percentage_reporting_config: ReportingConfig,
    pub voltage_reporting_config: ReportingConfig,
}

impl Default for BatteryArgs {
    fn default() -> Self {
        let cfg = ReportingConfig { min: 3600, max: 65000, change: 10 };
        Self {
            percentage: true,
            voltage: false,
            low_status: false,
            percentage_reporting: true,
            voltage_reporting: false,
            dont_divide_percentage: false,
            percentage_reporting_config: cfg,
            voltage_reporting_config: cfg,
        }
    }
}

/// `m.battery()`
pub fn battery(args: BatteryArgs) -> Extend {
    let mut exposes = vec![];
    if args.percentage {
        exposes.push(
            Expose::numeric("battery", access::STATE_GET)
                .with_unit("%")
                .with_description("Remaining battery in %")
                .with_value_min(json!(0))
                .with_value_max(json!(100))
                .with_category("diagnostic"),
        );
    }
    if args.voltage {
        exposes.push(
            Expose::numeric("voltage", access::STATE_GET)
                .with_unit("mV")
                .with_description("Reported battery voltage in millivolts")
                .with_category("diagnostic"),
        );
    }
    if args.low_status {
        exposes.push(
            Expose::binary("battery_low", access::STATE, json!(true), json!(false))
                .with_description("Empty battery indicator")
                .with_category("diagnostic"),
        );
    }
    let a = args.clone();
    let from_zigbee = vec![fz(
        "genPowerCfg",
        &REPORT,
        vec![],
        Arc::new(move |msg, _| {
            let mut p = Payload::new();
            if let Some(v) = num(&msg.data, "batteryPercentageRemaining").filter(|v| *v < 255.0) {
                let pct = if a.dont_divide_percentage { v } else { v / 2.0 };
                p.insert("battery".into(), number_json(super::precision_round(pct, 2)));
            }
            if let Some(v) = num(&msg.data, "batteryVoltage").filter(|v| *v < 255.0)
                && a.voltage
            {
                p.insert("voltage".into(), number_json(v * 100.0));
            }
            if let Some(v) = msg.data.get("batteryAlarmState").and_then(Json::as_u64)
                && a.low_status
            {
                let low = v & 0x0f != 0 || v & (0x0f << 10) != 0 || v & (0x0f << 20) != 0;
                p.insert("battery_low".into(), json!(low));
            }
            Some(p)
        }),
    )];
    let to_zigbee = vec![ToZigbee {
        keys: vec!["battery".into(), "voltage".into()],
        options: vec![],
        set: None,
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![read("genPowerCfg", &["batteryPercentageRemaining"]), read("genPowerCfg", &["batteryVoltage"])])
        }))),
    }];
    let mut configure = vec![];
    if args.percentage_reporting {
        configure.extend(setup_reporting("genPowerCfg", "batteryPercentageRemaining", args.percentage_reporting_config, true));
    }
    if args.voltage_reporting {
        configure.extend(setup_reporting("genPowerCfg", "batteryVoltage", args.voltage_reporting_config, true));
    }
    Extend { exposes, options: vec![], from_zigbee, to_zigbee, configure }
}

/// `IAS_EXPOSE_LOOKUP` subset.
fn ias_expose(name: &str) -> Result<Expose> {
    let b = |n: &str, d: &str| Expose::binary(n, access::STATE, json!(true), json!(false)).with_description(d);
    Ok(match name {
        "contact" => Expose::binary("contact", access::STATE, json!(false), json!(true))
            .with_description("Indicates whether the device is opened or closed"),
        "occupancy" => b("occupancy", "Indicates whether the device detected occupancy"),
        "water_leak" => b("water_leak", "Indicates whether the device detected a water leak"),
        "smoke" => b("smoke", "Indicates whether the device detected smoke"),
        "vibration" => b("vibration", "Indicates whether the device detected vibration"),
        "tamper" => b("tamper", "Indicates whether the device is tampered").with_category("diagnostic"),
        "battery_low" => b("battery_low", "Indicates whether the battery of the device is almost empty").with_category("diagnostic"),
        "trouble" => b("trouble", "Indicates whether the device is currently having trouble").with_category("diagnostic"),
        other => bail!("unsupported IAS zone attribute '{other}'"),
    })
}

/// `m.iasZoneAlarm()` (without alarm timeouts).
pub fn ias_zone_alarm(zone_type: &str, zone_attributes: Vec<String>) -> Result<Extend> {
    let both = zone_attributes.iter().any(|a| a == "alarm_1") && zone_attributes.iter().any(|a| a == "alarm_2");
    let mut exposes = vec![];
    let (alarm1, alarm2) = if both {
        let base = ias_expose(zone_type)?;
        let desc = base.description.clone().unwrap_or_default();
        for n in ["alarm_1", "alarm_2"] {
            exposes.push(
                Expose::binary(&format!("{zone_type}_{n}"), access::STATE, json!(true), json!(false))
                    .with_description(&format!("{desc} ({n})")),
            );
        }
        (format!("{zone_type}_alarm_1"), format!("{zone_type}_alarm_2"))
    } else {
        exposes.push(ias_expose(zone_type)?);
        (zone_type.to_string(), zone_type.to_string())
    };
    for a in &zone_attributes {
        if a != "alarm_1" && a != "alarm_2" {
            exposes.push(ias_expose(a)?);
        }
    }
    let invert = zone_type == "contact";
    let attrs = zone_attributes.clone();
    let from_zigbee = vec![fz(
        "ssIasZone",
        &["commandStatusChangeNotification", "attributeReport", "readResponse"],
        vec![],
        Arc::new(move |msg, _| {
            let status = msg.data.get("zonestatus").or_else(|| msg.data.get("zoneStatus"))?.as_u64()?;
            let bit = |n: u32| status & (1 << n) != 0;
            let mut p = Payload::new();
            let has = |n: &str| attrs.iter().any(|a| a == n);
            if has("alarm_1") {
                p.insert(alarm1.clone(), json!(bit(0) != invert));
            }
            if has("alarm_2") {
                p.insert(alarm2.clone(), json!(bit(1) != invert));
            }
            for (name, n) in [("tamper", 2), ("battery_low", 3), ("supervision_reports", 4), ("restore_reports", 5), ("trouble", 6), ("ac_status", 7), ("test", 8), ("battery_defect", 9)] {
                if has(name) {
                    p.insert(name.into(), json!(bit(n)));
                }
            }
            Some(p)
        }),
    )];
    Ok(Extend { exposes, options: vec![], from_zigbee, to_zigbee: vec![], configure: vec![] })
}
