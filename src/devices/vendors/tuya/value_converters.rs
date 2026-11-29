//! herdsman `tuya.valueConverter` / `tuya.valueConverterBasic`: datapoint value <-> state value.

use anyhow::{Result, anyhow, bail};
use serde_json::{Map, Value as Json, json};

use super::decoders::{
    circuit_breaker_faults, cycle_schedule, inching_from, inching_to, on_off_with_zeros,
    phase_variant2, phase_variant4,
};
use super::thresholds::Thresholds;
use crate::devices::Meta;
use crate::devices::number::number_json;
use crate::util::js_truthy;

/// A converted state value, as the type decides how `tuya.tz.datapoints` sends it.
#[derive(Clone, Debug, PartialEq)]
pub enum DpValue {
    Bool(bool),
    Number(f64),
    Enum(u8),
    Str(String),
    Raw(Vec<u8>),
}

impl DpValue {
    /// The datapoint of a plain state value (`valueConverter.raw`): its JSON type decides.
    fn from_json(v: &Json) -> Result<Self> {
        Ok(match v {
            Json::Bool(b) => Self::Bool(*b),
            Json::Number(n) => Self::Number(n.as_f64().unwrap_or(f64::NAN)),
            Json::String(s) => Self::Str(s.clone()),
            Json::Array(a) => Self::Raw(
                a.iter()
                    .map(|b| b.as_u64().and_then(|b| u8::try_from(b).ok()).unwrap_or(0))
                    .collect(),
            ),
            other => bail!("Don't know how to send type '{}'", js_type(other)),
        })
    }
}

/// A value of a lookup table (`true`, `1` or `tuya.enum(1)`).
#[derive(Clone, Debug, PartialEq)]
pub enum LookupValue {
    Bool(bool),
    Number(f64),
    Enum(u8),
}

impl LookupValue {
    /// `i[1].valueOf() === v`
    fn matches(&self, v: &Json) -> bool {
        match self {
            Self::Bool(b) => v.as_bool() == Some(*b),
            Self::Number(n) => v.as_f64() == Some(*n),
            Self::Enum(n) => v.as_f64() == Some(f64::from(*n)),
        }
    }

    fn encode(&self) -> DpValue {
        match self {
            Self::Bool(b) => DpValue::Bool(*b),
            Self::Number(n) => DpValue::Number(*n),
            Self::Enum(n) => DpValue::Enum(*n),
        }
    }

    fn display(&self) -> String {
        match self {
            Self::Bool(b) => b.to_string(),
            Self::Number(n) => number_json(*n).to_string(),
            Self::Enum(n) => n.to_string(),
        }
    }
}

/// The state values a datapoint converts to: one value under the entry's key, or several
/// properties (entries without a key). `extra` is what herdsman `publish`es from the converter.
#[derive(Debug, Default)]
pub struct Converted {
    pub value: Json,
    pub extra: Map<String, Json>,
}

impl From<Json> for Converted {
    fn from(value: Json) -> Self {
        Self {
            value,
            extra: Map::new(),
        }
    }
}

/// A herdsman datapoint value converter (`[dp, key, converter]` of `meta.tuyaDatapoints`).
#[derive(Clone, Debug, PartialEq)]
pub enum ValueConverter {
    Raw,
    /// `trueFalse(value)`: `v === value` (from only)
    TrueFalse(f64),
    TrueFalseInvert,
    /// `!!v` (from only)
    Fault,
    Lookup(Vec<(String, LookupValue)>),
    DivideBy(f64),
    PhaseVariant2WithPhase(String),
    PhaseVariant4,
    /// `circuitBreakerFaults` / `circuitBreakerFaults1` (magnetism reported as negative power)
    CircuitBreakerFaults {
        negative_power: bool,
    },
    Threshold(Thresholds),
    /// `reset`, `dismiss`, `refresh`, `autoAdjustment`, `switchStates`, `energyBalanceAdd`:
    /// write-only commands reporting a fixed value
    Command(CommandKind),
    OnOffWithZeros,
    OnOffFingerbot,
    CycleSchedule,
    InchingSwitch2,
}

/// The write-only datapoints of [`ValueConverter::Command`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandKind {
    Reset,
    Dismiss,
    Refresh,
    AutoAdjustment,
    SwitchStates,
    EnergyBalanceAdd,
}

fn lookup(entries: &[(&str, LookupValue)]) -> ValueConverter {
    ValueConverter::Lookup(
        entries
            .iter()
            .map(|(k, v)| ((*k).to_string(), v.clone()))
            .collect(),
    )
}

