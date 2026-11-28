//! Native building blocks — ports of herdsman-converters `fz.*`, `tz.*` and modern extends.

use std::sync::Arc;

use anyhow::{Result, bail};
use serde_json::{Value as Json, json};

use super::exposes::{Expose, access, presets};
use super::{
    Action, Extend, FromZigbee, FzImpl, GetImpl, Meta, NativeFz, Payload, SetImpl, SetResult,
    ToZigbee, ZclAction, ZclMessage, number_json,
};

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
    meta.device
        .endpoint(msg.endpoint)?
        .cached_attribute(cluster, attr)?
        .as_f64()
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
            p.insert(meta.postfix("state", msg), json!(state));
            if meta.options.get("state_action").and_then(Json::as_bool) == Some(true) {
                p.insert(
                    "action".into(),
                    json!(meta.postfix(&state.to_lowercase(), msg)),
                );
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
            Some(Payload::from_iter([(
                "device_temperature".to_string(),
                v.clone(),
            )]))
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
                let m = cached(
                    meta,
                    msg,
                    "haElectricalMeasurement",
                    &format!("{key}Multiplier"),
                );
                let d = cached(
                    meta,
                    msg,
                    "haElectricalMeasurement",
                    &format!("{key}Divisor"),
                );
                match (m, d) {
                    (Some(m), Some(d)) if m != 0.0 && d != 0.0 => m / d,
                    _ => 1.0,
                }
            };
            let mut p = Payload::new();
            for (key, name, factor_key) in LOOKUP {
                if let Some(v) = num(&msg.data, key) {
                    p.insert(meta.postfix(name, msg), number_json(v * factor(factor_key)));
                }
            }
            if let Some(pf) = num(&msg.data, "powerFactor") {
                p.insert(
                    meta.postfix("power_factor", msg),
                    number_json(super::precision_round(pf / 100.0, 2)),
                );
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
                p.insert(
                    meta.postfix("power", msg),
                    number_json(factor.map_or(v, |f| v * f * 1000.0)),
                );
            }
            if let Some(v) = num(&msg.data, "currentSummDelivered") {
                p.insert(
                    meta.postfix("energy", msg),
                    number_json(v * factor.unwrap_or(1.0)),
                );
            }
            if let Some(v) = num(&msg.data, "currentSummReceived") {
                p.insert(
                    meta.postfix("produced_energy", msg),
                    number_json(v * factor.unwrap_or(1.0)),
                );
            }
            Some(p)
        }),
    )
}

// --- toZigbee -----------------------------------------------------------------------------

/// herdsman `tz.on_off` (state from `meta.message`, `on_time` / `off_wait_time` via onWithTimedOff).
pub fn tz_on_off() -> ToZigbee {
    ToZigbee {
        endpoints: None,
        keys: vec!["state".into(), "on_time".into(), "off_wait_time".into()],
        options: vec![],
        set: Some(SetImpl::Native(Arc::new(|_, _, meta| {
            on_off_set(meta.message.get("state"), meta)
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![read("genOnOff", &["onOff"])])
        }))),
    }
}

pub fn command(cluster: &str, command: u8, payload: Vec<u8>) -> Action {
    Action::Zcl(ZclAction::Command {
        endpoint: None,
        cluster: cluster.into(),
        command,
        cluster_specific: true,
        payload,
        manufacturer_code: None,
        disable_response: false,
    })
}

/// `tz.on_off.convertSet` for an explicit `state` value.
pub fn on_off_set(state: Option<&Json>, meta: &Meta) -> Result<SetResult> {
    let state = state
        .and_then(Json::as_str)
        .map(str::to_lowercase)
        .unwrap_or_default();
    if !["toggle", "off", "on"].contains(&state.as_str()) {
        bail!("'{state}' not allowed, expected one of: toggle, off, on");
    }
    let (on_time, off_wait) = (
        meta.message.get("on_time"),
        meta.message.get("off_wait_time"),
    );
    if state == "on"
        && (on_time.is_some_and(|v| !v.is_null()) || off_wait.is_some_and(|v| !v.is_null()))
    {
        let tenths = |v: Option<&Json>, name: &str| -> Result<u16> {
            let v = match v.filter(|v| !v.is_null()) {
                None => 0.0,
                Some(v) => v
                    .as_f64()
                    .ok_or_else(|| anyhow::anyhow!("The {name} value must be a number!"))?,
            };
            let t = (v * 10.0).round();
            if !(0.0..=65534.0).contains(&t) {
                bail!("The {name} value must be between 0 and 6553.4, got '{v}'");
            }
            Ok(t as u16)
        };
        let (ontime, offwaittime) = (
            tenths(on_time, "on_time")?,
            tenths(off_wait, "off_wait_time")?,
        );
        let mut payload = vec![0];
        payload.extend_from_slice(&ontime.to_le_bytes());
        payload.extend_from_slice(&offwaittime.to_le_bytes());
        return Ok(SetResult {
            actions: vec![command("genOnOff", 0x42, payload)],
            state: Payload::new(),
        });
    }
    let id = match state.as_str() {
        "off" => 0,
        "on" => 1,
        _ => 2,
    };
    let new_state = if state == "toggle" {
        // meta.state[`state${meta.endpoint_name ? `_${meta.endpoint_name}` : ""}`]
        let current = match meta.endpoint_name {
            Some(n) => meta.state.get(&format!("state_{n}")),
            None => meta.state.get("state"),
        };
        match current.and_then(Json::as_str) {
            Some(current) => Payload::from_iter([(
                "state".to_string(),
                json!(if current == "OFF" { "ON" } else { "OFF" }),
            )]),
            None => Payload::new(),
        }
    } else {
        Payload::from_iter([("state".to_string(), json!(state.to_uppercase()))])
    };
    Ok(SetResult {
        actions: vec![command("genOnOff", id, vec![])],
        state: new_state,
    })
}

pub fn read(cluster: &str, attributes: &[&str]) -> Action {
    Action::Zcl(ZclAction::Read {
        endpoint: None,
        cluster: cluster.into(),
        attributes: attributes.iter().map(|a| (*a).to_string()).collect(),
        manufacturer_code: None,
    })
}

/// `setupAttributes`: bind + configure reporting (+ read when the expose is gettable).
fn setup_reporting(
    cluster: &str,
    attribute: &str,
    cfg: ReportingConfig,
    read_after: bool,
) -> Vec<Action> {
    let mut v = vec![
        Action::Zcl(ZclAction::Bind {
            endpoint: None,
            cluster: cluster.into(),
        }),
        Action::Zcl(ZclAction::ConfigureReporting {
            endpoint: None,
            cluster: cluster.into(),
            attribute: attribute.into(),
            min: cfg.min,
            max: cfg.max,
            change: json!(cfg.change),
        }),
    ];
    if read_after {
        v.push(Action::Optional(Box::new(read(cluster, &[attribute]))));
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
    /// `None` (herdsman `false`): the attribute is only read at configure, no reporting
    pub percentage_reporting_config: Option<ReportingConfig>,
    pub voltage_reporting_config: Option<ReportingConfig>,
}

impl Default for BatteryArgs {
    fn default() -> Self {
        let cfg = ReportingConfig {
            min: 3600,
            max: 65000,
            change: 10,
        };
        Self {
            percentage: true,
            voltage: false,
            low_status: false,
            percentage_reporting: true,
            voltage_reporting: false,
            dont_divide_percentage: false,
            percentage_reporting_config: Some(cfg),
            voltage_reporting_config: Some(cfg),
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
                p.insert(
                    "battery".into(),
                    number_json(super::precision_round(pct, 2)),
                );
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
        endpoints: None,
        keys: vec!["battery".into(), "voltage".into()],
        options: vec![],
        set: None,
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![
                read("genPowerCfg", &["batteryPercentageRemaining"]),
                read("genPowerCfg", &["batteryVoltage"]),
            ])
        }))),
    }];
    let mut configure = vec![];
    // herdsman `setupConfigureForReporting`: with `config: false` the (gettable) attribute is
    // only read
    for (enabled, attribute, cfg) in [
        (
            args.percentage_reporting,
            "batteryPercentageRemaining",
            args.percentage_reporting_config,
        ),
        (
            args.voltage_reporting,
            "batteryVoltage",
            args.voltage_reporting_config,
        ),
    ] {
        if !enabled {
            continue;
        }
        match cfg {
            Some(cfg) => configure.extend(setup_reporting("genPowerCfg", attribute, cfg, true)),
            None => configure.push(Action::Optional(Box::new(read(
                "genPowerCfg",
                &[attribute],
            )))),
        }
    }
    Extend {
        exposes,
        from_zigbee,
        to_zigbee,
        configure,
        ..Default::default()
    }
}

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
        other => bail!("unsupported IAS zone attribute '{other}'"),
    })
}

