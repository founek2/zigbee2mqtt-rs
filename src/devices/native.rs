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
                    p.insert((*name).into(), number_json(v * factor(factor_key)));
                }
            }
            if let Some(pf) = num(&msg.data, "powerFactor") {
                p.insert(
                    "power_factor".into(),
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
                    "power".into(),
                    number_json(factor.map_or(v, |f| v * f * 1000.0)),
                );
            }
            if let Some(v) = num(&msg.data, "currentSummDelivered") {
                p.insert("energy".into(), number_json(v * factor.unwrap_or(1.0)));
            }
            if let Some(v) = num(&msg.data, "currentSummReceived") {
                p.insert(
                    "produced_energy".into(),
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
        match meta.state.get("state").and_then(Json::as_str) {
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
        Arc::new(|msg, _| {
            let v = msg.data.get("startUpOnOff")?.as_u64()?;
            let name = match v {
                0 => json!("off"),
                1 => json!("on"),
                2 => json!("toggle"),
                255 => json!("previous"),
                _ => Json::Null,
            };
            Some(Payload::from_iter([(
                "power_on_behavior".to_string(),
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

/// `m.onOff()`
pub fn on_off(
    power_on_behavior: bool,
    configure_reporting: bool,
    description: Option<&str>,
) -> Extend {
    let mut exposes = vec![description.map_or_else(presets::switch, Expose::switch)];
    let mut from_zigbee = vec![fz_on_off()];
    let mut to_zigbee = vec![tz_on_off()];
    if power_on_behavior {
        exposes.push(presets::power_on_behavior(&[
            "off", "on", "toggle", "previous",
        ]));
        from_zigbee.push(fz_power_on_behavior());
        to_zigbee.push(tz_power_on_behavior());
    }
    let mut configure = vec![];
    if configure_reporting {
        configure.extend(setup_reporting(
            "genOnOff",
            "onOff",
            ReportingConfig {
                min: 0,
                max: 65000,
                change: 1,
            },
            true,
        ));
        if power_on_behavior {
            configure.push(Action::Optional(Box::new(read(
                "genOnOff",
                &["startUpOnOff"],
            ))));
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

/// `m.commandsOnOff({commands, bind})` (without endpoint names)
pub fn commands_on_off(commands: Vec<String>, bind: bool) -> Extend {
    let expose = Expose::enumeration(
        "action",
        access::STATE,
        commands.iter().map(|c| json!(c)).collect(),
    )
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
            Some(Payload::from_iter([("action".to_string(), json!(action))]))
        }),
    )];
    Extend {
        exposes: vec![expose],
        from_zigbee,
        configure: if bind {
            vec![bind_action("genOnOff")]
        } else {
            vec![]
        },
        ..Default::default()
    }
}

/// `m.commandsLevelCtrl({commands, bind})` (without endpoint names): fz.command_move_to_level /
/// command_move / command_step / command_stop. `simulated_brightness` is applied to move to
/// level and step; brightness moves are not simulated (herdsman publishes them from a timer).
pub fn commands_level_ctrl(commands: Vec<String>, bind: bool) -> Extend {
    let expose = Expose::enumeration(
        "action",
        access::STATE,
        commands.iter().map(|c| json!(c)).collect(),
    )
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
            p.insert("brightness".into(), json!(next as i64));
            p.insert(
                "action_brightness_delta".into(),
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
                    ("action".to_string(), json!("brightness_move_to_level")),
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
                        json!(format!("brightness_move_{direction}")),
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
                        json!(if down {
                            "brightness_step_down"
                        } else {
                            "brightness_step_up"
                        }),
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
                    json!("brightness_stop"),
                )]))
            }),
        ),
    ];
    Extend {
        exposes: vec![expose],
        from_zigbee,
        configure: if bind {
            vec![bind_action("genLevelCtrl")]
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
        let exposes = Arc::new(move |device: &DeviceRecord| {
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