impl ValueConverter {
    /// The converter with herdsman's name (`tuya.valueConverter.<name>`).
    pub fn named(name: &str) -> Option<Self> {
        use LookupValue::{Bool, Enum, Number};
        Some(match name {
            "raw" | "countdown" => Self::Raw,
            "trueFalse0" | "trueFalseEnum0" => Self::TrueFalse(0.0),
            "trueFalse1" | "trueFalseEnum1" => Self::TrueFalse(1.0),
            "trueFalseInvert" => Self::TrueFalseInvert,
            "fault" => Self::Fault,
            "onOff" => lookup(&[("ON", Bool(true)), ("OFF", Bool(false))]),
            "lockUnlock" => lookup(&[("LOCK", Bool(true)), ("UNLOCK", Bool(false))]),
            "powerOnBehavior" => lookup(&[
                ("off", Number(0.0)),
                ("on", Number(1.0)),
                ("previous", Number(2.0)),
            ]),
            "powerOnBehaviorEnum" => {
                lookup(&[("off", Enum(0)), ("on", Enum(1)), ("previous", Enum(2))])
            }
            "batteryState" => lookup(&[
                ("low", Number(0.0)),
                ("medium", Number(1.0)),
                ("high", Number(2.0)),
            ]),
            "temperatureUnit" => lookup(&[("celsius", Number(0.0)), ("fahrenheit", Number(1.0))]),
            "temperatureUnitEnum" => lookup(&[("celsius", Enum(0)), ("fahrenheit", Enum(1))]),
            "alarmStatus" => lookup(&[("normal", Enum(0)), ("alarm", Enum(1))]),
            "sensitivity" => lookup(&[("low", Enum(0)), ("middle", Enum(1)), ("high", Enum(2))]),
            "alarmMode" => lookup(&[("arm", Enum(0)), ("silent", Enum(1)), ("disarm", Enum(2))]),
            "circuitBreakerStatus" => lookup(&[
                ("off", Enum(0)),
                ("consumption", Enum(1)),
                ("production", Enum(2)),
            ]),
            "divideBy2" => Self::DivideBy(2.0),
            "divideBy10" => Self::DivideBy(10.0),
            "divideBy100" => Self::DivideBy(100.0),
            "divideBy1000" => Self::DivideBy(1000.0),
            "phaseVariant4" => Self::PhaseVariant4,
            "circuitBreakerFaults" => Self::CircuitBreakerFaults {
                negative_power: false,
            },
            "circuitBreakerFaults1" => Self::CircuitBreakerFaults {
                negative_power: true,
            },
            "threshold_4" => Self::Threshold(Thresholds::Set1),
            "threshold_5" => Self::Threshold(Thresholds::Set2OverCurrent),
            "threshold_6" => Self::Threshold(Thresholds::Set3),
            "threshold_7" => Self::Threshold(Thresholds::Set1Rs485),
            "threshold_8" => Self::Threshold(Thresholds::Set2ReportingInterval),
            "reset" => Self::Command(CommandKind::Reset),
            "dismiss" => Self::Command(CommandKind::Dismiss),
            "refresh" => Self::Command(CommandKind::Refresh),
            "autoAdjustment" => Self::Command(CommandKind::AutoAdjustment),
            "switchStates" => Self::Command(CommandKind::SwitchStates),
            "energyBalanceAdd" => Self::Command(CommandKind::EnergyBalanceAdd),
            "onOffWithZeros" => Self::OnOffWithZeros,
            "onOffFingerbot" => Self::OnOffFingerbot,
            "cycleSchedule" => Self::CycleSchedule,
            "inchingSwitch2" => Self::InchingSwitch2,
            _ => return None,
        })
    }

    /// Whether the converter can write (herdsman `dpEntry[2].to`).
    pub fn can_set(&self) -> bool {
        !matches!(
            self,
            Self::TrueFalse(_)
                | Self::Fault
                | Self::PhaseVariant2WithPhase(_)
                | Self::PhaseVariant4
                | Self::CircuitBreakerFaults { .. }
                | Self::CycleSchedule
        )
    }

    /// `from(value, meta)`: the state value of a datapoint value (`getDataValue`).
    pub fn decode(&self, v: &Json, meta: &Meta) -> Result<Converted> {
        Ok(match self {
            Self::Raw => v.clone().into(),
            Self::TrueFalse(t) => json!(v.as_f64() == Some(*t)).into(),
            Self::TrueFalseInvert => json!(!js_truthy(v)).into(),
            Self::Fault => json!(js_truthy(v)).into(),
            Self::Lookup(table) => lookup_from(table, v)?.into(),
            Self::DivideBy(n) => number_json(js_number(v) / n).into(),
            Self::PhaseVariant2WithPhase(phase) => phase_variant2(&bytes(v), phase).into(),
            Self::PhaseVariant4 => phase_variant4(&bytes(v))?.into(),
            Self::CircuitBreakerFaults { negative_power } => {
                circuit_breaker_faults(v, *negative_power).into()
            }
            Self::Threshold(t) => Json::Object(t.parse(&bytes(v))?).into(),
            Self::Command(CommandKind::EnergyBalanceAdd) => json!(0).into(),
            Self::Command(_) => json!("idle").into(),
            Self::OnOffWithZeros => on_off_with_zeros(v, meta),
            Self::OnOffFingerbot => Converted {
                value: json!(if js_truthy(v) { "ON" } else { "OFF" }),
                extra: Map::from_iter([("switch_states".to_string(), json!("idle"))]),
            },
            Self::CycleSchedule => cycle_schedule(&bytes(v)).into(),
            Self::InchingSwitch2 => inching_from(&bytes(v))?.into(),
        })
    }

