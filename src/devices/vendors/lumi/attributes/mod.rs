//! herdsman `lumi.numericAttributes2Payload`: the numbered attributes Lumi devices report in
//! `genBasic` `0xFF01` / `0xFF02` structs, `manuSpecificLumi` attributes and the `0x00F7` struct.
//!
//! A large switch on the attribute key, often depending on the model. A lookup that misses throws
//! in herdsman (`getFromLookup`), which fails the whole conversion: [`numeric_attributes`] returns
//! an error then, and the converter publishes nothing.
//!
//! Not ported yet (covers, a later phase): the curtain keys (107 and 1032 - 1065 of ZNCLBL01LM /
//! ZNJLBL01LM, with ZNCLBL01LM's position bookkeeping, and 1025), the firmware version overwrite
//! of keys 13 / 238 (ZNCLBL01LM, PS-S04D) and CTP-R01's pending operation mode switch of key 247
//! (only its lookup of the reported mode is ported).

use anyhow::{Result, anyhow};
use serde_json::{Map, Value as Json, json};

use super::buffer::buffer_to_data_object;
use sensors::{config_keys, key_100, power_keys, state_keys};
use switches::switch_keys;

mod sensors;
mod switches;
use crate::devices::converters::VoltageToPercentage;
use crate::devices::utils::{assert_number, get_from_lookup};
use crate::devices::{Meta, Payload, ZclMessage, number_json};

/// What the conversion depends on besides the data.
pub(super) struct Cx<'a> {
    pub model: &'a str,
    /// `model.meta.battery.voltageToPercentage`
    pub voltage: Option<VoltageToPercentage>,
    pub msg: &'a ZclMessage,
    pub meta: &'a Meta<'a>,
}

impl Cx<'_> {
    pub(super) fn is(&self, models: &[&str]) -> bool {
        models.contains(&self.model)
    }
}

/// `numericAttributes2Payload(msg, meta, model, options, dataObject)`
pub(super) fn numeric_attributes(cx: &Cx, data: &Map<String, Json>) -> Result<Payload> {
    let mut p = Payload::new();
    for (key, value) in data {
        let Ok(k) = key.parse::<u32>() else {
            named_key(cx, key, value, &mut p)?;
            continue;
        };
        match k {
            0..=17 => basic_keys(cx, k, value, &mut p)?,
            100 => key_100(cx, value, &mut p)?,
            101..=107 => state_keys(cx, k, value, &mut p)?,
            149..=166 => power_keys(cx, k, value, &mut p)?,
            238..=338 => config_keys(cx, k, value, &mut p)?,
            512..=1300 => switch_keys(cx, k, value, &mut p)?,
            65281 => {
                let inner = value.as_object().cloned().unwrap_or_default();
                p.extend(numeric_attributes(cx, &inner)?);
            }
            65282 => key_65282(cx, value, &mut p)?,
            _ => {}
        }
    }
    Ok(p)
}

/// `value === 1`
pub(super) fn one(v: &Json) -> bool {
    v.as_f64() == Some(1.0)
}

pub(super) fn on_off(v: &Json) -> Json {
    json!(if one(v) { "ON" } else { "OFF" })
}

/// A lookup table with numeric keys and name values (`{1: "low", 2: "medium"}`).
pub(super) fn names(pairs: &[(i64, &str)]) -> Vec<(i64, Json)> {
    pairs.iter().map(|(k, v)| (*k, json!(v))).collect()
}

pub(super) fn sensitivity() -> Vec<(i64, Json)> {
    names(&[(1, "low"), (2, "medium"), (3, "high")])
}

/// `isValidBatteryVoltageRange(options.battery_voltage_range)`: the device option overriding
/// the definition's voltage range.
pub(super) fn option_voltage_range(meta: &Meta) -> Option<VoltageToPercentage> {
    let r = meta.options.get("battery_voltage_range")?;
    let (min, max) = (r.get("min")?.as_f64()?, r.get("max")?.as_f64()?);
    (min < max).then_some(VoltageToPercentage::Range(min, max))
}

fn battery_from_voltage(cx: &Cx, voltage: f64, options_range: bool) -> Option<Json> {
    let curve = cx.voltage?;
    let range = options_range
        .then(|| option_voltage_range(cx.meta))
        .flatten();
    Some(json!(range.unwrap_or(curve).percentage(voltage)))
}

