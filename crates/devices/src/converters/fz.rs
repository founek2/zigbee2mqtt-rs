//! `fromZigbee` converters (herdsman-converters `fz.*`).

use std::sync::Arc;

use serde_json::{Value as Json, json};

use crate::REPORT;
use crate::command_types;
use crate::converters::{cached, fz, num};
use crate::exposes::presets;
use crate::{Fields, FromZigbee, Meta, Payload, PayloadExt, ZclMessage, number_json};
use protocol::js;
use protocol::types::OnOff;

pub fn fz_on_off() -> FromZigbee {
    fz(
        "genOnOff",
        REPORT,
        vec![presets::state_action()],
        Arc::new(on_off),
    )
}

/// `fz.on_off.convert`
pub(crate) fn on_off(msg: &ZclMessage, meta: &Meta) -> Option<Payload> {
    let on_off = num(&msg.data, "onOff")?;
    let state = OnOff::from(on_off == 1.0);
    let mut p = Payload::new();
    p.insert(meta.postfix("state", msg), json!(state));
    if meta.options.get_bool("state_action") == Some(true) {
        p.set(
            "action",
            json!(meta.postfix(&state.as_str().to_lowercase(), msg)),
        );
    }
    Some(p)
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

/// `fz.electrical_measurement`: [`electrical_measurement`] of a message not processed before.
pub fn fz_electrical_measurement() -> FromZigbee {
    fz(
        "haElectricalMeasurement",
        REPORT,
        vec![],
        Arc::new(|msg, meta| {
            if super::msg_processed(msg, meta) {
                return None;
            }
            electrical_measurement(msg, meta)
        }),
    )
}

/// `fz.electrical_measurement.convert`
pub fn electrical_measurement(msg: &ZclMessage, meta: &Meta) -> Option<Payload> {
    const LOOKUP: &[(&str, &str, &str)] = &[
        ("activePower", "power", "acPower"),
        ("activePowerPhB", "power_phase_b", "acPower"),
        ("activePowerPhC", "power_phase_c", "acPower"),
        ("apparentPower", "power_apparent", "acPower"),
        ("apparentPowerPhB", "power_apparent_phase_b", "acPower"),
        ("apparentPowerPhC", "power_apparent_phase_c", "acPower"),
        ("reactivePower", "power_reactive", "acPower"),
        ("reactivePowerPhB", "power_reactive_phase_b", "acPower"),
        ("reactivePowerPhC", "power_reactive_phase_c", "acPower"),
        ("rmsCurrent", "current", "acCurrent"),
        ("rmsCurrentPhB", "current_phase_b", "acCurrent"),
        ("rmsCurrentPhC", "current_phase_c", "acCurrent"),
        ("neutralCurrent", "current_neutral", "acCurrent"),
        ("rmsVoltage", "voltage", "acVoltage"),
        ("rmsVoltagePhB", "voltage_phase_b", "acVoltage"),
        ("rmsVoltagePhC", "voltage_phase_c", "acVoltage"),
        ("acFrequency", "ac_frequency", "acFrequency"),
        ("dcPower", "power", "dcPower"),
        ("dcCurrent", "current", "dcCurrent"),
        ("dcVoltage", "voltage", "dcVoltage"),
    ];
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
    for (key, name) in [
        ("powerFactor", "power_factor"),
        ("powerFactorPhB", "power_factor_phase_b"),
        ("powerFactorPhC", "power_factor_phase_c"),
    ] {
        if let Some(pf) = num(&msg.data, key) {
            p.insert(
                meta.postfix(name, msg),
                number_json(crate::precision_round(pf / 100.0, 2)),
            );
        }
    }
    Some(p)
}

/// `fz.gas_metering`: flow rate (`volume_flow_rate`) and volume (`gas`) scaled by the cached
/// multiplier / divisor and rounded to 2 decimals, `status` and `extended_status` as they are.
pub fn fz_gas_metering() -> FromZigbee {
    fz(
        "seMetering",
        REPORT,
        vec![],
        Arc::new(|msg, meta| {
            if super::msg_processed(msg, meta) {
                return None;
            }
            let m = cached(meta, msg, "seMetering", "multiplier");
            let d = cached(meta, msg, "seMetering", "divisor");
            // `multiplier && divisor ? multiplier / divisor : null`
            let factor = match (m, d) {
                (Some(m), Some(d)) if m != 0.0 && d != 0.0 => m / d,
                _ => 1.0,
            };
            let mut p = Payload::new();
            for (attribute, property) in [
                ("instantaneousDemand", "volume_flow_rate"),
                ("currentSummDelivered", "gas"),
            ] {
                if let Some(v) = num(&msg.data, attribute) {
                    let rounded = crate::number::precision_round(v * factor, 2);
                    p.insert(meta.postfix(property, msg), number_json(rounded));
                }
            }
            for (attribute, property) in
                [("status", "status"), ("extendedStatus", "extended_status")]
            {
                if let Some(v) = msg.data.get(attribute) {
                    p.insert(meta.postfix(property, msg), v.clone());
                }
            }
            Some(p)
        }),
    )
}

/// `fz.metering`: power, energy and the tariffs' energy, scaled by the cached multiplier /
/// divisor.
pub fn fz_metering() -> FromZigbee {
    fz(
        "seMetering",
        REPORT,
        vec![],
        Arc::new(|msg, meta| {
            if super::msg_processed(msg, meta) {
                return None;
            }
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
            for (attribute, property) in [
                ("currentSummDelivered", "energy"),
                ("currentSummReceived", "produced_energy"),
                ("currentTier1SummDelivered", "energy_tier_1"),
                ("currentTier2SummDelivered", "energy_tier_2"),
                ("currentTier3SummDelivered", "energy_tier_3"),
                ("currentTier4SummDelivered", "energy_tier_4"),
                ("currentTier1SummReceived", "produced_energy_tier_1"),
                ("currentTier2SummReceived", "produced_energy_tier_2"),
            ] {
                if let Some(v) = num(&msg.data, attribute) {
                    p.insert(
                        meta.postfix(property, msg),
                        number_json(v * factor.unwrap_or(1.0)),
                    );
                }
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
        Arc::new(|msg, meta| {
            let v = num(&msg.data, "measuredValue")?;
            Some(Payload::from_iter([(
                meta.postfix("temperature", msg),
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
        Arc::new(|msg, meta| {
            let h = num(&msg.data, "measuredValue").unwrap_or(f64::NAN) / 100.0;
            (0.0..=100.0)
                .contains(&h)
                .then(|| Payload::from_iter([(meta.postfix("humidity", msg), number_json(h))]))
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
    /// `{min, max, vOffset}`: linear between the two voltages (mV), the offset (0 when not
    /// given) added to the voltage first
    Range(f64, f64, f64),
    /// `"3V_1500_2800"`: `235 - 370000 / (voltage + 1)`, clamped to 0..100
    Curve3V1500To2800,
    /// `"3V_2100"`: piecewise linear from 2100 mV (0 %) to 3000 mV (100 %)
    Curve3V2100,
}

impl VoltageToPercentage {
    /// The curve of a herdsman name (`"3V_2100"`, `"3V_1500_2800"`).
    pub(crate) fn named(name: &str) -> Option<Self> {
        match name {
            "3V_1500_2800" => Some(Self::Curve3V1500To2800),
            "3V_2100" => Some(Self::Curve3V2100),
            _ => None,
        }
    }

    #[expect(
        clippy::cast_possible_truncation,
        reason = "Math.round of a percentage clamped to 0..100"
    )]
    pub(crate) fn percentage(self, voltage: f64) -> i64 {
        match self {
            Self::Range(min, max, offset) => {
                battery_voltage_to_percentage(voltage + offset, min, max)
            }
            Self::Curve3V1500To2800 => {
                let p = 235.0 - 370_000.0 / (voltage + 1.0);
                js::math_round(p.clamp(0.0, 100.0)) as i64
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
                js::math_round(p) as i64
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
                p.set("battery", number_json(crate::precision_round(pct, 2)));
            }
            if let Some(v) = num(&msg.data, "batteryVoltage").filter(|v| *v < 255.0) {
                p.set("voltage", number_json(v * 100.0));
                if let Some(curve) = voltage_to_percentage {
                    p.set("battery", json!(curve.percentage(v * 100.0)));
                }
            }
            if let Some(v) = msg.data.get_u64("batteryAlarmState") {
                let low = v & 0x0f != 0 || v & (0x0f << 10) != 0 || v & (0x0f << 20) != 0;
                p.set("battery_low", low);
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
                meta,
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
    fz_on_off().with_convert(|msg, meta| {
        if !msg.data.contains_key("onOff") || crate::converters::msg_processed(msg, meta) {
            return None;
        }
        on_off(msg, meta)
    })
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

/// `fz.pressure`: hPa from `scaledValue` / 10^`scale` (cached attribute), else `measuredValue`.
pub fn fz_pressure() -> FromZigbee {
    fz(
        "msPressureMeasurement",
        REPORT,
        vec![],
        Arc::new(|msg, meta| Some(pressure(msg, meta))),
    )
}

/// The `fz.pressure` payload (`10 ** undefined` makes NaN, published as null; a message
/// without `measuredValue`, an offset's read, leaves `pressure` undefined: nothing).
pub(crate) fn pressure(msg: &ZclMessage, meta: &Meta) -> Payload {
    let pressure = match num(&msg.data, "scaledValue") {
        Some(scaled) => {
            let scale = cached(meta, msg, "msPressureMeasurement", "scale").unwrap_or(f64::NAN);
            scaled / 10f64.powf(scale) / 100.0
        }
        None => match msg.data.get("measuredValue") {
            None => return Payload::new(),
            Some(_) => msg.data.get_f64("measuredValue").unwrap_or(f64::NAN),
        },
    };
    Payload::from_iter([("pressure".into(), number_json(pressure))])
}
