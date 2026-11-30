//! `fromZigbee` converters (herdsman-converters `fz.*`).

use std::sync::Arc;

use serde_json::{Value as Json, json};

use crate::devices::REPORT;
use crate::devices::command_types;
use crate::devices::converters::{cached, fz, num};
use crate::devices::exposes::presets;
use crate::devices::{FromZigbee, Payload, number_json};
use crate::js;

pub fn fz_on_off() -> FromZigbee {
    fz(
        "genOnOff",
        REPORT,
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
        REPORT,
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
        REPORT,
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
                    number_json(crate::devices::precision_round(pf / 100.0, 2)),
                );
            }
            Some(p)
        }),
    )
}

pub fn fz_metering() -> FromZigbee {
    fz(
        "seMetering",
        REPORT,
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

/// `fz.temperature`
pub fn fz_temperature() -> FromZigbee {
    fz(
        "msTemperatureMeasurement",
        REPORT,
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
        REPORT,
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
#[expect(
    clippy::cast_possible_truncation,
    reason = "float to integer conversion of converter math, saturating like JavaScript numbers"
)]
pub fn battery_voltage_to_percentage(voltage: f64, min: f64, max: f64) -> i64 {
    let v = voltage.clamp(min, max);
    (((v - min) / (max - min)) * 100.0).round() as i64
}

/// `meta.battery.voltageToPercentage` of `fz.battery` (`utils.batteryVoltageToPercentage`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VoltageToPercentage {
    /// `{min, max}`: linear between the two voltages (mV)
    Range(f64, f64),
    /// `"3V_1500_2800"`: `235 - 370000 / (voltage + 1)`, clamped to 0..100
    Curve3V1500To2800,
    /// `"3V_2100"`: piecewise linear from 2100 mV (0 %) to 3000 mV (100 %)
    Curve3V2100,
}

impl VoltageToPercentage {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "Math.round of a percentage clamped to 0..100"
    )]
    pub(crate) fn percentage(self, voltage: f64) -> i64 {
        match self {
            Self::Range(min, max) => battery_voltage_to_percentage(voltage, min, max),
            Self::Curve3V1500To2800 => {
                let p = 235.0 - 370_000.0 / (voltage + 1.0);
                (p.clamp(0.0, 100.0) + 0.5).floor() as i64
            }
            Self::Curve3V2100 => {
                let v = voltage;
                let p = if v < 2100.0 {
                    0.0
                } else if v < 2440.0 {
                    6.0 - ((2440.0 - v) * 6.0) / 340.0
                } else if v < 2740.0 {
                    18.0 - ((2740.0 - v) * 12.0) / 300.0
                } else if v < 2900.0 {
                    42.0 - ((2900.0 - v) * 24.0) / 160.0
                } else if v < 3000.0 {
                    100.0 - ((3000.0 - v) * 58.0) / 100.0
                } else {
                    100.0
                };
                (p + 0.5).floor() as i64
            }
        }
    }
}