/// `m.iasZoneAlarm()` (without alarm timeouts).
pub fn ias_zone_alarm(zone_type: &str, zone_attributes: Vec<String>) -> Result<Extend> {
    let both = zone_attributes.iter().any(|a| a == "alarm_1")
        && zone_attributes.iter().any(|a| a == "alarm_2");
    let mut exposes = vec![];
    let (alarm1, alarm2) = if both {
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
    for a in &zone_attributes {
        if a != "alarm_1" && a != "alarm_2" {
            exposes.push(ias_expose(a)?);
        }
    }
    let invert = zone_type == "contact";
    let attrs = zone_attributes.clone();
    let from_zigbee = vec![fz(
        "ssIasZone",
        &[
            "commandStatusChangeNotification",
            "attributeReport",
            "readResponse",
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
    Ok(Extend {
        exposes,
        from_zigbee,
        ..Default::default()
    })
}

// --- more fromZigbee / toZigbee ---------------------------------------------------------

/// `fz.temperature`
pub fn fz_temperature() -> FromZigbee {
    fz(
        "msTemperatureMeasurement",
        &REPORT,
        vec![],
        Arc::new(|msg, _| {
            let v = num(&msg.data, "measuredValue")?;
            Some(Payload::from_iter([(
                "temperature".to_string(),
                number_json(v / 100.0),
            )]))
        }),
    )
}

/// `fz.humidity` (values outside 0..100 are dropped)
pub fn fz_humidity() -> FromZigbee {
    fz(
        "msRelativeHumidity",
        &REPORT,
        vec![],
        Arc::new(|msg, _| {
            let h = num(&msg.data, "measuredValue").unwrap_or(f64::NAN) / 100.0;
            (0.0..=100.0)
                .contains(&h)
                .then(|| Payload::from_iter([("humidity".to_string(), number_json(h))]))
        }),
    )
}

/// `utils.batteryVoltageToPercentage` for a linear `{min, max}` range (`toPercentage`).
pub fn battery_voltage_to_percentage(voltage: f64, min: f64, max: f64) -> i64 {
    let v = voltage.clamp(min, max);
    (((v - min) / (max - min)) * 100.0).round() as i64
}

/// `fz.battery` (legacy converter, `meta.battery.voltageToPercentage` / `dontDividePercentage`).
pub fn fz_battery(
    voltage_to_percentage: Option<(f64, f64)>,
    dont_divide_percentage: bool,
) -> FromZigbee {
    fz(
        "genPowerCfg",
        &REPORT,
        vec![],
        Arc::new(move |msg, _| {
            let mut p = Payload::new();
            if voltage_to_percentage.is_none()
                && let Some(v) = num(&msg.data, "batteryPercentageRemaining").filter(|v| *v < 255.0)
            {
                let pct = if dont_divide_percentage { v } else { v / 2.0 };
                p.insert(
                    "battery".into(),
                    number_json(super::precision_round(pct, 2)),
                );
            }
            if let Some(v) = num(&msg.data, "batteryVoltage").filter(|v| *v < 255.0) {
                p.insert("voltage".into(), number_json(v * 100.0));
                if let Some((min, max)) = voltage_to_percentage {
                    p.insert(
                        "battery".into(),
                        json!(battery_voltage_to_percentage(v * 100.0, min, max)),
                    );
                }
            }
            if let Some(v) = msg.data.get("batteryAlarmState").and_then(Json::as_u64) {
                let low = v & 0x0f != 0 || v & (0x0f << 10) != 0 || v & (0x0f << 20) != 0;
                p.insert("battery_low".into(), json!(low));
            }
            Some(p)
        }),
    )
}

/// `fz.command_toggle`
pub fn fz_command_toggle() -> FromZigbee {
    fz(
        "genOnOff",
        &["commandToggle"],
        vec![],
        Arc::new(|_, _| {
            Some(Payload::from_iter([(
                "action".to_string(),
                json!("toggle"),
            )]))
        }),
    )
}

/// `fz.power_on_behavior` (genOnOff `startUpOnOff`)
pub fn fz_power_on_behavior() -> FromZigbee {
    fz(
        "genOnOff",
        &REPORT,
        vec![],
        Arc::new(|msg, meta| {
            let v = msg.data.get("startUpOnOff")?.as_u64()?;
            let name = match v {
                0 => json!("off"),
                1 => json!("on"),
                2 => json!("toggle"),
                255 => json!("previous"),
                _ => Json::Null,
            };
            Some(Payload::from_iter([(
                meta.postfix("power_on_behavior", msg),
                name,
            )]))
        }),
    )
}

/// herdsman `utils.getFromLookup` (key as given, lower case or upper case).
pub fn lookup<'a>(value: &Json, table: &'a [(String, Json)]) -> Result<&'a Json> {
    let find = |k: &str| table.iter().find(|(n, _)| n == k).map(|(_, v)| v);
    let found = match value {
        Json::String(s) => find(s)
            .or_else(|| find(&s.to_lowercase()))
            .or_else(|| find(&s.to_uppercase())),
        Json::Number(n) => find(&n.to_string()),
        Json::Bool(b) => find(&b.to_string()),
        _ => None,
    };
    found.ok_or_else(|| {
        let keys: Vec<&str> = table.iter().map(|(k, _)| k.as_str()).collect();
        anyhow::anyhow!(
            "Value '{value}' is not allowed, expected one of {}",
            keys.join(", ")
        )
    })
}

fn table(pairs: &[(&str, i64)]) -> Vec<(String, Json)> {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_string(), json!(v)))
        .collect()
}

/// `tz.power_on_behavior`
pub fn tz_power_on_behavior() -> ToZigbee {
    ToZigbee {
        endpoints: None,
        keys: vec!["power_on_behavior".into()],
        options: vec![],
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            let value = value
                .as_str()
                .ok_or_else(|| anyhow::anyhow!("'{key}' must be a string"))?
                .to_lowercase();
            let v = lookup(
                &json!(value),
                &table(&[("off", 0), ("on", 1), ("toggle", 2), ("previous", 255)]),
            )?
            .clone();
            Ok(SetResult {
                actions: vec![write("genOnOff", "startUpOnOff", v)],
                state: Payload::from_iter([(key.to_string(), json!(value))]),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![read("genOnOff", &["startUpOnOff"])])
        }))),
    }
}

/// A write of one attribute whose data type comes from the cluster definition.
pub fn write(cluster: &str, attribute: &str, value: Json) -> Action {
    Action::Zcl(ZclAction::Write {
        endpoint: None,
        cluster: cluster.into(),
        attributes: vec![(attribute.into(), None, value)],
        manufacturer_code: None,
        disable_response: false,
    })
}

// --- generic modern extends -----------------------------------------------------------------

/// `TIME_LOOKUP` of herdsman-converters' modernExtend.
pub fn reporting_time(name: &str) -> Option<u16> {
    Some(match name {
        "MAX" => 65000,
        "4_HOURS" => 14400,
        "1_HOUR" => 3600,
        "30_MINUTES" => 1800,
        "5_MINUTES" => 300,
        "2_MINUTES" => 120,
        "1_MINUTE" => 60,
        "10_SECONDS" => 10,
        "5_SECONDS" => 5,
        "1_SECOND" => 1,
        "MIN" => 0,
        _ => return None,
    })
}

/// herdsman `utils.exposeEndpoints`: one copy of `expose` per endpoint name.
pub fn expose_endpoints(expose: Expose, endpoint_names: Option<&[String]>) -> Vec<Expose> {
    match endpoint_names {
        Some(names) => names
            .iter()
            .map(|n| expose.clone().with_endpoint(n))
            .collect(),
        None => vec![expose],
    }
}

/// `m.onOff()`
pub fn on_off(
    power_on_behavior: bool,
    configure_reporting: bool,
    description: Option<&str>,
    endpoint_names: Option<Vec<String>>,
) -> Extend {
    let names = endpoint_names.as_deref();
    let mut exposes = expose_endpoints(
        description.map_or_else(presets::switch, Expose::switch),
        names,
    );
    let mut from_zigbee = vec![fz_on_off()];
    let mut to_zigbee = vec![ToZigbee {
        endpoints: endpoint_names.clone(),
        ..tz_on_off()
    }];
    if power_on_behavior {
        exposes.extend(expose_endpoints(
            presets::power_on_behavior(&["off", "on", "toggle", "previous"]),
            names,
        ));
        from_zigbee.push(fz_power_on_behavior());
        to_zigbee.push(tz_power_on_behavior());
    }
    let mut configure = vec![];
    if configure_reporting {
        // setupAttributes(device, ...): every endpoint with genOnOff
        configure.push(Action::ForEachEndpoint {
            endpoints: super::EndpointSelector::InputCluster("genOnOff".into()),
            actions: setup_reporting(
                "genOnOff",
                "onOff",
                ReportingConfig {
                    min: 0,
                    max: 65000,
                    change: 1,
                },
                true,
            ),
        });
        if power_on_behavior {
            configure.push(Action::ForEachEndpoint {
                endpoints: super::EndpointSelector::InputCluster("genOnOff".into()),
                actions: vec![Action::Optional(Box::new(read(
                    "genOnOff",
                    &["startUpOnOff"],
                )))],
            });
        }
        configure.push(set_power_source_when_unknown("Mains (single phase)"));
    }
    Extend {
        exposes,
        from_zigbee,
        to_zigbee,
        configure,
        ..Default::default()
    }
}

/// `configureSetPowerSourceWhenUnknown`
pub fn set_power_source_when_unknown(power_source: &str) -> Action {
    Action::SetDeviceField {
        field: "powerSource".into(),
        value: json!(power_source),
        only_if: Some(json!("Unknown")),
    }
}

/// `m.forcePowerSource()`
pub fn force_power_source(power_source: &str) -> Extend {
    let configure = vec![Action::SetDeviceField {
        field: "powerSource".into(),
        value: json!(power_source),
        only_if: None,
    }];
    Extend {
        configure,
        ..Default::default()
    }
}

/// `m.quirkCheckinInterval()`
pub fn quirk_checkin_interval(seconds: u64) -> Extend {
    let configure = vec![Action::SetDeviceField {
        field: "checkinInterval".into(),
        value: json!(seconds),
        only_if: None,
    }];
    Extend {
        configure,
        ..Default::default()
    }
}

/// `m.bindCluster()`
pub fn bind_cluster(cluster: &str) -> Extend {
    Extend {
        configure: vec![Action::Zcl(ZclAction::Bind {
            endpoint: None,
            cluster: cluster.into(),
        })],
        ..Default::default()
    }
}

/// `m.identify()`
/// zigbee-herdsman-converters `hasAlreadyProcessedMessage`: a transaction id seen in the last
/// 10 s for the same key (device endpoint) is a duplicate; the last 5 ids are kept per key.
pub fn already_processed(key: &str, id: i64) -> bool {
    use std::collections::HashMap;
    use std::sync::{LazyLock, Mutex};
    use std::time::{Duration, Instant};
    /// key -> (transaction id, expiry)
    type Store = HashMap<String, Vec<(i64, Instant)>>;
    static STORE: LazyLock<Mutex<Store>> = LazyLock::new(Mutex::default);
    let now = Instant::now();
    let mut store = STORE.lock().unwrap_or_else(|e| e.into_inner());
    let entries = store.entry(key.to_string()).or_default();
    if entries.iter().any(|(i, expiry)| *i == id && *expiry > now) {
        return true;
    }
    entries.retain(|(i, expiry)| *expiry > now && *i != id);
    if entries.len() > 4
        && let Some(pos) = entries
            .iter()
            .enumerate()
            .min_by_key(|(_, (_, e))| *e)
            .map(|(p, _)| p)
    {
        entries.remove(pos);
    }
    entries.push((id, now + Duration::from_secs(10)));
    false
}

/// `hasAlreadyProcessedMessage(msg, model)` for a native converter.
fn msg_processed(msg: &ZclMessage, meta: &Meta) -> bool {
    already_processed(
        &format!("{}-{}", meta.device.ieee_addr, msg.endpoint),
        i64::from(msg.tsn),
    )
}

/// Simulated brightness per device endpoint (`globalStore` `simulated_brightness_brightness`).
fn simulated_brightness(key: &str, update: impl FnOnce(f64) -> f64) -> (f64, f64) {
    use std::collections::HashMap;
    use std::sync::{LazyLock, Mutex};
    static STORE: LazyLock<Mutex<HashMap<String, f64>>> = LazyLock::new(Mutex::default);
    let mut store = STORE.lock().unwrap_or_else(|e| e.into_inner());
    let current = *store.get(key).unwrap_or(&255.0);
    let next = update(current);
    store.insert(key.to_string(), next);
    (current, next)
}