fn basic_keys(cx: &Cx, k: u32, v: &Json, p: &mut Payload) -> Result<()> {
    match k {
        0 => {
            p.insert("detection_period".into(), v.clone());
        }
        1 => {
            p.insert("voltage".into(), v.clone());
            if cx.voltage.is_some() {
                let voltage = assert_number(v, None)?;
                if let Some(b) = battery_from_voltage(cx, voltage, true) {
                    p.insert("battery".into(), b);
                }
            }
        }
        2 if cx.is(&["JT-BZ-01AQ/A"]) => {
            p.insert(
                "power_outage_count".into(),
                number_json(assert_number(v, None)? - 1.0),
            );
        }
        // constant 25 °C on these, ignored (zigbee2mqtt#11126, herdsman#3585, zigbee2mqtt#13253)
        3 if cx.is(&[
            "WXCJKG11LM",
            "WXCJKG12LM",
            "WXCJKG13LM",
            "MCCGQ13LM",
            "MCCGQ14LM",
            "GZCGQ01LM",
            "JY-GZ-01AQ",
            "CTP-R01",
        ]) => {}
        3 => {
            p.insert(
                "device_temperature".into(),
                number_json(assert_number(v, None)?),
            );
        }
        4 if cx.is(&[
            "WS-USC01",
            "WS-USC02",
            "WS-EUK01",
            "WS-EUK02",
            "QBKG27LM",
            "QBKG28LM",
            "QBKG29LM",
            "QBKG25LM",
            "QBKG38LM",
            "QBKG39LM",
            "ZNQBKG42LM",
            "ZNQBKG43LM",
            "ZNQBKG44LM",
            "ZNQBKG45LM",
        ]) =>
        {
            let mode =
                get_from_lookup(v, &names(&[(4, "anti_flicker_mode"), (1, "quick_mode")]))?.clone();
            p.insert("mode_switch".into(), mode);
        }
        5 => {
            p.insert(
                "power_outage_count".into(),
                number_json(assert_number(v, None)? - 1.0),
            );
        }
        6 if cx.is(&["MCCGQ11LM", "SJCGQ11LM"]) => {
            // random values above 16 bit come through other Lumi routers: keep the last 4 hex
            // digits (`parseInt(count.toString(16).slice(-4), 16)`)
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a counter"
            )]
            let count = (assert_number(v, None)? as u64) & 0xffff;
            p.insert("trigger_count".into(), json!(count as i64 - 1));
        }
        10 if cx.is(&["SSM-U01", "DLKZMK11LM", "SSM-U02", "DLKZMK12LM"])
            && (one(v) || v.as_f64() == Some(2.0)) =>
        {
            let t = get_from_lookup(v, &names(&[(1, "toggle"), (2, "momentary")]))?.clone();
            p.insert("switch_type".into(), t);
        }
        11 if cx.is(&["RTCGQ11LM"]) => {
            p.insert("illuminance".into(), number_json(assert_number(v, None)?));
        }
        _ => {}
    }
    Ok(())
}

/// The numbered attributes of a `0x00F7` struct.
pub(super) fn struct_247(v: &Json) -> Result<Map<String, Json>> {
    let bytes: Vec<u8> = match v {
        Json::Array(a) => a
            .iter()
            .filter_map(|b| b.as_u64().and_then(|b| u8::try_from(b).ok()))
            .collect(),
        _ => vec![],
    };
    buffer_to_data_object(&bytes).ok_or_else(|| anyhow!("The value of \"offset\" is out of range."))
}

/// herdsman `numericAttributes2Lookup`: the attributes with the `0x00F7` and `0xFF01` structs
/// flattened into them.
pub(super) fn numeric_attributes_lookup(data: &Map<String, Json>) -> Result<Map<String, Json>> {
    let mut out = Map::new();
    for (key, value) in data {
        match key.as_str() {
            "247" => out.extend(numeric_attributes_lookup(&struct_247(value)?)?),
            "65281" => {
                let inner = value.as_object().cloned().unwrap_or_default();
                out.extend(numeric_attributes_lookup(&inner)?);
            }
            _ => {
                out.insert(key.clone(), value.clone());
            }
        }
    }
    Ok(out)
}

/// `0x00F7`: a struct of further numbered attributes.
pub(super) fn key_247(cx: &Cx, v: &Json, p: &mut Payload) -> Result<()> {
    let data = struct_247(v)?;
    if cx.is(&["CTP-R01"]) {
        let mode = data.get("155").unwrap_or(&Json::Null);
        let m = get_from_lookup(mode, &names(&[(0, "action_mode"), (1, "scene_mode")]))?.clone();
        p.insert("operation_mode".into(), m);
    }
    p.extend(numeric_attributes(cx, &data)?);
    Ok(())
}

/// `0xFF02`: a struct whose element 1 is the voltage and element 4 the power outage count.
fn key_65282(cx: &Cx, v: &Json, p: &mut Payload) -> Result<()> {
    let element = |i: usize| -> Result<&Json> {
        v.get(i)
            .and_then(|e| e.get("elmVal"))
            .ok_or_else(|| anyhow!("Cannot read properties of undefined (reading 'elmVal')"))
    };
    let voltage = element(1)?.clone();
    p.insert("voltage".into(), voltage.clone());
    if cx.voltage.is_some()
        && let Some(b) = battery_from_voltage(cx, assert_number(&voltage, None)?, false)
    {
        p.insert("battery".into(), b);
    }
    p.insert(
        "power_outage_count".into(),
        number_json(assert_number(element(4)?, None)? - 1.0),
    );
    Ok(())
}

fn named_key(cx: &Cx, key: &str, v: &Json, p: &mut Payload) -> Result<()> {
    if key == "mode" {
        let n = assert_number(v, None)?;
        // `["command", "event"][value]`: anything else is undefined and left out
        let name = match n {
            0.0 => Some("command"),
            1.0 => Some("event"),
            _ => None,
        };
        if let Some(name) = name {
            let prop = if cx.model == "KD-R01D" {
                "event_mode"
            } else {
                "operation_mode"
            };
            p.insert(prop.into(), json!(name));
        }
    }
    // modelId, illuminance, displayUnit, airQuality: known and ignored
    Ok(())
}