/// `fz.battery` (legacy converter, `meta.battery.voltageToPercentage` / `dontDividePercentage`).
pub fn fz_battery(
    voltage_to_percentage: Option<VoltageToPercentage>,
    dont_divide_percentage: bool,
) -> FromZigbee {
    fz(
        "genPowerCfg",
        REPORT,
        vec![],
        Arc::new(move |msg, _| {
            let mut p = Payload::new();
            if voltage_to_percentage.is_none()
                && let Some(v) = num(&msg.data, "batteryPercentageRemaining").filter(|v| *v < 255.0)
            {
                let pct = if dont_divide_percentage { v } else { v / 2.0 };
                p.insert(
                    "battery".into(),
                    number_json(crate::devices::precision_round(pct, 2)),
                );
            }
            if let Some(v) = num(&msg.data, "batteryVoltage").filter(|v| *v < 255.0) {
                p.insert("voltage".into(), number_json(v * 100.0));
                if let Some(curve) = voltage_to_percentage {
                    p.insert("battery".into(), json!(curve.percentage(v * 100.0)));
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
        command_types(["toggle"]),
        vec![],
        Arc::new(|msg, meta| {
            if super::msg_processed(msg, meta) {
                return None;
            }
            Some(super::with_action_group(
                msg,
                Payload::from_iter([("action".to_string(), json!(meta.postfix("toggle", msg)))]),
            ))
        }),
    )
}

/// `fz.power_on_behavior` (genOnOff `startUpOnOff`)
pub fn fz_power_on_behavior() -> FromZigbee {
    fz(
        "genOnOff",
        REPORT,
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

/// `fz.on_off_skip_duplicate_transaction`: `fz.on_off` ignoring repeated transaction numbers
/// (some devices send a report several times).
pub fn fz_on_off_skip_duplicate_transaction() -> FromZigbee {
    let FromZigbee {
        cluster,
        types,
        options,
        convert,
    } = fz_on_off();
    let crate::devices::FzImpl::Native(on_off) = convert else {
        unreachable!("fz_on_off is native")
    };
    fz(
        &cluster,
        types,
        options,
        Arc::new(move |msg, meta| {
            if !msg.data.contains_key("onOff")
                || crate::devices::converters::msg_processed(msg, meta)
            {
                return None;
            }
            on_off(msg, meta)
        }),
    )
}

/// `fz.linkquality_from_basic`
pub fn fz_linkquality_from_basic() -> FromZigbee {
    fz(
        "genBasic",
        REPORT,
        vec![],
        Arc::new(|msg, _| {
            Some(Payload::from_iter([(
                "linkquality".to_string(),
                json!(msg.linkquality),
            )]))
        }),
    )
}

/// `fz.ewelink_action`: toggle / on / off = single / double / long press
pub fn fz_ewelink_action() -> FromZigbee {
    fz(
        "genOnOff",
        command_types(["on", "off", "toggle"]),
        vec![],
        Arc::new(|msg, _| {
            let action = match msg.msg_type.command_name()? {
                "toggle" => "single",
                "on" => "double",
                _ => "long",
            };
            Some(Payload::from_iter([("action".to_string(), json!(action))]))
        }),
    )
}

/// `fz.command_status_change_notification_action` (ssIasZone zone status as action)
pub fn fz_command_status_change_notification_action() -> FromZigbee {
    fz(
        "ssIasZone",
        command_types(["statusChangeNotification"]),
        vec![],
        Arc::new(|msg, _| {
            // lookup[msg.data.zonestatus]: undefined for other values
            let action = match msg.data.get("zonestatus")?.as_u64()? {
                0 => json!("off"),
                1 => json!("single"),
                2 => json!("double"),
                3 => json!("hold"),
                _ => return Some(Payload::new()),
            };
            Some(Payload::from_iter([("action".to_string(), action)]))
        }),
    )
}

/// The legacy `fz.ias_<type>_alarm_1` converters (`commandStatusChangeNotification`): alarm 1
/// as `property` (inverted for contact), tamper and battery low; `postfix` adds the endpoint name
/// like `ias_contact_alarm_1`.
pub fn fz_ias_alarm_1(property: &'static str, invert: bool, postfix: bool) -> FromZigbee {
    fz(
        "ssIasZone",
        command_types(["statusChangeNotification"]),
        vec![],
        Arc::new(move |msg, meta| {
            let status = num(&msg.data, "zonestatus").unwrap_or(0.0);
            let name = |n: &str| {
                if postfix {
                    meta.postfix(n, msg)
                } else {
                    n.to_string()
                }
            };
            Some(ias_alarm_1_payload(status, property, invert, name))
        }),
    )
}

/// `fz.ias_<type>_alarm_1_report`: the same from `zoneStatus` attribute reports.
pub fn fz_ias_alarm_1_report(property: &'static str, invert: bool) -> FromZigbee {
    fz(
        "ssIasZone",
        REPORT,
        vec![],
        Arc::new(move |msg, _| {
            let status = num(&msg.data, "zoneStatus")?;
            Some(ias_alarm_1_payload(
                status,
                property,
                invert,
                str::to_string,
            ))
        }),
    )
}

fn ias_alarm_1_payload(
    status: f64,
    property: &str,
    invert: bool,
    name: impl Fn(&str) -> String,
) -> Payload {
    // JavaScript bitwise operators on a 16 bit zone status
    let bits = js::to_uint32(status);
    Payload::from_iter([
        (name(property), json!((bits & 1 != 0) != invert)),
        (name("tamper"), json!(bits & 1 << 2 != 0)),
        (name("battery_low"), json!(bits & 1 << 3 != 0)),
    ])
}

/// `fz.pressure`: hPa from `scaledValue` / 10^`scale` (cached attribute), else `measuredValue`.
pub fn fz_pressure() -> FromZigbee {
    fz(
        "msPressureMeasurement",
        REPORT,
        vec![],
        Arc::new(|msg, meta| Some(pressure(msg, meta))),
    )
}

/// The `fz.pressure` payload (`10 ** undefined` makes NaN, published as null).
pub(crate) fn pressure(msg: &crate::devices::ZclMessage, meta: &crate::devices::Meta) -> Payload {
    let pressure = match num(&msg.data, "scaledValue") {
        Some(scaled) => {
            let scale = cached(meta, msg, "msPressureMeasurement", "scale").unwrap_or(f64::NAN);
            scaled / 10f64.powf(scale) / 100.0
        }
        None => msg
            .data
            .get("measuredValue")
            .and_then(Json::as_f64)
            .unwrap_or(f64::NAN),
    };
    Payload::from_iter([("pressure".into(), number_json(pressure))])
}