/// herdsman `setupConfigureForBinding(cluster, "output", endpointNames)` (without endpoint
/// names: the endpoint implementing the cluster, as before endpoints were supported).
fn bind_output(cluster: &str, endpoint_names: Option<&[String]>) -> Action {
    match endpoint_names {
        Some(names) => Action::ForEachEndpoint {
            endpoints: super::EndpointSelector::Names(names.to_vec()),
            actions: vec![bind_action(cluster)],
        },
        None => bind_action(cluster),
    }
}

/// `actions` with the endpoint names (`${command}_${endpoint}`).
fn action_values(commands: &[String], endpoint_names: Option<&[String]>) -> Vec<Json> {
    match endpoint_names {
        Some(names) => commands
            .iter()
            .flat_map(|c| names.iter().map(move |e| json!(format!("{c}_{e}"))))
            .collect(),
        None => commands.iter().map(|c| json!(c)).collect(),
    }
}

/// `m.commandsOnOff({commands, bind, endpointNames})`
pub fn commands_on_off(
    commands: Vec<String>,
    bind: bool,
    endpoint_names: Option<Vec<String>>,
) -> Extend {
    let names = endpoint_names.as_deref();
    let expose = Expose::enumeration("action", access::STATE, action_values(&commands, names))
        .with_description("Triggered action (e.g. a button click)");
    let from_zigbee = vec![fz(
        "genOnOff",
        &[
            "commandOn",
            "commandOff",
            "commandOffWithEffect",
            "commandToggle",
        ],
        vec![],
        Arc::new(|msg, meta| {
            if msg_processed(msg, meta) {
                return None;
            }
            let action = match msg.msg_type.as_str() {
                "commandOn" => "on",
                "commandToggle" => "toggle",
                _ => "off",
            };
            // `action_group` needs the frame's group id, which messages do not carry yet
            Some(Payload::from_iter([(
                "action".to_string(),
                json!(meta.postfix(action, msg)),
            )]))
        }),
    )];
    Extend {
        exposes: vec![expose],
        from_zigbee,
        configure: if bind {
            vec![bind_output("genOnOff", names)]
        } else {
            vec![]
        },
        ..Default::default()
    }
}

/// `m.commandsLevelCtrl({commands, bind})` (without endpoint names): fz.command_move_to_level /
/// command_move / command_step / command_stop. `simulated_brightness` is applied to move to
/// level and step; brightness moves are not simulated (herdsman publishes them from a timer).
pub fn commands_level_ctrl(
    commands: Vec<String>,
    bind: bool,
    endpoint_names: Option<Vec<String>>,
) -> Extend {
    let names = endpoint_names.as_deref();
    let expose = Expose::enumeration("action", access::STATE, action_values(&commands, names))
        .with_description("Triggered action (e.g. a button click)")
        .with_category("diagnostic");
    let opt = || vec![presets::simulated_brightness()];
    let simulate = |msg: &ZclMessage, meta: &Meta, p: &mut Payload, f: &dyn Fn(f64) -> f64| {
        if meta
            .options
            .get("simulated_brightness")
            .is_some_and(|v| !v.is_null() && v != &json!(false))
        {
            let key = format!("{}-{}", meta.device.ieee_addr, msg.endpoint);
            let (current, next) = simulated_brightness(&key, f);
            p.insert(meta.postfix("brightness", msg), json!(next as i64));
            p.insert(
                meta.postfix("action_brightness_delta", msg),
                json!((next - current) as i64),
            );
        }
    };
    let from_zigbee = vec![
        fz(
            "genLevelCtrl",
            &["commandMoveToLevel", "commandMoveToLevelWithOnOff"],
            opt(),
            Arc::new(move |msg, meta| {
                if msg_processed(msg, meta) {
                    return None;
                }
                let level = num(&msg.data, "level")?;
                let mut p = Payload::from_iter([
                    (
                        "action".to_string(),
                        json!(meta.postfix("brightness_move_to_level", msg)),
                    ),
                    ("action_level".to_string(), json!(level as i64)),
                    (
                        "action_transition_time".to_string(),
                        json!(num(&msg.data, "transtime").unwrap_or(0.0) / 10.0),
                    ),
                ]);
                simulate(msg, meta, &mut p, &|_| level);
                Some(p)
            }),
        ),
        fz(
            "genLevelCtrl",
            &["commandMove", "commandMoveWithOnOff"],
            opt(),
            Arc::new(|msg, meta| {
                if msg_processed(msg, meta) {
                    return None;
                }
                let direction = if num(&msg.data, "movemode") == Some(1.0) {
                    "down"
                } else {
                    "up"
                };
                Some(Payload::from_iter([
                    (
                        "action".to_string(),
                        json!(meta.postfix(&format!("brightness_move_{direction}"), msg)),
                    ),
                    (
                        "action_rate".to_string(),
                        msg.data.get("rate").cloned().unwrap_or(Json::Null),
                    ),
                ]))
            }),
        ),
        fz(
            "genLevelCtrl",
            &["commandStep", "commandStepWithOnOff"],
            opt(),
            Arc::new(move |msg, meta| {
                if msg_processed(msg, meta) {
                    return None;
                }
                let down = num(&msg.data, "stepmode") == Some(1.0);
                let size = num(&msg.data, "stepsize").unwrap_or(0.0);
                let mut p = Payload::from_iter([
                    (
                        "action".to_string(),
                        json!(meta.postfix(
                            if down {
                                "brightness_step_down"
                            } else {
                                "brightness_step_up"
                            },
                            msg
                        )),
                    ),
                    ("action_step_size".to_string(), json!(size as i64)),
                    (
                        "action_transition_time".to_string(),
                        json!(num(&msg.data, "transtime").unwrap_or(0.0) / 10.0),
                    ),
                ]);
                let delta = if down { -size } else { size };
                simulate(msg, meta, &mut p, &|b| (b + delta).clamp(0.0, 255.0));
                Some(p)
            }),
        ),
        fz(
            "genLevelCtrl",
            &["commandStop", "commandStopWithOnOff"],
            opt(),
            Arc::new(|msg, meta| {
                if msg_processed(msg, meta) {
                    return None;
                }
                Some(Payload::from_iter([(
                    "action".to_string(),
                    json!(meta.postfix("brightness_stop", msg)),
                )]))
            }),
        ),
    ];
    Extend {
        exposes: vec![expose],
        from_zigbee,
        configure: if bind {
            vec![bind_output("genLevelCtrl", names)]
        } else {
            vec![]
        },
        ..Default::default()
    }
}

/// `m.commandsWindowCovering({commands, bind, endpointNames})`
pub fn commands_window_covering(
    commands: Vec<String>,
    bind: bool,
    endpoint_names: Option<Vec<String>>,
) -> Extend {
    let names = endpoint_names.as_deref();
    let expose = Expose::enumeration("action", access::STATE, action_values(&commands, names))
        .with_description("Triggered action (e.g. a button click)")
        .with_category("diagnostic");
    let from_zigbee = vec![fz(
        "closuresWindowCovering",
        &["commandUpOpen", "commandDownClose", "commandStop"],
        vec![],
        Arc::new(|msg, meta| {
            if msg_processed(msg, meta) {
                return None;
            }
            let action = match msg.msg_type.as_str() {
                "commandUpOpen" => "open",
                "commandDownClose" => "close",
                _ => "stop",
            };
            // `action_group` needs the frame's group id, which messages do not carry yet
            Some(Payload::from_iter([(
                "action".to_string(),
                json!(meta.postfix(action, msg)),
            )]))
        }),
    )];
    Extend {
        exposes: vec![expose],
        from_zigbee,
        configure: if bind {
            vec![bind_output("closuresWindowCovering", names)]
        } else {
            vec![]
        },
        ..Default::default()
    }
}

fn bind_action(cluster: &str) -> Action {
    Action::Zcl(ZclAction::Bind {
        endpoint: None,
        cluster: cluster.into(),
    })
}

/// `m.electricityMeter(args)` arguments (cluster `both`, AC, single phase).
#[derive(Debug, Clone, Default)]
pub struct MeterArgs {
    pub produced_energy: bool,
    pub ac_frequency: bool,
    pub configure_reporting: bool,
    /// Exposes per endpoint (`endpointNames`); converters and configure cover every endpoint.
    pub endpoint_names: Option<Vec<String>>,
    /// Forced reportable changes (`{power: {change: 6}}`, ...) by property: used as they are,
    /// not scaled by divisor / multiplier.
    pub changes: Vec<(String, f64)>,
}

