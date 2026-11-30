//! herdsman `tuya.valueConverter` / `tuya.valueConverterBasic`: datapoint value <-> state value.

use anyhow::{Result, bail};
use serde_json::{Map, Value as Json, json};

use super::decoders::{
    circuit_breaker_faults, cycle_schedule, inching_from, inching_to, on_off_with_zeros,
    phase_variant2, phase_variant4,
};
use super::thresholds::Thresholds;
use crate::devices::Meta;
use crate::devices::light::map_number_range;
use crate::devices::number::number_json;
use crate::devices::utils::{assert_number, get_from_lookup};
use crate::js;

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
            other => bail!("Don't know how to send type '{}'", js::type_of(other)),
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
    /// `valueConverterBasic.scale(min1, max1, min2, max2)`: state min1..max1, datapoint min2..max2
    Scale([f64; 4]),
    /// `multiplyBy(n)`: state = dp * n
    MultiplyBy(f64),
    /// `divideByFromOnly(n)`: state = dp / n, written as it is
    DivideByFromOnly(f64),
    /// `twosComplementWithBitsizeScaled(bits, scale)`
    TwosComplement {
        bits: u32,
        scale: f64,
    },
    /// `static(value)`: always `value` (from only)
    Static(Json),
    /// `onOffNotStrict`: any truthy value is ON
    OnOffNotStrict,
    /// `phaseVariant1` / `phaseVariant2` / `phaseVariant3`: voltage / current (/ power) of raw bytes
    PhaseVariant(u8),
    /// `power`: values above 0x0fffffff are negative
    Power,
    /// `plus1`
    Plus1,
    /// Names of the M8Pro / M9Pro switches: UTF-8 bytes as 4 hex digits each, written
    /// truncated to `truncate` characters (the inline `utf8bytes ... padStart(4, "0")` pair)
    HexUtf8 {
        truncate: Option<usize>,
    },
    /// `utf16BEHexString`: a string as the hex of its UTF-16BE code units
    Utf16BeHex,
    /// `coverPosition` / `coverPositionInverted` (`invert_cover` option); publishes the state
    /// (0 is CLOSE) before the position
    CoverPosition {
        inverted: bool,
    },
    /// `setLimit`: a limit can't be unset
    SetLimit,
    /// `tubularMotorDirection`: normal / reversed, a reported string "back" is reversed
    TubularMotorDirection,
    /// `localTemperatureCalibration`: 12 bit two's complement
    LocalTemperatureCalibration,
    /// `thermostatScheduleDayMultiDP` / `...WithDayNumber(day, transitions)`: "HH:MM/T.T" * n,
    /// raw `[day (0), hour, minute, temperature * 10 (u16 BE)] * n`
    ScheduleDay {
        day: u8,
        transitions: usize,
    },
    /// `thermostatSystemModeAndPreset(toKey)`: one datapoint for `preset` and `system_mode`
    SystemModeAndPreset {
        to_preset: bool,
    },
    /// `tv02Preset()`
    Tv02Preset,
    /// `errorOrBatteryLow`: battery low when 1, the value published as `error` first
    ErrorOrBatteryLow,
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
            "scale0_254to0_1000" => Self::Scale([0.0, 254.0, 0.0, 1000.0]),
            "scale0_1to0_1000" => Self::Scale([0.0, 1.0, 0.0, 1000.0]),
            "multiplyBy10" => Self::MultiplyBy(10.0),
            "divideBy10FromOnly" => Self::DivideByFromOnly(10.0),
            "twosComplement8Bit" => Self::TwosComplement {
                bits: 8,
                scale: 1.0,
            },
            "twosComplement8BitScaled10x" => Self::TwosComplement {
                bits: 8,
                scale: 10.0,
            },
            "onOffNotStrict" => Self::OnOffNotStrict,
            "phaseVariant1" => Self::PhaseVariant(1),
            "phaseVariant2" => Self::PhaseVariant(2),
            "phaseVariant3" => Self::PhaseVariant(3),
            "power" => Self::Power,
            "plus1" => Self::Plus1,
            "utf16BEHexString" => Self::Utf16BeHex,
            "coverPosition" => Self::CoverPosition { inverted: false },
            "coverPositionInverted" => Self::CoverPosition { inverted: true },
            "setLimit" => Self::SetLimit,
            "tubularMotorDirection" => Self::TubularMotorDirection,
            "localTemperatureCalibration" => Self::LocalTemperatureCalibration,
            "errorOrBatteryLow" => Self::ErrorOrBatteryLow,
            "thermostatScheduleDayMultiDP" => Self::ScheduleDay {
                day: 0,
                transitions: 4,
            },
            other => return super::value_lookups::named_lookup(other).map(lookup),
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
                | Self::Static(_)
                | Self::ErrorOrBatteryLow
                | Self::PhaseVariant(_)
                | Self::Power
        )
    }

    /// `from(value, meta)`: the state value of a datapoint value (`getDataValue`).
    pub fn decode(&self, v: &Json, meta: &Meta) -> Result<Converted> {
        Ok(match self {
            Self::Raw => v.clone().into(),
            Self::TrueFalse(t) => json!(v.as_f64() == Some(*t)).into(),
            Self::TrueFalseInvert => json!(!js::truthy(v)).into(),
            Self::Fault => json!(js::truthy(v)).into(),
            Self::Lookup(table) => lookup_from(table, v)?.into(),
            Self::DivideBy(n) => number_json(js::number(v) / n).into(),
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
                value: json!(if js::truthy(v) { "ON" } else { "OFF" }),
                extra: Map::from_iter([("switch_states".to_string(), json!("idle"))]),
            },
            Self::CycleSchedule => cycle_schedule(&bytes(v)).into(),
            Self::InchingSwitch2 => inching_from(&bytes(v))?.into(),
            Self::Scale([a, b, c, d]) => {
                number_json(map_number_range(js::number(v), *c, *d, *a, *b, 0)).into()
            }
            Self::MultiplyBy(n) => number_json(js::number(v) * n).into(),
            Self::DivideByFromOnly(n) => number_json(js::number(v) / n).into(),
            Self::TwosComplement { bits, scale } => {
                let (n, limit) = (js::number(v), f64::from(2u32.pow(bits - 1)));
                let signed = if n >= limit {
                    n - f64::from(2u32.pow(*bits))
                } else {
                    n
                };
                number_json(signed / scale).into()
            }
            Self::Static(value) => value.clone().into(),
            Self::OnOffNotStrict => json!(if js::truthy(v) { "ON" } else { "OFF" }).into(),
            Self::PhaseVariant(n) => phase_variant(*n, &bytes(v)).into(),
            Self::Power => {
                let n = js::number(v);
                number_json(if n > f64::from(0x0fff_ffffu32) {
                    -(f64::from(0x1999_999cu32) - n)
                } else {
                    n
                })
                .into()
            }
            Self::Plus1 => number_json(js::number(v) + 1.0).into(),
            Self::HexUtf8 { .. } => json!(hex_utf8_decode(&js::string(v))).into(),
            Self::Utf16BeHex => json!(utf16_be_hex_decode(v)?).into(),
            Self::CoverPosition { inverted } => {
                let n = js::number(v);
                let position = if invert_cover(meta) != *inverted {
                    100.0 - n
                } else {
                    n
                };
                let state = if position == 0.0 { "CLOSE" } else { "OPEN" };
                Converted {
                    value: number_json(position),
                    extra: Map::from_iter([("state".to_string(), json!(state))]),
                }
            }
            Self::SetLimit => v.clone().into(),
            Self::LocalTemperatureCalibration => {
                let n = js::number(v);
                number_json(if n > 4000.0 { n - 4096.0 } else { n }).into()
            }
            Self::ScheduleDay { transitions, .. } => {
                json!(schedule_from(&bytes(v), *transitions)).into()
            }
            Self::SystemModeAndPreset { .. } => system_mode_and_preset_from(v)?.into(),
            Self::ErrorOrBatteryLow => Converted {
                value: json!(v.as_f64() == Some(1.0)),
                extra: Map::from_iter([("error".to_string(), v.clone())]),
            },
            Self::Tv02Preset => json!(match js::number(v) {
                0.0 => "auto",
                1.0 => "manual",
                // 2 and 3 are holiday
                _ => "holiday",
            })
            .into(),
            Self::TubularMotorDirection => {
                if v.is_number() {
                    lookup_from(&tubular_direction(), v)?.into()
                } else {
                    json!(if v.as_str() == Some("back") {
                        "reversed"
                    } else {
                        "normal"
                    })
                    .into()
                }
            }
        })
    }

    /// `to(value, meta)`: the datapoint value to send; `None` sends nothing (herdsman
    /// `undefined`, "conversion done inside converter").
    pub fn encode(&self, v: &Json, meta: &Meta) -> Result<Option<DpValue>> {
        Ok(Some(match self {
            Self::Raw => DpValue::from_json(v)?,
            Self::TrueFalseInvert => DpValue::Bool(!js::truthy(v)),
            Self::Lookup(table) => get_from_lookup(v, table)?.encode(),
            Self::DivideBy(n) => DpValue::Number(js::number(v) * n),
            Self::Threshold(t) => DpValue::Raw(t.encode(v, meta)?),
            Self::Command(kind) => return command_to(*kind, v, meta),
            Self::OnOffWithZeros | Self::OnOffFingerbot => match v.as_str() {
                Some("OFF") => DpValue::Bool(false),
                Some("ON") => DpValue::Bool(true),
                _ => return Ok(None),
            },
            Self::InchingSwitch2 => DpValue::Str(inching_to(v, meta)),
            Self::Scale([a, b, c, d]) => {
                DpValue::Number(map_number_range(js::number(v), *a, *b, *c, *d, 0))
            }
            Self::MultiplyBy(n) => DpValue::Number(js::number(v) / n),
            Self::DivideByFromOnly(_) => DpValue::from_json(v)?,
            Self::TwosComplement { bits, scale } => {
                let scaled = js::number(v) * scale;
                DpValue::Number(if scaled < 0.0 {
                    scaled + f64::from(2u32.pow(*bits))
                } else {
                    scaled
                })
            }
            Self::OnOffNotStrict => DpValue::Bool(v.as_str() == Some("ON")),
            Self::Plus1 => DpValue::Number(js::number(v) - 1.0),
            Self::CoverPosition { inverted } => {
                let n = js::number(v);
                DpValue::Number(if invert_cover(meta) != *inverted {
                    100.0 - n
                } else {
                    n
                })
            }
            Self::LocalTemperatureCalibration => {
                let n = js::number(v);
                DpValue::Number(if n < 0.0 { 4096.0 + n } else { n })
            }
            Self::ScheduleDay { day, transitions } => {
                let mut data = schedule_to(&js::string(v), *transitions)?;
                data[0] = *day;
                DpValue::Raw(data)
            }
            Self::SystemModeAndPreset { to_preset } => {
                let table: &[(&str, u8)] = if *to_preset {
                    &[("auto", 0), ("manual", 1), ("off", 2), ("on", 3)]
                } else {
                    &[("auto", 1), ("off", 2), ("heat", 3)]
                };
                DpValue::Enum(*get_from_lookup(v, table)?)
            }
            Self::Tv02Preset => DpValue::Enum(match v.as_str() {
                Some("auto") => 0,
                Some("manual") => 1,
                // https://github.com/Koenkk/zigbee2mqtt/issues/20486
                Some("holiday")
                    if meta.device.manuf_name.as_deref() == Some("_TZE200_mudxchsu") =>
                {
                    2
                }
                Some("holiday") => 3,
                _ => bail!("Unsupported preset '{}'", js::string(v)),
            }),
            Self::SetLimit => {
                if !js::truthy(v) {
                    bail!("Limit cannot be unset, use factory_reset");
                }
                DpValue::from_json(v)?
            }
            Self::TubularMotorDirection => get_from_lookup(v, &tubular_direction())?.encode(),
            Self::Utf16BeHex => DpValue::Str(
                js::string(v)
                    .trim()
                    .encode_utf16()
                    .map(|u| format!("{u:04x}"))
                    .collect(),
            ),
            Self::HexUtf8 { truncate } => {
                let s = js::string(v);
                let s = match truncate {
                    // `v.slice(0, len)` counts UTF-16 code units
                    Some(n) => {
                        String::from_utf16_lossy(&s.encode_utf16().take(*n).collect::<Vec<_>>())
                    }
                    None => s,
                };
                DpValue::Str(s.bytes().map(|b| format!("{b:04x}")).collect())
            }
            _ => bail!("No datapoint converter to set"),
        }))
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

/// `to` of the write-only datapoints.
fn command_to(kind: CommandKind, v: &Json, meta: &Meta) -> Result<Option<DpValue>> {
    Ok(match kind {
        CommandKind::Reset => (v.as_str() == Some("RESET")).then_some(DpValue::Bool(false)),
        CommandKind::Dismiss => (v.as_str() == Some("DISMISS")).then_some(DpValue::Enum(0)),
        CommandKind::Refresh => Some(DpValue::Bool(v.as_str() == Some("refresh"))),
        CommandKind::AutoAdjustment => Some(DpValue::Bool(v.as_str() == Some("START"))),
        CommandKind::EnergyBalanceAdd => Some(DpValue::Number(js::number(v) * 100.0)),
        CommandKind::SwitchStates => {
            match (v.as_str(), meta.state.get("state").and_then(Json::as_str)) {
                (Some("SWITCH"), Some("ON")) => Some(DpValue::Bool(false)),
                (Some("SWITCH"), Some("OFF")) => Some(DpValue::Bool(true)),
                _ => None,
            }
        }
    })
}

/// `phaseVariant1` (bytes 11..14), `phaseVariant2` (2 byte voltage, current and power) and
/// `phaseVariant3` (2 byte voltage, 3 byte current and power), big endian.
fn phase_variant(n: u8, b: &[u8]) -> Json {
    let at = |i: usize| f64::from(b.get(i).copied().unwrap_or(0));
    match n {
        1 => json!({
            "voltage": number_json((at(14) + at(13) * 256.0) / 10.0),
            "current": number_json((at(12) + at(11) * 256.0) / 1000.0),
        }),
        2 => json!({
            "voltage": number_json((at(1) + at(0) * 256.0) / 10.0),
            "current": number_json((at(4) + at(3) * 256.0) / 1000.0),
            "power": number_json(at(7) + at(6) * 256.0),
        }),
        _ => json!({
            "voltage": number_json((at(0) * 256.0 + at(1)) / 10.0),
            "current": number_json((at(2) * 65536.0 + at(3) * 256.0 + at(4)) / 1000.0),
            "power": number_json(at(5) * 65536.0 + at(6) * 256.0 + at(7)),
        }),
    }
}

/// `parseInt` of every 4 hex digits as a byte (`Uint8Array.from`: modulo 256, NaN 0), decoded
/// as UTF-8 with replacement characters (`TextDecoder`).
fn hex_utf8_decode(v: &str) -> String {
    let units: Vec<char> = v.chars().collect();
    let bytes: Vec<u8> = units
        .chunks(4)
        .map(|c| {
            let digits: String = c.iter().take_while(|d| d.is_ascii_hexdigit()).collect();
            u32::from_str_radix(&digits, 16).map_or(0, |n| (n % 256).to_le_bytes()[0])
        })
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// `utf16BEHexString.from`: `Buffer.from(hex, "hex")` (up to the first invalid pair),
/// `swap16()` (which throws for an odd byte count), UTF-16LE decoded and trimmed.
fn utf16_be_hex_decode(v: &Json) -> Result<String> {
    if !js::truthy(v) {
        return Ok(String::new());
    }
    let s = js::string(v);
    let s = s.trim();
    if !s.len().is_multiple_of(2) {
        return Ok(String::new());
    }
    let bytes: Vec<u8> = s
        .as_bytes()
        .chunks(2)
        .map_while(|p| u8::from_str_radix(std::str::from_utf8(p).ok()?, 16).ok())
        .collect();
    if !bytes.len().is_multiple_of(2) {
        bail!("Buffer size must be a multiple of 16-bits");
    }
    let units: Vec<u16> = bytes
        .chunks(2)
        .map(|p| u16::from_be_bytes([p[0], p[1]]))
        .collect();
    Ok(String::from_utf16_lossy(&units).trim().to_string())
}

/// The `invert_cover` option.
fn invert_cover(meta: &Meta) -> bool {
    meta.options.get("invert_cover").is_some_and(js::truthy)
}

/// The lookup of `tubularMotorDirection`.
fn tubular_direction() -> Vec<(String, LookupValue)> {
    vec![
        ("normal".into(), LookupValue::Enum(0)),
        ("reversed".into(), LookupValue::Enum(1)),
    ]
}

/// `thermostatScheduleDayMultiDPWithTransitionCount(n).from`
fn schedule_from(v: &[u8], transitions: usize) -> String {
    let at = |i: usize| v.get(i).map(|b| f64::from(*b));
    (0..transitions)
        .map(|k| {
            let i = 1 + 4 * k;
            let two = |x: Option<f64>| x.map_or_else(|| "NaN".to_string(), |n| format!("{n:02}"));
            let temp = match (at(i + 2), at(i + 3)) {
                (Some(h), Some(l)) => format!("{:.1}", (h * 256.0 + l) / 10.0),
                _ => "NaN".to_string(),
            };
            format!("{}:{}/{temp}", two(at(i)), two(at(i + 1)))
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// `thermostatScheduleDayMultiDPWithTransitionCount(n).to`: `[0, hour, minute, temp_hi, temp_lo] * n`
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "validated hours, minutes and temperatures (50..350)"
)]
fn schedule_to(v: &str, transitions: usize) -> Result<Vec<u8>> {
    let parts: Vec<&str> = v.split(' ').collect();
    if parts.len() != transitions {
        bail!("Invalid schedule: there should be {transitions} transitions");
    }
    let mut payload = vec![0];
    for t in parts {
        let Some((time, temp)) = t.split_once('/').filter(|(_, b)| !b.contains('/')) else {
            bail!("Invalid schedule: wrong transition format: {t}");
        };
        let (hour, min) = time.split_once(':').unwrap_or((time, ""));
        let int = |s: &str| js::parse_float(&json!(s)).trunc();
        let (hour, min) = (int(hour), int(min));
        let temperature = (js::parse_float(&json!(temp)) * 10.0).floor();
        let bad = |x: f64, lo: f64, hi: f64| x.is_nan() || x < lo || x > hi;
        if bad(hour, 0.0, 24.0) || bad(min, 0.0, 60.0) || bad(temperature, 50.0, 350.0) {
            bail!("Invalid hour, minute or temperature of: {t}");
        }
        let temperature = temperature as u16;
        payload.extend([hour as u8, min as u8]);
        payload.extend(temperature.to_be_bytes());
    }
    Ok(payload)
}

/// `thermostatSystemModeAndPreset.from`: `{preset, system_mode}`; unknown values are left out.
fn system_mode_and_preset_from(v: &Json) -> Result<Json> {
    let n = assert_number(v, Some("system_mode"))?;
    // a lookup by a non-integer index finds nothing
    let i = if n.fract() == 0.0 && n >= 0.0 {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "checked above"
        )]
        let i = n as usize;
        i
    } else {
        usize::MAX
    };
    let preset = ["auto", "manual", "off", "on"].get(i);
    let system_mode = ["auto", "auto", "off", "heat"].get(i);
    let mut out = Map::new();
    if let Some(p) = preset {
        out.insert("preset".into(), json!(p));
    }
    if let Some(m) = system_mode {
        out.insert("system_mode".into(), json!(m));
    }
    Ok(Json::Object(out))
}
