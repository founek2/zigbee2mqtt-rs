//! herdsman `tuya.valueConverter.threshold` / `threshold_2` / `threshold_3`: breaker thresholds of
//! Tuya circuit breakers, in 4 byte slots (id, protection on / off, uint16 value).

use anyhow::{Result, bail};
use serde_json::{Map, Value as Json, json};

use crate::devices::SetMeta;
use crate::devices::utils::{get_from_lookup, not_a_number, to_number};
use protocol::js::buffer::{Endian, IntFormat, write_int};
use protocol::types::OnOff;

/// An alarm of a breaker datapoint: its id, its name (`<name>_breaker` / `<name>_threshold`)
/// and its slot when written (bytes `4 * slot ..`).
struct Alarm {
    id: u8,
    name: &'static str,
    slot: usize,
}

const fn alarm(id: u8, name: &'static str, slot: usize) -> Alarm {
    Alarm { id, name, slot }
}

const ALARMS_2: &[Alarm] = &[
    alarm(3, "overload", 0),
    alarm(4, "leakage", 1),
    alarm(5, "high_temperature", 2),
];

const ALARMS_3: &[Alarm] = &[
    alarm(1, "over_current", 0),
    alarm(3, "over_voltage", 1),
    alarm(4, "under_voltage", 2),
    alarm(8, "insufficient_balance", 3),
];

/// The breaker converters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Breakers {
    /// `threshold` (read only): two thresholds, `threshold_<n>` / `_protection` / `_value`
    Threshold,
    /// `threshold_2`: overload, leakage and high temperature (dp 17)
    Threshold2,
    /// `threshold_3`: over current, over / under voltage and insufficient balance (dp 18)
    Threshold3,
}

impl Breakers {
    fn alarms(self) -> &'static [Alarm] {
        match self {
            Self::Threshold => &[],
            Self::Threshold2 => ALARMS_2,
            Self::Threshold3 => ALARMS_3,
        }
    }

    /// `from`: the state of a raw datapoint. Missing bytes read as 0 (`undefined | 0`), an
    /// unknown flag or state leaves its property out (`undefined`).
    pub fn parse(self, b: &[u8]) -> Map<String, Json> {
        let byte = |i: usize| b.get(i).copied();
        let value = |i: usize| {
            json!(u16::from(byte(i + 1).unwrap_or(0)) | (u16::from(byte(i).unwrap_or(0)) << 8))
        };
        let on_off = |i: usize| match byte(i) {
            Some(f @ (0 | 1)) => Some(Json::from(OnOff::from(f == 1))),
            _ => None,
        };
        let mut result = Map::new();
        let mut put = |k: String, v: Option<Json>| match v {
            Some(v) => {
                result.insert(k, v);
            }
            None => {
                result.remove(&k);
            }
        };
        if self == Self::Threshold {
            for (n, i) in [(1, 0), (2, 4)] {
                let state = match byte(i) {
                    Some(0) => Some("not_set"),
                    Some(1) => Some("over_current_threshold"),
                    Some(3) => Some("over_voltage_threshold"),
                    _ => None,
                };
                put(format!("threshold_{n}_protection"), on_off(i + 1));
                put(format!("threshold_{n}"), state.map(Json::from));
                put(format!("threshold_{n}_value"), Some(value(i + 2)));
            }
            return result;
        }
        for i in (0..b.len()).step_by(4) {
            if let Some(a) = self.alarms().iter().find(|a| a.id == b[i]) {
                put(format!("{}_breaker", a.name), on_off(i + 1));
                put(format!("{}_threshold", a.name), Some(value(i + 2)));
            }
        }
        result
    }

    /// `to`: the raw datapoint for the first alarm the message changes (herdsman checks the
    /// message, not the key it was called for), the other half of the alarm from the state;
    /// `None` when the message changes none.
    pub fn encode(self, set: &SetMeta) -> Result<Option<Vec<u8>>> {
        for a in self.alarms() {
            let breaker = format!("{}_breaker", a.name);
            let threshold = format!("{}_threshold", a.name);
            let truthy = |k: &str| set.message.get(k).is_some_and(protocol::js::truthy);
            // threshold_2 checks overload_breaker before overload_threshold, all others the
            // threshold first
            let breaker_first = self == Self::Threshold2 && a.slot == 0;
            let changed = if breaker_first {
                [&breaker, &threshold].into_iter().find(|k| truthy(k))
            } else {
                [&threshold, &breaker].into_iter().find(|k| truthy(k))
            };
            let Some(changed) = changed else {
                continue;
            };
            // the changed half from the message, the other one from the state
            let pick = |k: &String| {
                if k == changed {
                    set.message.get(k.as_str()).cloned()
                } else {
                    set.meta.state.get(k.as_str()).cloned()
                }
            };
            let flag = self.flag(pick(&breaker).as_ref())?;
            let value = match pick(&threshold) {
                Some(v) => to_number(&v, Some(&threshold))?,
                None => return Err(not_a_number("undefined", "undefined", Some(&threshold))),
            };
            return Ok(Some(slot_bytes(a, flag, value)?));
        }
        Ok(None)
    }

    /// `getFromLookup(state, {on: 1, off: 0})`; `threshold_3` falls back to 0 for an unknown
    /// string or number.
    fn flag(self, state: Option<&Json>) -> Result<u8> {
        let Some(state) = state else {
            bail!("Expected string or number, got: undefined");
        };
        let lookup = [("on", 1), ("off", 0)];
        match get_from_lookup(state, &lookup) {
            Ok(v) => Ok(*v),
            Err(_) if self == Self::Threshold3 && (state.is_string() || state.is_number()) => Ok(0),
            Err(e) => Err(e),
        }
    }
}