/// herdsman `m.electricityMeter()` (`genericMeter` with `cluster: "both"`): power / voltage /
/// current (+ AC frequency) from haElectricalMeasurement, energy (+ produced energy) from
/// seMetering. Configure reads each divisor / multiplier and scales the reportable change by it.
pub fn electricity_meter(args: MeterArgs) -> Extend {
    let diagnostic = json!({"entityCategory": "diagnostic"});
    let mut exposes = vec![presets::power().with_access(access::STATE_GET)];
    exposes.push(
        presets::voltage()
            .with_access(access::STATE_GET)
            .with_homeassistant(diagnostic.clone()),
    );
    if args.ac_frequency {
        exposes.push(
            presets::ac_frequency()
                .with_access(access::STATE_GET)
                .with_homeassistant(diagnostic),
        );
    }
    exposes.push(presets::current().with_access(access::STATE_GET));
    exposes.push(presets::energy().with_access(access::STATE_GET));
    if args.produced_energy {
        exposes.push(presets::produced_energy().with_access(access::STATE_GET));
    }
    if let Some(names) = &args.endpoint_names {
        exposes = exposes
            .into_iter()
            .flat_map(|e| names.iter().map(move |n| e.clone().with_endpoint(n)))
            .collect();
    }
    let getter = |key: &str, cluster: &'static str, attribute: &'static str| ToZigbee {
        endpoints: None,
        keys: vec![key.into()],
        options: vec![],
        set: None,
        get: Some(GetImpl::Native(Arc::new(move |_, _| {
            Ok(vec![read(cluster, &[attribute])])
        }))),
    };
    let to_zigbee = vec![
        getter("power", "haElectricalMeasurement", "activePower"),
        getter("voltage", "haElectricalMeasurement", "rmsVoltage"),
        getter("current", "haElectricalMeasurement", "rmsCurrent"),
        getter("energy", "seMetering", "currentSummDelivered"),
        getter("produced_energy", "seMetering", "currentSummReceived"),
        getter("ac_frequency", "haElectricalMeasurement", "acFrequency"),
        getter("power_factor", "haElectricalMeasurement", "powerFactor"),
    ];
    let mut configure = vec![];
    if args.configure_reporting {
        // (property, attribute, divisor, multiplier, change) in herdsman's configureLookup order
        let mut electrical = vec![
            (
                "power",
                "activePower",
                "acPowerDivisor",
                "acPowerMultiplier",
                5.0,
            ),
            (
                "current",
                "rmsCurrent",
                "acCurrentDivisor",
                "acCurrentMultiplier",
                0.05,
            ),
        ];
        if args.ac_frequency {
            electrical.push((
                "ac_frequency",
                "acFrequency",
                "acFrequencyDivisor",
                "acFrequencyMultiplier",
                1.0,
            ));
        }
        electrical.push((
            "voltage",
            "rmsVoltage",
            "acVoltageDivisor",
            "acVoltageMultiplier",
            5.0,
        ));
        let mut metering = vec![(
            "energy",
            "currentSummDelivered",
            "divisor",
            "multiplier",
            0.1,
        )];
        if args.produced_energy {
            metering.push((
                "produced_energy",
                "currentSummReceived",
                "divisor",
                "multiplier",
                0.1,
            ));
        }
        for (cluster, props) in [
            ("haElectricalMeasurement", electrical),
            ("seMetering", metering),
        ] {
            // every endpoint with the cluster (`getEndpointsWithCluster(device, cluster, "input")`)
            let mut actions = vec![];
            for (_, _, divisor, multiplier, _) in &props {
                actions.push(read(cluster, &[divisor, multiplier]));
            }
            actions.push(bind_action(cluster));
            for (property, attribute, divisor, multiplier, change) in &props {
                let forced = args
                    .changes
                    .iter()
                    .find(|(p, _)| p == property)
                    .map(|(_, c)| *c);
                let report = ZclAction::ConfigureReporting {
                    endpoint: None,
                    cluster: cluster.into(),
                    attribute: (*attribute).into(),
                    min: 10,
                    max: 65000,
                    change: number_json(forced.unwrap_or(*change)),
                };
                actions.push(match forced {
                    Some(_) => Action::Zcl(report),
                    None => Action::ScaledReporting {
                        divisor: (*divisor).into(),
                        multiplier: (*multiplier).into(),
                        action: Box::new(report),
                    },
                });
            }
            let attributes: Vec<&str> = props.iter().map(|p| p.1).collect();
            for chunk in attributes.chunks(4) {
                actions.push(Action::Optional(Box::new(read(cluster, chunk))));
            }
            configure.push(Action::ForEachEndpoint {
                endpoints: super::EndpointSelector::InputCluster(cluster.into()),
                actions,
            });
        }
    }
    Extend {
        exposes,
        from_zigbee: vec![fz_electrical_measurement(), fz_metering()],
        to_zigbee,
        configure,
        ..Default::default()
    }
}