    /// `to(value, meta)`: the datapoint value to send; `None` sends nothing (herdsman
    /// `undefined`, "conversion done inside converter").
    pub fn encode(&self, v: &Json, meta: &Meta) -> Result<Option<DpValue>> {
        Ok(Some(match self {
            Self::Raw => DpValue::from_json(v)?,
            Self::TrueFalseInvert => DpValue::Bool(!js_truthy(v)),
            Self::Lookup(table) => lookup_to(table, v)?,
            Self::DivideBy(n) => DpValue::Number(js_number(v) * n),
            Self::Threshold(t) => DpValue::Raw(t.encode(v, meta)?),
            Self::Command(kind) => return command_to(*kind, v, meta),
            Self::OnOffWithZeros | Self::OnOffFingerbot => match v.as_str() {
                Some("OFF") => DpValue::Bool(false),
                Some("ON") => DpValue::Bool(true),
                _ => return Ok(None),
            },
            Self::InchingSwitch2 => DpValue::Str(inching_to(v, meta)),
            _ => bail!("No datapoint converter to set"),
        }))
    }
}

/// JavaScript `typeof` of a JSON value.
fn js_type(v: &Json) -> &'static str {
    match v {
        Json::Null | Json::Object(_) | Json::Array(_) => "object",
        Json::Bool(_) => "boolean",
        Json::Number(_) => "number",
        Json::String(_) => "string",
    }
}

/// JavaScript `Number(v)` / arithmetic coercion.
pub(super) fn js_number(v: &Json) -> f64 {
    match v {
        Json::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Json::Bool(b) => f64::from(u8::from(*b)),
        Json::Null => 0.0,
        Json::String(s) if s.trim().is_empty() => 0.0,
        Json::String(s) => s.trim().parse().unwrap_or(f64::NAN),
        _ => f64::NAN,
    }
}

/// The bytes of a raw datapoint value.
fn bytes(v: &Json) -> Vec<u8> {
    v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|b| b.as_u64().and_then(|b| u8::try_from(b).ok()))
                .collect()
        })
        .unwrap_or_default()
}

/// `valueConverterBasic.lookup(map).from`
fn lookup_from(table: &[(String, LookupValue)], v: &Json) -> Result<Json> {
    match table.iter().find(|(_, t)| t.matches(v)) {
        Some((k, _)) => Ok(json!(k)),
        None => {
            let allowed: Vec<String> = table.iter().map(|(_, t)| t.display()).collect();
            bail!(
                "Value '{v}' is not allowed, expected one of {}",
                allowed.join(",")
            )
        }
    }
}

/// `utils.getFromLookup(v, map)`: case variants of a string key.
fn lookup_to(table: &[(String, LookupValue)], v: &Json) -> Result<DpValue> {
    let find = |k: &str| table.iter().find(|(n, _)| n == k).map(|(_, t)| t.encode());
    let found = match v {
        Json::String(s) => find(s)
            .or_else(|| find(&s.to_lowercase()))
            .or_else(|| find(&s.to_uppercase())),
        Json::Number(n) => find(&n.to_string()),
        other => bail!("Expected string or number, got: {}", js_type(other)),
    };
    found.ok_or_else(|| {
        let keys: Vec<&str> = table.iter().map(|(k, _)| k.as_str()).collect();
        anyhow!(
            "Key '{}' not found in: [{}]",
            v.as_str().map_or_else(|| v.to_string(), String::from),
            keys.join(", ")
        )
    })
}

/// `to` of the write-only datapoints.
fn command_to(kind: CommandKind, v: &Json, meta: &Meta) -> Result<Option<DpValue>> {
    Ok(match kind {
        CommandKind::Reset => (v.as_str() == Some("RESET")).then_some(DpValue::Bool(false)),
        CommandKind::Dismiss => (v.as_str() == Some("DISMISS")).then_some(DpValue::Enum(0)),
        CommandKind::Refresh => Some(DpValue::Bool(v.as_str() == Some("refresh"))),
        CommandKind::AutoAdjustment => Some(DpValue::Bool(v.as_str() == Some("START"))),
        CommandKind::EnergyBalanceAdd => Some(DpValue::Number(js_number(v) * 100.0)),
        CommandKind::SwitchStates => {
            match (v.as_str(), meta.state.get("state").and_then(Json::as_str)) {
                (Some("SWITCH"), Some("ON")) => Some(DpValue::Bool(false)),
                (Some("SWITCH"), Some("OFF")) => Some(DpValue::Bool(true)),
                _ => None,
            }
        }
    })
}