/// Slot 0 is `Buffer.from([id, flag, 0, value])` (the value as one byte), the others are
/// `Buffer.alloc(4 * (slot + 1))` with `id`, `flag` and `writeUInt16BE(value)` in the last slot.
fn slot_bytes(a: &Alarm, flag: u8, value: f64) -> Result<Vec<u8>> {
    if a.slot == 0 {
        // a `Uint8Array` element: `ToUint32(value) % 256`
        return Ok(vec![
            a.id,
            flag,
            0,
            protocol::js::to_uint32(value).to_le_bytes()[0],
        ]);
    }
    let offset = 4 * a.slot;
    let mut buf = vec![0; offset + 4];
    buf[offset] = a.id;
    buf[offset + 1] = flag;
    let at = i64::try_from(offset + 2).expect("a slot offset is small");
    write_int(
        &mut buf,
        &json!(value),
        at,
        IntFormat::unsigned(2, Endian::Big),
    )?;
    Ok(buf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_like_herdsman() {
        assert_eq!(
            Json::Object(Breakers::Threshold.parse(&[1, 1, 0, 63, 3, 0, 1, 20])),
            json!({"threshold_1_protection": "ON", "threshold_1": "over_current_threshold",
                   "threshold_1_value": 63, "threshold_2_protection": "OFF",
                   "threshold_2": "over_voltage_threshold", "threshold_2_value": 276})
        );
        // a short datapoint: missing bytes are 0, unknown entries left out
        assert_eq!(
            Json::Object(Breakers::Threshold.parse(&[2, 1])),
            json!({"threshold_1_protection": "ON", "threshold_1_value": 0, "threshold_2_value": 0})
        );
        assert_eq!(
            Json::Object(Breakers::Threshold2.parse(&[3, 1, 0, 40, 4, 0, 0, 30, 9, 1, 0, 1])),
            json!({"overload_breaker": "ON", "overload_threshold": 40,
                   "leakage_breaker": "OFF", "leakage_threshold": 30})
        );
        assert_eq!(
            Json::Object(Breakers::Threshold3.parse(&[8, 1, 1, 0])),
            json!({"insufficient_balance_breaker": "ON", "insufficient_balance_threshold": 256})
        );
    }
}