pub fn identify(is_sleepy: bool) -> Extend {
    let description = if is_sleepy {
        "Initiate device identification. This device is asleep by default.You may need to wake it up first before sending the identify command."
    } else {
        "Initiate device identification"
    };
    let expose = Expose::enumeration("identify", access::SET, vec![json!("identify")])
        .with_description(description)
        .with_category("config");
    let timeout = Expose::numeric("identify_timeout", access::SET)
        .with_description("Sets the duration of the identification procedure in seconds (i.e., how long the device would flash).The value ranges from 1 to 30 seconds (default: 3).")
        .with_value_min(json!(1))
        .with_value_max(json!(30));
    let to_zigbee = vec![ToZigbee {
        endpoints: None,
        keys: vec!["identify".into()],
        options: vec![timeout],
        set: Some(SetImpl::Native(Arc::new(|_, _, meta| {
            let secs = meta
                .options
                .get("identify_timeout")
                .and_then(Json::as_f64)
                .unwrap_or(3.0) as u16;
            Ok(SetResult {
                actions: vec![command("genIdentify", 0x00, secs.to_le_bytes().to_vec())],
                state: Payload::new(),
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

/// Common arguments of `m.numeric()`, `m.binary()` and `m.enumLookup()`.
#[derive(Clone, Debug)]
pub struct AttributeArgs {
    pub name: String,
    pub cluster: String,
    pub attribute: String,
    pub description: String,
    pub access: i64,
    pub reporting: Option<ReportingConfig>,
    pub entity_category: Option<String>,
    pub label: Option<String>,
    pub manufacturer_code: Option<u16>,
}

impl AttributeArgs {
    fn decorate(&self, mut e: Expose) -> Expose {
        e = e.with_description(&self.description);
        if let Some(l) = &self.label {
            e = e.with_label(l);
        }
        if let Some(c) = &self.entity_category {
            e = e.with_category(c);
        }
        e
    }

    fn read(&self) -> Action {
        Action::Zcl(ZclAction::Read {
            endpoint: None,
            cluster: self.cluster.clone(),
            attributes: vec![self.attribute.clone()],
            manufacturer_code: self.manufacturer_code,
        })
    }

    fn write(&self, value: Json) -> Action {
        Action::Zcl(ZclAction::Write {
            endpoint: None,
            cluster: self.cluster.clone(),
            attributes: vec![(self.attribute.clone(), None, value)],
            manufacturer_code: self.manufacturer_code,
            disable_response: false,
        })
    }

    /// `setupConfigureForReporting`: bind + configure reporting when a reporting config is
    /// given, read when the expose is gettable (read failures are ignored).
    fn configure(&self) -> Vec<Action> {
        let mut v = vec![];
        if let Some(cfg) = self.reporting {
            v.push(Action::Zcl(ZclAction::Bind {
                endpoint: None,
                cluster: self.cluster.clone(),
            }));
            v.push(Action::Zcl(ZclAction::ConfigureReporting {
                endpoint: None,
                cluster: self.cluster.clone(),
                attribute: self.attribute.clone(),
                min: cfg.min,
                max: cfg.max,
                change: json!(cfg.change),
            }));
        }
        if self.access & access::GET != 0 {
            v.push(Action::Optional(Box::new(self.read())));
        }
        v
    }

    fn get(&self) -> Option<GetImpl> {
        let read = self.read();
        (self.access & access::GET != 0)
            .then(|| GetImpl::Native(Arc::new(move |_, _| Ok(vec![read.clone()]))))
    }
}

/// Numeric specifics of `m.numeric()`.
#[derive(Clone, Debug, Default)]
pub struct NumericArgs {
    pub unit: Option<String>,
    pub value_min: Option<Json>,
    pub value_max: Option<Json>,
    pub value_step: Option<Json>,
    pub scale: Option<f64>,
    pub precision: Option<u32>,
}

/// `m.numeric()`
pub fn numeric(a: AttributeArgs, n: NumericArgs) -> Extend {
    let mut e = a.decorate(Expose::numeric(&a.name, a.access));
    if let Some(u) = &n.unit {
        e = e.with_unit(u);
    }
    if let Some(v) = &n.value_min {
        e = e.with_value_min(v.clone());
    }
    if let Some(v) = &n.value_max {
        e = e.with_value_max(v.clone());
    }
    if let Some(v) = &n.value_step {
        e = e.with_value_step(v.clone());
    }
    let (name, attribute, scale, precision) =
        (a.name.clone(), a.attribute.clone(), n.scale, n.precision);
    let from_zigbee = vec![fz(
        &a.cluster,
        &REPORT,
        vec![],
        Arc::new(move |msg, _| {
            let mut v = num(&msg.data, &attribute)?;
            if let Some(s) = scale {
                v /= s;
            }
            if let Some(p) = precision {
                v = super::precision_round(v, p);
            }
            Some(Payload::from_iter([(name.clone(), number_json(v))]))
        }),
    )];
    let set = (a.access & access::SET != 0).then(|| {
        let a = a.clone();
        SetImpl::Native(Arc::new(move |key, value, _| {
            let v = value
                .as_f64()
                .ok_or_else(|| anyhow::anyhow!("'{key}' must be a number, got {value}"))?;
            let mut payload = scale.map_or(v, |s| (v * s).round());
            if let Some(p) = precision {
                payload = super::precision_round(payload, p);
            }
            Ok(SetResult {
                actions: vec![a.write(number_json(payload))],
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        })) as SetImpl
    });
    let to_zigbee = vec![ToZigbee {
        endpoints: None,
        keys: vec![a.name.clone()],
        options: vec![],
        set,
        get: a.get(),
    }];
    Extend {
        exposes: vec![e],
        from_zigbee,
        to_zigbee,
        configure: a.configure(),
        ..Default::default()
    }
}

/// `m.binary()`: `value_on` / `value_off` are `(state value, attribute value)`.
pub fn binary(a: AttributeArgs, value_on: (Json, Json), value_off: (Json, Json)) -> Extend {
    let e = a.decorate(Expose::binary(
        &a.name,
        a.access,
        value_on.0.clone(),
        value_off.0.clone(),
    ));
    let (name, attribute) = (a.name.clone(), a.attribute.clone());
    let (on, off) = (value_on.clone(), value_off.clone());
    let from_zigbee = vec![fz(
        &a.cluster,
        &REPORT,
        vec![],
        Arc::new(move |msg, _| {
            let v = msg.data.get(&attribute)?;
            let state = if json_eq(v, &on.1) {
                on.0.clone()
            } else {
                off.0.clone()
            };
            Some(Payload::from_iter([(name.clone(), state)]))
        }),
    )];
    let set = (a.access & access::SET != 0).then(|| {
        let a = a.clone();
        SetImpl::Native(Arc::new(move |key, value, _| {
            let payload = if json_eq(value, &value_on.0) {
                value_on.1.clone()
            } else {
                value_off.1.clone()
            };
            Ok(SetResult {
                actions: vec![a.write(payload)],
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        })) as SetImpl
    });
    let to_zigbee = vec![ToZigbee {
        endpoints: None,
        keys: vec![a.name.clone()],
        options: vec![],
        set,
        get: a.get(),
    }];
    Extend {
        exposes: vec![e],
        from_zigbee,
        to_zigbee,
        configure: a.configure(),
        ..Default::default()
    }
}

/// JavaScript `===` for JSON numbers / strings / booleans (`1 === 1.0`).
fn json_eq(a: &Json, b: &Json) -> bool {
    match (a.as_f64(), b.as_f64()) {
        (Some(x), Some(y)) => x == y,
        _ => a == b,
    }
}

/// `m.enumLookup()`
pub fn enum_lookup(a: AttributeArgs, lookup_table: Vec<(String, Json)>) -> Extend {
    let values = lookup_table.iter().map(|(k, _)| json!(k)).collect();
    let e = a.decorate(Expose::enumeration(&a.name, a.access, values));
    let (name, attribute, table_fz) = (a.name.clone(), a.attribute.clone(), lookup_table.clone());
    let from_zigbee = vec![fz(
        &a.cluster,
        &REPORT,
        vec![],
        Arc::new(move |msg, _| {
            let v = msg.data.get(&attribute)?;
            match table_fz.iter().find(|(_, tv)| json_eq(tv, v)) {
                Some((k, _)) => Some(Payload::from_iter([(name.clone(), json!(k))])),
                None => {
                    tracing::debug!("{name}: unexpected value {v}");
                    None
                }
            }
        }),
    )];
    let set = (a.access & access::SET != 0).then(|| {
        let a = a.clone();
        SetImpl::Native(Arc::new(move |key, value, _| {
            let payload = lookup(value, &lookup_table)?.clone();
            Ok(SetResult {
                actions: vec![a.write(payload)],
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        })) as SetImpl
    });
    let to_zigbee = vec![ToZigbee {
        endpoints: None,
        keys: vec![a.name.clone()],
        options: vec![],
        set,
        get: a.get(),
    }];
    Extend {
        exposes: vec![e],
        from_zigbee,
        to_zigbee,
        configure: a.configure(),
        ..Default::default()
    }
}

fn measurement(
    name: &str,
    cluster: &str,
    unit: &str,
    description: &str,
    reporting: Option<ReportingConfig>,
) -> Extend {
    numeric(
        AttributeArgs {
            name: name.into(),
            cluster: cluster.into(),
            attribute: "measuredValue".into(),
            description: description.into(),
            access: access::STATE_GET,
            reporting,
            entity_category: None,
            label: None,
            manufacturer_code: None,
        },
        NumericArgs {
            unit: Some(unit.into()),
            scale: Some(100.0),
            ..Default::default()
        },
    )
}

/// `m.temperature()`
pub fn temperature(reporting: Option<ReportingConfig>) -> Extend {
    measurement(
        "temperature",
        "msTemperatureMeasurement",
        "°C",
        "Measured temperature value",
        reporting,
    )
}

/// `m.humidity()`
pub fn humidity(reporting: Option<ReportingConfig>) -> Extend {
    measurement(
        "humidity",
        "msRelativeHumidity",
        "%",
        "Measured relative humidity",
        reporting,
    )
}

/// Default reporting of `m.temperature()` / `m.humidity()`: 10 s, 1 h, 100.
pub const MEASUREMENT_REPORTING: ReportingConfig = ReportingConfig {
    min: 10,
    max: 3600,
    change: 100,
};

// --- Tuya (herdsman-converters lib/tuya.ts) ------------------------------------------------

pub mod tuya {
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicU16, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    use anyhow::{Result, bail};
    use serde_json::{Value as Json, json};

    use super::read;
    use crate::devices::exposes::{Expose, access, presets};
    use crate::devices::{
        Action, CustomAttribute, CustomCluster, Extend, Meta, Poll, Responder, ZclAction,
        ZclMessage,
    };
    use crate::protocol::zcl::dt;

    pub const CLUSTER: &str = "manuSpecificTuya";
    const DATA_REQUEST: u8 = 0x00;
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
        if time_start != "off" && (msg.msg_type == "commandMcuSyncTime" || force) {
            if let Some(m) = next_update {
                m.lock()
                    .expect("poisoned")
                    .insert(ieee.clone(), Instant::now() + Duration::from_secs(3600));
            }
            return vec![sync_time(time_start)];
        }
        if msg.msg_type == "commandMcuGatewayConnectionStatus" {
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

    /// `tuya.modernExtend.tuyaBase()` (non-datapoint devices): time sync / gateway status replies,
    /// `time_start` option, Tuya cluster attributes and the "magic packet" read on configure.
    pub fn base(time_start: &str, force_time_updates: bool) -> Extend {
        let default = time_start.to_string();
        let next_update = force_time_updates.then(|| Arc::new(Mutex::new(HashMap::new())));
        let types = [
            "commandMcuSyncTime",
            "commandMcuGatewayConnectionStatus",
            "commandDataResponse",
            "commandDataReport",
            "commandDataReportAlt",
            "commandActiveStatusReport",
            "commandActiveStatusReportAlt",
        ];
        Extend {
            options: vec![time_start_option(time_start)],
            responders: vec![Responder {
                cluster: CLUSTER.into(),
                types: types.map(String::from).to_vec(),
                respond: Arc::new(move |msg, meta| {
                    respond(&default, next_update.as_deref(), msg, meta)
                }),
            }],
            // configureMagicPacket (unsupported attributes are ignored)
            configure: vec![Action::Optional(Box::new(read(
                "genBasic",
                &[
                    "manufacturerName",
                    "zclVersion",
                    "appVersion",
                    "modelId",
                    "powerSource",
                    "65534",
                ],
            )))],
            custom_clusters: vec![gen_on_off_cluster()],
            ..Default::default()
        }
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

    // --- datapoints (lib/legacy.ts) ----------------------------------------------------------

    /// Parses the payload of `dataResponse` / `dataReport`: `seq` (uint16) + datapoints
    /// (`dp`, `datatype`, uint16 big endian length, data), like herdsman's
    /// `LIST_TUYA_DATAPOINT_VALUES`.
    pub fn parse_datapoints(payload: &[u8]) -> serde_json::Map<String, Json> {
        let mut data = serde_json::Map::new();
        let seq = payload
            .get(..2)
            .map_or(0, |b| u16::from_le_bytes([b[0], b[1]]));
        let mut values = vec![];
        let mut rest = payload.get(2..).unwrap_or_default();
        while rest.len() >= 4 {
            let len = usize::from(u16::from_be_bytes([rest[2], rest[3]]));
            let Some(bytes) = rest.get(4..4 + len) else {
                break;
            };
            values.push(json!({"dp": rest[0], "datatype": rest[1], "data": bytes}));
            rest = &rest[4 + len..];
        }
        data.insert("seq".into(), json!(seq));
        data.insert("dpValues".into(), Json::Array(values));
        data
    }

    /// `getDataValue`
    pub fn data_value(dp_value: &Json) -> Json {
        let bytes: Vec<u8> = dp_value["data"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|b| b.as_u64())
                    .map(|b| b as u8)
                    .collect()
            })
            .unwrap_or_default();
        let number = || bytes.iter().fold(0u64, |acc, b| (acc << 8) | u64::from(*b));
        match dp_value["datatype"].as_u64().map(|t| t as u8) {
            Some(dp_type::RAW) => json!(bytes),
            Some(dp_type::BOOL) => json!(bytes.first() == Some(&1)),
            Some(dp_type::VALUE | dp_type::BITMAP) => {
                // JavaScript `value << 8` works on 32 bit signed integers
                json!(number() as u32 as i32)
            }
            Some(dp_type::STRING) => {
                json!(bytes.iter().map(|b| char::from(*b)).collect::<String>())
            }
            Some(dp_type::ENUM) => json!(bytes.first().copied().unwrap_or_default()),
            _ => Json::Null,
        }
    }

    static SEQ: AtomicU16 = AtomicU16::new(0);

    /// `sendDataPoints`: a `dataRequest` with one datapoint (`disableDefaultResponse`).
    pub fn data_request(dp: u8, datatype: u8, data: &[u8]) -> Action {
        let seq = SEQ
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |s| {
                Some((s + 1) % 0xffff)
            })
            .unwrap_or_default();
        let mut payload = seq.to_le_bytes().to_vec();
        payload.extend_from_slice(&[dp, datatype]);
        payload.extend_from_slice(&(data.len() as u16).to_be_bytes());
        payload.extend_from_slice(data);
        command(DATA_REQUEST, payload, true)
    }

    /// `sendDataPointBool` / `sendDataPointValue` / `sendDataPointEnum` / string
    pub fn send_datapoint(dp: u8, datatype: u8, value: &Json) -> Result<Action> {
        let data = match datatype {
            dp_type::BOOL => vec![u8::from(
                value
                    .as_bool()
                    .unwrap_or_else(|| value.as_f64().is_some_and(|v| v != 0.0)),
            )],
            dp_type::VALUE => {
                let Some(v) = value.as_f64() else {
                    bail!("datapoint {dp}: value must be a number, got {value}")
                };
                (v as i64 as u32).to_be_bytes().to_vec()
            }
            dp_type::ENUM => vec![
                value
                    .as_u64()
                    .ok_or_else(|| anyhow::anyhow!("datapoint {dp}: enum must be a number"))?
                    as u8,
            ],
            dp_type::STRING => value.as_str().unwrap_or_default().bytes().collect(),
            dp_type::RAW | dp_type::BITMAP => value
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|b| b.as_u64())
                        .map(|b| b as u8)
                        .collect()
                })
                .ok_or_else(|| {
                    anyhow::anyhow!("datapoint {dp}: raw data must be an array of bytes")
                })?,
            other => bail!("datapoint {dp}: unknown datatype {other}"),
        };
        Ok(data_request(dp, datatype, &data))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn datapoints_roundtrip() {
            // seq 0x0102, dp 104 value 600, dp 102 string "12:00:00"
            let mut p = vec![0x02, 0x01, 104, 2, 0, 4, 0, 0, 0x02, 0x58, 102, 3, 0, 8];
            p.extend_from_slice(b"12:00:00");
            let d = parse_datapoints(&p);
            assert_eq!(d["seq"], 0x0102);
            let dps = d["dpValues"].as_array().unwrap();
            assert_eq!(data_value(&dps[0]), json!(600));
            assert_eq!(data_value(&dps[1]), json!("12:00:00"));
            let Action::Zcl(ZclAction::Command {
                command,
                payload,
                disable_response,
                ..
            }) = send_datapoint(104, dp_type::VALUE, &json!(600)).unwrap()
            else {
                panic!()
            };
            assert_eq!((command, disable_response), (0, true));
            assert_eq!(payload[2..], [104, 2, 0, 4, 0, 0, 0x02, 0x58]);
        }
    }
}

// --- SONOFF (herdsman-converters devices/sonoff.ts `sonoffExtend`) ---------------------------

/// Shelly Gen4: custom clusters on endpoint 239 (profile 0xC001), Wi-Fi setup and RPC
/// (`shellyModernExtend` of zigbee-herdsman-converters' shelly.ts).
pub mod shelly {
    use std::sync::Arc;

    use serde_json::{Map, Value as Json, json};

    use anyhow::Result;

    use super::fz;
    use crate::devices::exposes::{Expose, access};
    use crate::devices::{
        Action, CustomAttribute, CustomCluster, Extend, FromZigbee, GetImpl, Meta, NativeExposes,
        Payload, SetImpl, SetResult, ToZigbee, ZclAction, ZclMessage,
    };
    use crate::protocol::zcl::dt;

    /// `ZSpec.CUSTOM_SHELLY_PROFILE_ID`
    pub const PROFILE: u16 = 0xc001;
    /// `SHELLY_ENDPOINT_ID`
    pub const ENDPOINT: u8 = 239;
    /// `Zcl.ManufacturerCode.SHELLY`
    pub const MANUFACTURER_CODE: u16 = 0x1490;
    pub const RPC_CLUSTER: &str = "shellyRPCCluster";
    pub const WIFI_CLUSTER: &str = "shellyWiFiSetupCluster";
    /// RPC messages are written in chunks of this many characters
    const RPC_CHUNK: usize = 40;

    fn cluster(id: u16, name: &str, attributes: &[(u16, &str, u8)]) -> CustomCluster {
        CustomCluster {
            id,
            name: name.into(),
            attributes: attributes
                .iter()
                .map(|(id, name, data_type)| CustomAttribute {
                    id: *id,
                    name: (*name).into(),
                    data_type: *data_type,
                    manufacturer_code: Some(MANUFACTURER_CODE),
                })
                .collect(),
        }
    }

    /// `shellyModernExtend.shellyCustomClusters()`
    pub fn custom_clusters() -> Extend {
        Extend {
            custom_clusters: vec![
                cluster(
                    0xfc01,
                    RPC_CLUSTER,
                    &[
                        (0x0000, "data", dt::CHAR_STR),
                        (0x0001, "txCtl", dt::UINT32),
                        (0x0002, "rxCtl", dt::UINT32),
                    ],
                ),
                cluster(
                    0xfc02,
                    WIFI_CLUSTER,
                    &[
                        (0x0000, "status", dt::CHAR_STR),
                        (0x0001, "ip", dt::CHAR_STR),
                        (0x0002, "actionCode", dt::UINT8),
                        (0x0003, "dhcp", dt::BOOL),
                        (0x0004, "enabled", dt::BOOL),
                        (0x0005, "ssid", dt::CHAR_STR),
                        (0x0006, "password", dt::CHAR_STR),
                        (0x0007, "staticIp", dt::CHAR_STR),
                        (0x0008, "netMask", dt::CHAR_STR),
                        (0x0009, "gateway", dt::CHAR_STR),
                        (0x000a, "nameServer", dt::CHAR_STR),
                    ],
                ),
            ],
            ..Default::default()
        }
    }

    /// An action on Shelly's endpoint with Shelly's profile (`SHELLY_OPTIONS`).
    fn shelly(action: ZclAction) -> Action {
        Action::WithProfile {
            profile: PROFILE,
            action: Box::new(action),
        }
    }

    fn write(cluster: &str, attributes: Vec<(&str, Json)>) -> Action {
        shelly(ZclAction::Write {
            endpoint: Some(ENDPOINT),
            cluster: cluster.into(),
            attributes: attributes
                .into_iter()
                .map(|(a, v)| (a.to_string(), None, v))
                .collect(),
            manufacturer_code: None,
            disable_response: false,
        })
    }

    fn read(cluster: &str, attributes: &[&str]) -> Action {
        shelly(ZclAction::Read {
            endpoint: Some(ENDPOINT),
            cluster: cluster.into(),
            attributes: attributes.iter().map(|a| (*a).to_string()).collect(),
            manufacturer_code: None,
        })
    }

    /// `shellyRpcSend`: a JSON-RPC call written to the RPC cluster (`txCtl` = length, then
    /// `data` in 40 character chunks). The firmware cannot answer over Zigbee, so it is send only.
    pub fn rpc_send(method: &str, params: &Json) -> Vec<Action> {
        let mut command = Map::new();
        command.insert("id".into(), json!(1));
        command.insert("method".into(), json!(method));
        if !params.is_null() {
            command.insert("params".into(), params.clone());
        }
        let message = Json::Object(command).to_string();
        // JavaScript string length / substring work on UTF-16 code units
        let units: Vec<u16> = message.encode_utf16().collect();
        let mut actions = vec![write(RPC_CLUSTER, vec![("txCtl", json!(units.len()))])];
        for chunk in units.chunks(RPC_CHUNK) {
            actions.push(write(
                RPC_CLUSTER,
                vec![("data", json!(String::from_utf16_lossy(chunk)))],
            ));
        }
        actions
    }

    /// The Wi-Fi state read through the setup cluster (`refresh` without RPC reads): failures
    /// leave the previous state unchanged.
    fn refresh() -> Vec<Action> {
        [
            write(WIFI_CLUSTER, vec![("actionCode", json!(0))]),
            read(WIFI_CLUSTER, &["status", "ip", "enabled", "dhcp", "ssid"]),
            read(WIFI_CLUSTER, &["staticIp", "netMask"]),
            read(WIFI_CLUSTER, &["gateway", "nameServer"]),
        ]
        .into_iter()
        .map(|a| Action::Optional(Box::new(a)))
        .collect()
    }

    fn truthy(v: &Json) -> bool {
        v.as_bool().unwrap_or_else(|| v.as_f64() == Some(1.0))
    }

    /// `shellyModernExtend.shellyWiFiSetup()`
    pub fn wifi_setup() -> Extend {
        let exposes = vec![
            Expose::text("wifi_status", access::STATE_GET)
                .with_label("Wi-Fi status")
                .with_description("Current connection status")
                .with_category("diagnostic"),
            Expose::text("ip_address", access::STATE_GET)
                .with_label("IP address")
                .with_description("IP address currently assigned to the device")
                .with_category("diagnostic"),
            Expose::binary("dhcp_enabled", access::STATE_GET, json!(true), json!(false))
                .with_label("DHCP enabled")
                .with_description(
                    "Indicates whether DHCP is used to automatically assign network settings",
                )
                .with_category("diagnostic"),
            Expose::composite("wifi_config", "wifi_config", access::ALL)
                .with_feature(
                    Expose::binary("enabled", access::STATE_SET, json!(true), json!(false))
                        .with_label("Wi-Fi enabled")
                        .with_description("Enable/disable Wi-Fi connectivity"),
                )
                .with_feature(
                    Expose::text("ssid", access::STATE_SET)
                        .with_label("Network")
                        .with_description("Name (SSID) of the Wi-Fi network to connect to"),
                )
                .with_feature(
                    Expose::text("password", access::SET)
                        .with_label("Password")
                        .with_description("Password for the selected Wi-Fi network"),
                )
                .with_feature(
                    Expose::text("static_ip", access::STATE_SET)
                        .with_label("IPv4 address")
                        .with_description(
                            "Manually assigned IP address (used when DHCP is disabled)",
                        ),
                )
                .with_feature(
                    Expose::text("net_mask", access::STATE_SET)
                        .with_label("Network mask")
                        .with_description("Subnet mask for the static IP configuration"),
                )
                .with_feature(
                    Expose::text("gateway", access::STATE_SET)
                        .with_label("Gateway")
                        .with_description("Default gateway address for static IP configuration"),
                )
                .with_feature(
                    Expose::text("name_server", access::STATE_SET)
                        .with_label("DNS")
                        .with_description("Name server address for static IP configuration"),
                )
                .with_label("Wi-Fi Configuration")
                .with_category("config"),
        ];
        let from_zigbee = vec![fz(
            WIFI_CLUSTER,
            &["attributeReport", "readResponse"],
            vec![],
            Arc::new(|msg, meta| {
                let d = &msg.data;
                let mut state = Payload::new();
                let mut wifi = Map::new();
                if let Some(v) = d.get("status") {
                    state.insert("wifi_status".into(), v.clone());
                }
                if let Some(v) = d.get("ip") {
                    state.insert("ip_address".into(), v.clone());
                }
                if let Some(v) = d.get("dhcp") {
                    state.insert("dhcp_enabled".into(), json!(truthy(v)));
                }
                if let Some(v) = d.get("enabled") {
                    wifi.insert("enabled".into(), json!(truthy(v)));
                }
                if let Some(reported) = d
                    .get("ssid")
                    .and_then(Json::as_str)
                    .filter(|s| !s.is_empty())
                {
                    // the setup cluster may report a shortened SSID: complete it from the option
                    // or the SSID known before (herdsman caches it in the device meta)
                    let known = meta
                        .options
                        .get("shelly_wifi_ssid")
                        .and_then(Json::as_str)
                        .filter(|s| !s.is_empty())
                        .or_else(|| {
                            meta.state
                                .get("wifi_config")
                                .and_then(|w| w.get("ssid"))
                                .and_then(Json::as_str)
                        });
                    let ssid = match known {
                        Some(k) if k.starts_with(reported) => k,
                        _ => reported,
                    };
                    wifi.insert("ssid".into(), json!(ssid));
                }
                for (attr, key) in [
                    ("staticIp", "static_ip"),
                    ("netMask", "net_mask"),
                    ("gateway", "gateway"),
                    ("nameServer", "name_server"),
                ] {
                    if let Some(v) = d.get(attr) {
                        // an empty value clears the setting (herdsman drops it as undefined)
                        let v = if v.as_str() == Some("") {
                            Json::Null
                        } else {
                            v.clone()
                        };
                        wifi.insert(key.into(), v);
                    }
                }
                if !wifi.is_empty() {
                    state.insert("wifi_config".into(), Json::Object(wifi));
                }
                Some(state)
            }),
        )];
        let get = || GetImpl::Native(Arc::new(|_, _| Ok(refresh())));
        let to_zigbee = vec![
            ToZigbee {
                endpoints: None,
                keys: vec![
                    "wifi_status".into(),
                    "ip_address".into(),
                    "dhcp_enabled".into(),
                ],
                options: vec![],
                set: None,
                get: Some(get()),
            },
            ToZigbee {
                endpoints: None,
                keys: vec!["wifi_config".into()],
                options: vec![],
                set: Some(SetImpl::Native(Arc::new(|_, value, _| Ok(set_wifi(value))))),
                get: Some(get()),
            },
        ];
        let options = vec![
            Expose::text("shelly_wifi_ssid", access::SET).with_description(
                "Full Wi-Fi SSID to use when the Shelly Wi-Fi setup cluster reports a shortened network name",
            ),
        ];
        Extend {
            exposes,
            from_zigbee,
            to_zigbee,
            configure: refresh(),
            options,
            ..Default::default()
        }
    }

    /// `wifi_config` convertSet: stage only the fields given (ssid / password never empty),
    /// write them in herdsman's groups, then apply with `actionCode` 1.
    fn set_wifi(value: &Json) -> SetResult {
        let text = |k: &str| value.get(k).and_then(Json::as_str);
        let mut staged: Vec<(&str, &str, Json)> = vec![];
        if let Some(b) = value.get("enabled").and_then(Json::as_bool) {
            staged.push(("enabled", "enabled", json!(b)));
        }
        if let Some(s) = text("ssid").filter(|s| !s.is_empty()) {
            staged.push(("ssid", "ssid", json!(s)));
        }
        if let Some(s) = text("password").filter(|s| !s.is_empty()) {
            staged.push(("password", "password", json!(s)));
        }
        for (key, attr) in [
            ("static_ip", "staticIp"),
            ("net_mask", "netMask"),
            ("gateway", "gateway"),
            ("name_server", "nameServer"),
        ] {
            if let Some(s) = text(key) {
                staged.push((attr, key, json!(s)));
            }
        }
        if staged.is_empty() {
            return SetResult {
                actions: vec![],
                state: Payload::new(),
            };
        }
        let groups: [&[&str]; 4] = [
            &["enabled", "ssid"],
            &["password"],
            &["staticIp", "netMask"],
            &["gateway", "nameServer"],
        ];
        let mut actions = vec![];
        for group in groups {
            let attrs: Vec<(&str, Json)> = group
                .iter()
                .filter_map(|a| {
                    staged
                        .iter()
                        .find(|s| s.0 == *a)
                        .map(|s| (s.0, s.2.clone()))
                })
                .collect();
            if !attrs.is_empty() {
                actions.push(write(WIFI_CLUSTER, attrs));
            }
        }
        actions.push(write(WIFI_CLUSTER, vec![("actionCode", json!(1))]));
        // optimistic state: what was written, the password stays write only
        let written: Map<String, Json> = staged
            .iter()
            .filter(|s| s.0 != "password")
            .map(|s| (s.1.to_string(), s.2.clone()))
            .collect();
        SetResult {
            actions,
            state: Payload::from_iter([("wifi_config".to_string(), Json::Object(written))]),
        }
    }

    // --- switch inputs and RPC settings (Gen4 switches, i4, Power strip) ------------------------

    const WRITE_ONLY: &str =
        "The device cannot report this back over Zigbee, so it shows what was last set from here";

    /// `shellyInputNumber`: the input (`swN` -> N) a message came from, from the endpoint names.
    fn input_number(msg: &ZclMessage, meta: &Meta) -> Option<u32> {
        meta.endpoints
            .resolve(Some(meta.device))
            .into_iter()
            .find_map(|(name, id)| {
                let n = name.strip_prefix("sw")?;
                if id != msg.endpoint || n.is_empty() || !n.bytes().all(|b| b.is_ascii_digit()) {
                    return None;
                }
                n.parse().ok()
            })
    }

    fn action(value: String) -> Payload {
        Payload::from_iter([("action".to_string(), json!(value))])
    }

    /// `fzLocal.switch_inputs_events` (`only_first`: `one_switch_input_events`)
    pub fn fz_switch_inputs_events(only_first: bool) -> FromZigbee {
        fz(
            "genOnOff",
            &["commandOn", "commandOff", "commandToggle"],
            vec![],
            Arc::new(move |msg, meta| {
                if super::msg_processed(msg, meta) {
                    return None;
                }
                let input = input_number(msg, meta)?;
                if only_first && input != 1 {
                    return None;
                }
                let event = match msg.msg_type.as_str() {
                    "commandOn" => "on",
                    "commandOff" => "off",
                    _ => "toggle",
                };
                Some(action(format!("input_{input}_{event}")))
            }),
        )
    }

    /// `fzLocal.switch_inputs_scene_events` (`only_first`: `one_switch_input_scene_events`)
    pub fn fz_switch_inputs_scene_events(only_first: bool) -> FromZigbee {
        fz(
            "genScenes",
            &["commandRecall"],
            vec![],
            Arc::new(move |msg, meta| {
                if super::msg_processed(msg, meta) {
                    return None;
                }
                let input = input_number(msg, meta)?;
                if only_first && input != 1 {
                    return None;
                }
                let event = match msg.data.get("sceneid")?.as_u64()? {
                    1 => "single",
                    2 => "double",
                    3 => "triple",
                    4 | 11 => "hold",
                    5 => "toggle",
                    _ => return None,
                };
                Some(action(format!("input_{input}_{event}")))
            }),
        )
    }

    /// `fzLocal.switch_input_type`
    pub fn fz_switch_input_type() -> FromZigbee {
        fz(
            "genOnOffSwitchCfg",
            &super::REPORT,
            vec![],
            Arc::new(|msg, meta| {
                let t = match msg.data.get("switchType")?.as_u64()? {
                    0 => "toggle",
                    1 => "momentary",
                    _ => return None,
                };
                Some(Payload::from_iter([(
                    meta.postfix("switch_type", msg),
                    json!(t),
                )]))
            }),
        )
    }

    /// `fzLocal.momentary_toggle_binding`
    pub fn fz_momentary_toggle_binding() -> FromZigbee {
        fz(
            "genOnOffSwitchCfg",
            &super::REPORT,
            vec![],
            Arc::new(|msg, meta| {
                let actions = msg.data.get("switchActions")?;
                let v = if actions.as_f64() == Some(2.0) {
                    "ON"
                } else {
                    "OFF"
                };
                Some(Payload::from_iter([(
                    meta.postfix("momentary_toggle_binding", msg),
                    json!(v),
                )]))
            }),
        )
    }

    fn require_rpc_endpoint(meta: &Meta) -> Result<()> {
        if !meta.device.ep_list.contains(&ENDPOINT) {
            anyhow::bail!("Shelly RPC endpoint {ENDPOINT} not found");
        }
        Ok(())
    }

    /// `tzLocal.switch_input_type`: the firmware has `switchType` read only, so the input type
    /// is set with `Input.SetConfig` over RPC (input `swN` is RPC id N - 1).
    pub fn tz_switch_input_type() -> ToZigbee {
        ToZigbee {
            keys: vec!["switch_type".into()],
            set: Some(SetImpl::Native(Arc::new(|key, value, meta| {
                let table = [
                    ("toggle".to_string(), json!("switch")),
                    ("momentary".to_string(), json!("button")),
                ];
                let shelly_type = super::lookup(value, &table)?.clone();
                require_rpc_endpoint(meta)?;
                // Number(meta.endpoint_name?.replace("sw", "") ?? "1") - 1
                let id = meta
                    .endpoint_name
                    .map_or("1".to_string(), |n| n.replacen("sw", "", 1))
                    .parse::<f64>()
                    .map_or(Json::Null, |n| super::number_json(n - 1.0));
                Ok(SetResult {
                    actions: rpc_send(
                        "Input.SetConfig",
                        &json!({"id": id, "config": {"type": shelly_type}}),
                    ),
                    state: Payload::from_iter([(key.to_string(), value.clone())]),
                })
            }))),
            get: Some(GetImpl::Native(Arc::new(|_, _| {
                Ok(vec![super::read("genOnOffSwitchCfg", &["switchType"])])
            }))),
            ..Default::default()
        }
    }

    /// `tzLocal.momentary_toggle_binding`: needs the input in momentary mode (read first).
    pub fn tz_momentary_toggle_binding() -> ToZigbee {
        ToZigbee {
            keys: vec!["momentary_toggle_binding".into()],
            set: Some(SetImpl::Native(Arc::new(|key, value, _| {
                let on = match value.as_str() {
                    Some("ON") => true,
                    Some("OFF") => false,
                    _ => anyhow::bail!("'{value}' not allowed, expected one of: ON, OFF"),
                };
                let read = ZclAction::Read {
                    endpoint: None,
                    cluster: "genOnOffSwitchCfg".into(),
                    attributes: vec!["switchType".into()],
                    manufacturer_code: None,
                };
                Ok(SetResult {
                    actions: vec![
                        Action::ExpectRead {
                            action: Box::new(read),
                            attribute: "switchType".into(),
                            value: json!(1),
                            error: "Momentary toggle binding requires the input to use the momentary switch type".into(),
                        },
                        super::write(
                            "genOnOffSwitchCfg",
                            "switchActions",
                            json!(if on { 2 } else { 0 }),
                        ),
                    ],
                    state: Payload::from_iter([(key.to_string(), value.clone())]),
                })
            }))),
            get: Some(GetImpl::Native(Arc::new(|_, _| {
                Ok(vec![super::read("genOnOffSwitchCfg", &["switchActions"])])
            }))),
            ..Default::default()
        }
    }

    /// The `switch_mode` exposes of the input mode features: one per input endpoint the device
    /// has, only on a real device with the RPC endpoint.
    fn switch_mode_exposes(
        endpoints: Vec<(&'static str, u8)>,
        values: &'static [&'static str],
    ) -> NativeExposes {
        Arc::new(move |device| {
            let Some(d) = device.filter(|d| d.ep_list.contains(&ENDPOINT)) else {
                return vec![];
            };
            endpoints
                .iter()
                .filter(|(_, ep)| d.ep_list.contains(ep))
                .map(|(name, _)| {
                    Expose::enumeration(
                        "switch_mode",
                        access::STATE_SET,
                        values.iter().map(|v| json!(v)).collect(),
                    )
                    .with_description(&format!("Switch input mode. {WRITE_ONLY}"))
                    .with_category("config")
                    .with_endpoint(name)
                })
                .collect()
        })
    }

    /// `tz` of `switch_mode`: `Switch.SetConfig` with `in_mode` for the RPC switch `id(meta)`.
    fn tz_switch_mode(id: fn(&Meta) -> i64) -> ToZigbee {
        ToZigbee {
            keys: vec!["switch_mode".into()],
            set: Some(SetImpl::Native(Arc::new(move |key, value, meta| {
                require_rpc_endpoint(meta)?;
                Ok(SetResult {
                    actions: rpc_send(
                        "Switch.SetConfig",
                        &json!({"id": id(meta), "config": {"in_mode": value}}),
                    ),
                    state: Payload::from_iter([(key.to_string(), value.clone())]),
                })
            }))),
            ..Default::default()
        }
    }

    fn percentage(name: &str, label: &str) -> Expose {
        Expose::numeric(name, access::STATE_SET)
            .with_value_min(json!(0))
            .with_value_max(json!(100))
            .with_value_step(json!(1))
            .with_label(label)
            .with_unit("%")
    }

    /// An RPC setting without optimistic state (`POWERSTRIP_UI.SetConfig`).
    fn tz_rpc(key: &str, params: fn(&Json) -> Result<Json>) -> ToZigbee {
        ToZigbee {
            keys: vec![key.into()],
            set: Some(SetImpl::Native(Arc::new(move |_, value, _| {
                Ok(SetResult {
                    actions: rpc_send("POWERSTRIP_UI.SetConfig", &params(value)?),
                    state: Payload::new(),
                })
            }))),
            ..Default::default()
        }
    }

    fn object(value: &Json) -> Result<&Map<String, Json>> {
        value
            .as_object()
            .ok_or_else(|| anyhow::anyhow!("Value '{value}' is not an object"))
    }

    /// `value.<key> ?? 0`
    fn or_zero(v: &Map<String, Json>, key: &str) -> Json {
        v.get(key)
            .filter(|v| !v.is_null())
            .cloned()
            .unwrap_or(json!(0))
    }

    /// An object from `(key, value)` pairs; absent values are left out (`JSON.stringify` drops
    /// `undefined`).
    fn defined(pairs: &[(&str, Option<&Json>)]) -> Json {
        Json::Object(
            pairs
                .iter()
                .filter_map(|(k, v)| v.map(|v| ((*k).to_string(), v.clone())))
                .collect(),
        )
    }

    fn validate_time(value: Option<&Json>) -> Result<()> {
        let s = value.and_then(Json::as_str).unwrap_or_default();
        let b = s.as_bytes();
        let ok = b.len() == 5
            && b[2] == b':'
            && matches!(
                (b[0], b[1]),
                (b'0' | b'1', b'0'..=b'9') | (b'2', b'0'..=b'3')
            )
            && matches!((b[3], b[4]), (b'0'..=b'5', b'0'..=b'9'));
        if !ok {
            let shown = value.map_or("undefined".to_string(), |v| {
                v.as_str().map_or_else(|| v.to_string(), String::from)
            });
            anyhow::bail!("Invalid time \"{shown}\"");
        }
        Ok(())
    }

    /// The `PowerstripUI` feature: LED rings and socket buttons, written over RPC.
    fn powerstrip_ui(exposes: &mut Vec<Expose>, to_zigbee: &mut Vec<ToZigbee>) {
        exposes.push(
            Expose::enumeration(
                "led_mode",
                access::STATE_SET,
                vec![json!("off"), json!("switch"), json!("power")],
            )
            .with_label("LED Mode")
            .with_description(&format!(
                "Controls the behaviour of the LED rings around the sockets. {WRITE_ONLY}"
            ))
            .with_category("config"),
        );
        let mut colors = Expose::composite("led_colors", "led_colors", access::STATE_SET);
        for (name, label) in [
            ("on_r", "Red (on)"),
            ("on_g", "Green (on)"),
            ("on_b", "Blue (on)"),
            ("on_brightness", "Brightness (on)"),
            ("off_r", "Red (off)"),
            ("off_g", "Green (off)"),
            ("off_b", "Blue (off)"),
            ("off_brightness", "Brightness (off)"),
        ] {
            colors = colors.with_feature(percentage(name, label));
        }
        exposes.push(
            colors
                .with_label("LED colors in 'switch' mode")
                .with_description(&format!(
                    "Colors of the LED rings while the LED mode is 'switch'. {WRITE_ONLY}"
                ))
                .with_category("config"),
        );
        exposes.push(
            percentage("led_power_brightness", "LED brightness in 'power' mode")
                .with_description(&format!(
                    "Brightness of the LED rings while the LED mode is 'power'. {WRITE_ONLY}"
                ))
                .with_category("config"),
        );
        exposes.push(
            Expose::composite("led_night_mode", "led_night_mode", access::STATE_SET)
                .with_feature(Expose::binary(
                    "enable",
                    access::STATE_SET,
                    json!(true),
                    json!(false),
                ))
                .with_feature(percentage("brightness", "Brightness"))
                .with_feature(
                    Expose::text("from", access::STATE_SET)
                        .with_label("Active from")
                        .with_description("hh:mm"),
                )
                .with_feature(
                    Expose::text("until", access::STATE_SET)
                        .with_label("Active until")
                        .with_description("hh:mm"),
                )
                .with_label("LED night mode")
                .with_description(&format!(
                    "Adjust LED brightness during night time. {WRITE_ONLY}"
                ))
                .with_category("config"),
        );
        let mut buttons =
            Expose::composite("buttons_enabled", "buttons_enabled", access::STATE_SET);
        for id in 0..4 {
            buttons = buttons.with_feature(
                Expose::binary(
                    &format!("switch_{id}"),
                    access::STATE_SET,
                    json!("momentary"),
                    json!("detached"),
                )
                .with_label(&format!("Endpoint: {}", id + 1)),
            );
        }
        exposes.push(
            buttons
                .with_label("Buttons enabled")
                .with_description(&format!(
                    "Whether each socket button switches its own socket or is detached. {WRITE_ONLY}"
                ))
                .with_category("config"),
        );
        to_zigbee.push(tz_rpc("led_mode", |v| {
            Ok(json!({"config": {"leds": {"mode": v}}}))
        }));
        to_zigbee.push(tz_rpc("led_colors", |v| {
            let v = object(v)?;
            let rgb = |p: &str| {
                json!([
                    or_zero(v, &format!("{p}_r")),
                    or_zero(v, &format!("{p}_g")),
                    or_zero(v, &format!("{p}_b"))
                ])
            };
            Ok(json!({"config": {"leds": {"colors": {"switch:0": {
                "on": {"rgb": rgb("on"), "brightness": or_zero(v, "on_brightness")},
                "off": {"rgb": rgb("off"), "brightness": or_zero(v, "off_brightness")},
            }}}}}))
        }));
        to_zigbee.push(tz_rpc("led_power_brightness", |v| {
            let brightness = if v.is_null() { json!(0) } else { v.clone() };
            Ok(json!({"config": {"leds": {"colors": {"power": {"brightness": brightness}}}}}))
        }));
        to_zigbee.push(tz_rpc("led_night_mode", |v| {
            let v = object(v)?;
            validate_time(v.get("from"))?;
            validate_time(v.get("until"))?;
            let night = defined(&[
                ("enable", v.get("enable")),
                ("brightness", v.get("brightness")),
                ("active_between", Some(&json!([v["from"], v["until"]]))),
            ]);
            Ok(json!({"config": {"leds": {"night_mode": night}}}))
        }));
        to_zigbee.push(tz_rpc("buttons_enabled", |v| {
            let v = object(v)?;
            let mut controls = Map::new();
            for id in 0..4 {
                controls.insert(
                    format!("switch:{id}"),
                    defined(&[("in_mode", v.get(&format!("switch_{id}")))]),
                );
            }
            Ok(json!({"config": {"controls": controls}}))
        }));
    }

    /// The `PowerstripPowerOnBehavior` feature: `power_on_behavior` per socket over RPC.
    fn powerstrip_power_on_behavior(exposes: &mut Vec<Expose>, to_zigbee: &mut Vec<ToZigbee>) {
        for channel in 1..=4 {
            exposes.push(
                Expose::enumeration(
                    "power_on_behavior",
                    access::STATE_SET,
                    ["off", "on", "previous", "match_input"]
                        .iter()
                        .map(|v| json!(v))
                        .collect(),
                )
                .with_description(
                    "Behavior of the socket after a power outage. 'previous' restores the last known state.",
                )
                .with_category("config")
                .with_endpoint(&channel.to_string()),
            );
        }
        to_zigbee.push(ToZigbee {
            keys: vec!["power_on_behavior".into()],
            set: Some(SetImpl::Native(Arc::new(|key, value, meta| {
                let Some(v) = value.as_str() else {
                    anyhow::bail!("'{key}' is not a string, got '{value}'");
                };
                let Some(name) = meta.endpoint_name else {
                    anyhow::bail!("'endpoint_name' is not a string, got 'undefined'");
                };
                require_rpc_endpoint(meta)?;
                let id = name
                    .parse::<f64>()
                    .map_or(Json::Null, |n| super::number_json(n - 1.0));
                let initial = if v == "previous" { "restore_last" } else { v };
                Ok(SetResult {
                    actions: rpc_send(
                        "Switch.SetConfig",
                        &json!({"id": id, "config": {"initial_state": initial}}),
                    ),
                    state: Payload::from_iter([(key.to_string(), value.clone())]),
                })
            }))),
            ..Default::default()
        });
    }

    /// `shellyModernExtend.shellyRPCSetup(features)` for the features of the supported devices:
    /// `1LInputMode`, `1PMInputMode`, `2PMSwitchInputMode`, `PowerstripUI`,
    /// `PowerstripPowerOnBehavior`. Settings are written over RPC; the firmware cannot report
    /// them back.
    pub fn rpc_setup(features: &[String]) -> Result<Extend> {
        const MODES: &[&str] = &[
            "momentary",
            "follow",
            "flip",
            "detached",
            "cycle",
            "activate",
        ];
        let has = |f: &str| features.iter().any(|x| x == f);
        if let Some(f) = features.iter().find(|f| {
            ![
                "1LInputMode",
                "1PMInputMode",
                "2PMSwitchInputMode",
                "PowerstripUI",
                "PowerstripPowerOnBehavior",
            ]
            .contains(&f.as_str())
        }) {
            anyhow::bail!("shelly::rpc_setup: feature '{f}' is not supported");
        }
        let (mut exposes, mut to_zigbee, mut dynamic_exposes) = (vec![], vec![], vec![]);
        if has("PowerstripUI") {
            powerstrip_ui(&mut exposes, &mut to_zigbee);
        }
        if has("PowerstripPowerOnBehavior") {
            powerstrip_power_on_behavior(&mut exposes, &mut to_zigbee);
        }
        if has("2PMSwitchInputMode") {
            dynamic_exposes.push(switch_mode_exposes(vec![("sw1", 3), ("sw2", 4)], MODES));
            to_zigbee.push(tz_switch_mode(|m| {
                i64::from(m.endpoint_name != Some("sw1"))
            }));
        }
        if has("1PMInputMode") {
            dynamic_exposes.push(switch_mode_exposes(vec![("sw1", 2)], MODES));
            to_zigbee.push(tz_switch_mode(|_| 0));
        }
        if has("1LInputMode") {
            // SW2 is permanently detached: only SW1 drives the relay, with fewer modes
            dynamic_exposes.push(switch_mode_exposes(vec![("sw1", 2)], &MODES[..4]));
            to_zigbee.push(tz_switch_mode(|_| 0));
        }
        Ok(Extend {
            exposes,
            to_zigbee,
            dynamic_exposes,
            ..Default::default()
        })
    }
}

pub mod sonoff {
    use std::sync::Arc;

    use anyhow::anyhow;
    use serde_json::{Value as Json, json};

    use super::{REPORT, fz, fz_command_toggle};
    use crate::database::DeviceRecord;
    use crate::devices::exposes::{Expose, access};
    use crate::devices::{
        Action, CustomAttribute, CustomCluster, Extend, GetImpl, Payload, SetImpl, SetResult,
        ToZigbee, ZclAction,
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
            &REPORT,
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
                    actions: vec![super::write(CLUSTER, "externalTriggerMode", json!(id))],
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
            &["attributeReport"],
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
}
