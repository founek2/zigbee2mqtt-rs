//! SNZB-02DR2 remote sources (herdsman `sonoffExtend.snzb02dr2RemoteSource`): up to two remote
//! temperature and humidity readings shown on the display, written as a TLV list in the ZCL
//! ARRAY attribute 0x601E, enabled by the status attribute 0x600E.
//!
//! The device rejects items with INVALID_VALUE once it has gone back to "unbound" while the cached
//! status still says "using"; the write is then repeated after enabling the status, with every
//! cached item. Firmware before 1.0.5 answers UNSUPPORTED_ATTRIBUTE.

use std::sync::Arc;

use anyhow::{Result, anyhow, bail};
use serde_json::{Value as Json, json};

use crate::devices::converters::fz;
use crate::devices::exposes::{Expose, access};
use crate::devices::utils::{assert_number, assert_string};
use crate::devices::{
    Action, Extend, GetImpl, MessageType, Payload, SetImpl, SetResult, ToZigbee, ZclAction,
    number_json, precision_round,
};
use crate::js;
use crate::protocol::zcl::dt;

const CLUSTER: &str = "customSonoffSnzb02dr2";
/// `temperatureSensorSelect`: the overall remote source status
const STATUS_ATTRIBUTE: &str = "24590";
/// `remoteSourceItems`
const ITEMS_ATTRIBUTE: &str = "24606";
const TEMPERATURE: u8 = 0x00;
const HUMIDITY: u8 = 0x01;
const TEMPERATURE_RANGE: (f64, f64) = (-20.0, 60.0);
const HUMIDITY_RANGE: (f64, f64) = (0.0, 99.9);
/// `snzb02dr2SensorStateLookup`
const ITEM_STATES: [&str; 4] = ["unbound", "online", "offline", "restored"];
const ONLINE: u8 = 1;
const RESTORED: u8 = 3;
/// `snzb02dr2StatusLookup`
const STATUSES: [&str; 3] = ["unbound", "using", "offline"];
const USING: u8 = 1;
/// The ZCL status codes the device answers a rejected write with.
const UNSUPPORTED_ATTRIBUTE: u8 = 0x86;
const INVALID_VALUE: u8 = 0x87;

/// One remote source item: what it measures, which source, its state and the raw value.
#[derive(Clone, Debug, PartialEq)]
struct Item {
    kind: u8,
    id: u8,
    state: u8,
    value: Option<[u8; 2]>,
}

/// `snzb02dr2RemoteSourceItemDefinitions`: (type, id, value key)
const DEFINITIONS: [(u8, u8, &str); 4] = [
    (TEMPERATURE, 0, "source_1_temperature"),
    (TEMPERATURE, 1, "source_2_temperature"),
    (HUMIDITY, 0, "source_1_humidity"),
    (HUMIDITY, 1, "source_2_humidity"),
];

fn index_of(names: &[&str], name: &str) -> Option<u8> {
    names
        .iter()
        .zip(0u8..)
        .find(|(n, _)| **n == name)
        .map(|(_, i)| i)
}

/// `buildSonoffSnzb02dr2RemoteSourceElements`: the UINT8 elements of the ARRAY value.
fn build_elements(items: &[Item]) -> Result<Vec<u8>> {
    if items.is_empty() || items.len() > 4 {
        bail!("Invalid remote source SensorCount: {}", items.len());
    }
    for (i, item) in items.iter().enumerate() {
        if items[..i]
            .iter()
            .any(|o| (o.kind, o.id) == (item.kind, item.id))
        {
            bail!(
                "Duplicate remote source item (type={}, id={})",
                item.kind,
                item.id
            );
        }
    }
    let value_len = |i: &Item| if i.value.is_some() { 2u8 } else { 0 };
    let tlv_length = 1 + items.iter().map(|i| 4 + value_len(i)).sum::<u8>();
    let count = u8::try_from(items.len()).expect("at most 4 items, checked above");
    let mut elements = vec![0x01, 0x01, 0x00, 0x03, tlv_length, count];
    for item in items {
        elements.extend([item.kind, item.id, item.state, value_len(item)]);
        elements.extend(item.value.iter().flatten());
    }
    Ok(elements)
}

/// `parseSonoffSnzb02dr2RemoteSourceElements`: `None` for anything malformed.
fn parse_elements(elements: &Json) -> Option<Vec<Item>> {
    let bytes: Vec<u8> = elements
        .as_array()?
        .iter()
        .map(|v| v.as_u64().and_then(|b| u8::try_from(b).ok()))
        .collect::<Option<_>>()?;
    let header_ok = bytes.len() >= 6
        && bytes[..4] == [0x01, 0x01, 0x00, 0x03]
        && usize::from(bytes[4]) + 5 == bytes.len();
    if !header_ok || bytes[5] > 4 {
        return None;
    }
    let mut items: Vec<Item> = vec![];
    let mut offset = 6;
    for _ in 0..bytes[5] {
        let [kind, id, state, len] = *bytes.get(offset..offset + 4)? else {
            return None;
        };
        if kind > HUMIDITY || id > 1 || state > RESTORED || (len != 0 && len != 2) {
            return None;
        }
        if items.iter().any(|i| (i.kind, i.id) == (kind, id)) {
            return None;
        }
        offset += 4;
        let value = match len {
            2 => Some([*bytes.get(offset)?, *bytes.get(offset + 1)?]),
            _ => None,
        };
        if kind == HUMIDITY && value.is_some_and(|v| u16::from_le_bytes(v) > 10000) {
            return None;
        }
        offset += usize::from(len);
        items.push(Item {
            kind,
            id,
            state,
            value,
        });
    }
    (offset == bytes.len()).then_some(items)
}

/// `encodeRemoteSourceValue`: hundredths, little endian, within the range of the measurement.
fn encode_value(kind: u8, value: &Json, key: &str) -> Result<[u8; 2]> {
    let raw = js::math_round(assert_number(value, Some(key))? * 100.0);
    let ((min, max), what) = if kind == TEMPERATURE {
        (TEMPERATURE_RANGE, "temperature")
    } else {
        (HUMIDITY_RANGE, "humidity")
    };
    if raw < min * 100.0 || raw > max * 100.0 {
        bail!(
            "Invalid {key}: {what} must be between {} and {}",
            js::number_to_string(min),
            js::number_to_string(max)
        );
    }
    let [lo, hi, ..] = js::to_int32(raw).to_le_bytes();
    Ok([lo, hi])
}

/// `buildCachedRemoteSourceSnapshot`: `overrides`, then every other bound item of the state.
fn snapshot(state: &Payload, overrides: &[Item]) -> Result<Vec<Item>> {
    let mut items = overrides.to_vec();
    for (kind, id, key) in DEFINITIONS {
        if overrides.iter().any(|o| (o.kind, o.id) == (kind, id)) {
            continue;
        }
        let cached = state.get(key).filter(|v| v.is_number());
        let item_state = match state.get(&format!("{key}_state")) {
            Some(Json::String(s)) => index_of(&ITEM_STATES, s),
            _ => cached.map(|_| ONLINE),
        };
        let Some(item_state) = item_state.filter(|s| *s != 0) else {
            continue;
        };
        let value = match cached {
            Some(v) if item_state == ONLINE || item_state == RESTORED => {
                Some(encode_value(kind, v, key)?)
            }
            _ => None,
        };
        items.push(Item {
            kind,
            id,
            state: item_state,
            value,
        });
    }
    Ok(items)
}

fn write_status(status: u8) -> Action {
    Action::Zcl(ZclAction::write(
        CLUSTER,
        vec![(STATUS_ATTRIBUTE.into(), Some(dt::UINT8), json!(status))],
    ))
}

fn write_items(items: &[Item]) -> Result<Action> {
    let value = json!({"elementType": dt::UINT8, "elements": build_elements(items)?});
    Ok(Action::Zcl(ZclAction::write(
        CLUSTER,
        vec![(ITEMS_ATTRIBUTE.into(), Some(dt::ARRAY), value)],
    )))
}

fn read() -> Action {
    Action::Zcl(ZclAction::read(
        CLUSTER,
        [STATUS_ATTRIBUTE, ITEMS_ATTRIBUTE],
    ))
}

/// Actions that fail with `e` when they run (an error herdsman throws only on that path).
fn deferred(r: Result<Vec<Action>>) -> Vec<Action> {
    r.unwrap_or_else(|e| vec![Action::Fail(e.to_string())])
}

/// `writeRemoteSource`: enables the status first unless the state says it is enabled; a
/// rejected write with a stale "using" state is repeated with the status enabled.
fn write_remote_source(state: &Payload, items: &[Item]) -> Result<Vec<Action>> {
    let status = state.get("remote_source_status").and_then(Json::as_str);
    let gate_enabled = !matches!(status, Some("using" | "offline"));
    let unsupported = (
        UNSUPPORTED_ATTRIBUTE,
        vec![Action::Fail(
            "The device rejected remote source attribute 0x601E: firmware 1.0.5 or later is required. Update the device via OTA and retry.".into(),
        )],
    );
    if gate_enabled {
        let all = snapshot(state, items)?;
        return Ok(vec![
            write_status(USING),
            Action::OnStatus {
                actions: vec![write_items(&all)?],
                on_status: vec![unsupported],
            },
        ]);
    }
    let restore = deferred(
        snapshot(state, items).and_then(|all| Ok(vec![write_status(USING), write_items(&all)?])),
    );
    Ok(vec![Action::OnStatus {
        actions: vec![write_items(items)?],
        on_status: vec![(INVALID_VALUE, restore), unsupported],
    }])
}

fn set_status(value: &Json, state: &Payload) -> Result<SetResult> {
    let key = "remote_source_status";
    let name = assert_string(value, Some(key))?;
    let status = index_of(&STATUSES, name)
        .ok_or_else(|| anyhow!("Invalid {key}: expected one of {}", STATUSES.join(", ")))?;
    let mut out = Payload::new();
    let mut actions = vec![write_status(status)];
    if status == USING {
        let items = snapshot(state, &[])?;
        if !items.is_empty() {
            actions.push(write_items(&items)?);
        }
        out.insert(key.into(), json!("using"));
    } else {
        out.insert(key.into(), value.clone());
        if status == 0 {
            for (_, _, k) in DEFINITIONS {
                out.insert(format!("{k}_state"), json!("unbound"));
                out.insert(k.into(), Json::Null);
            }
        }
    }
    actions.push(read());
    Ok(SetResult {
        actions,
        state: out,
    })
}

fn set_source(key: &str, value: &Json, state: &Payload) -> Result<SetResult> {
    let id = u8::from(!key.contains("source_1"));
    let kind = if key.contains("temperature") {
        TEMPERATURE
    } else {
        HUMIDITY
    };
    let measurement = if kind == TEMPERATURE {
        "temperature"
    } else {
        "humidity"
    };
    let value_key = format!("source_{}_{measurement}", id + 1);
    let state_key = format!("{value_key}_state");
    let mut out = Payload::new();
    let item = if key == value_key {
        assert_number(value, Some(key))?;
        out.insert(key.into(), value.clone());
        out.insert(state_key, json!("online"));
        Item {
            kind,
            id,
            state: ONLINE,
            value: Some(encode_value(kind, value, key)?),
        }
    } else if key == state_key {
        let name = assert_string(value, Some(key))?;
        let item_state = index_of(&ITEM_STATES, name)
            .ok_or_else(|| anyhow!("Invalid {key}: expected one of {}", ITEM_STATES.join(", ")))?;
        if item_state == 0 {
            out.insert(value_key, Json::Null);
        }
        out.insert(key.into(), value.clone());
        Item {
            kind,
            id,
            state: item_state,
            value: None,
        }
    } else {
        bail!("Unsupported SNZB-02DR2 remote source key: {key}");
    };
    let mut actions = write_remote_source(state, std::slice::from_ref(&item))?;
    actions.push(read());
    if item.state == ONLINE || item.state == RESTORED {
        out.insert("remote_source_status".into(), json!("using"));
    }
    Ok(SetResult {
        actions,
        state: out,
    })
}

/// The payload of a report / read of the remote source attributes.
fn convert(data: &Payload) -> Option<Payload> {
    let mut out = Payload::new();
    if let Some(status) = data
        .get("temperatureSensorSelect")
        .and_then(Json::as_u64)
        .and_then(|s| STATUSES.get(usize::try_from(s).ok()?))
    {
        out.insert("remote_source_status".into(), json!(status));
    }
    match data.get("remoteSourceItems").map(parse_elements) {
        Some(Some(items)) if items.is_empty() => {
            // with a just enabled status the empty list only means nothing is written yet
            out.entry("remote_source_status")
                .or_insert_with(|| json!("unbound"));
            for (_, _, k) in DEFINITIONS {
                out.insert(format!("{k}_state"), json!("unbound"));
                out.insert(k.into(), Json::Null);
            }
        }
        Some(Some(items)) => {
            for item in items {
                let measurement = if item.kind == TEMPERATURE {
                    "temperature"
                } else {
                    "humidity"
                };
                let key = format!("source_{}_{measurement}", item.id + 1);
                out.insert(
                    format!("{key}_state"),
                    json!(ITEM_STATES[usize::from(item.state)]),
                );
                if item.state == ONLINE || item.state == RESTORED {
                    out.entry("remote_source_status")
                        .or_insert_with(|| json!("using"));
                }
                if item.state == 0 {
                    out.insert(key, Json::Null);
                } else if let Some(v) = item.value {
                    let raw = if item.kind == TEMPERATURE {
                        f64::from(i16::from_le_bytes(v))
                    } else {
                        f64::from(u16::from_le_bytes(v))
                    };
                    out.insert(key, number_json(precision_round(raw / 100.0, 2)));
                }
            }
        }
        _ => {}
    }
    (!out.is_empty()).then_some(out)
}

fn exposes() -> Vec<Expose> {
    let source = |n: u8, what: &str, (min, max): (f64, f64), unit: &str| {
        [
            Expose::numeric(&format!("source_{n}_{what}"), access::ALL)
                .with_value_min(number_json(min))
                .with_value_max(number_json(max))
                .with_value_step(json!(0.1))
                .with_unit(unit)
                .with_description(&format!(
                    "Displays the bound remote sensor's {what} on the device screen, updating automatically every 30 minutes or manually by briefly pressing the button on the back of the SNZB-02DR2."
                )),
            Expose::enumeration(
                &format!("source_{n}_{what}_state"),
                access::ALL,
                ITEM_STATES.iter().map(|s| json!(s)).collect(),
            )
            .with_description(&format!(
                "State of the source {n} {what} item. State-only online/restored updates do not overwrite the stored measurement."
            )),
        ]
    };
    let mut out = vec![
        Expose::enumeration(
            "remote_source_status",
            access::ALL,
            STATUSES.iter().map(|s| json!(s)).collect(),
        )
        .with_category("config")
        .with_description(
            "Overall remote source status. Setting unbound clears all items, offline marks every bound item offline.",
        ),
    ];
    for n in 1..=2 {
        out.extend(source(n, "temperature", TEMPERATURE_RANGE, "°C"));
        out.extend(source(n, "humidity", HUMIDITY_RANGE, "%"));
    }
    out
}

/// `sonoffExtend.snzb02dr2RemoteSource()`
pub fn snzb02dr2_remote_source() -> Extend {
    let mut keys: Vec<String> = DEFINITIONS.iter().map(|(_, _, k)| k.to_string()).collect();
    keys.extend(DEFINITIONS.iter().map(|(_, _, k)| format!("{k}_state")));
    // herdsman's order: the values, their states, the status
    keys.push("remote_source_status".into());
    let tz = ToZigbee {
        keys,
        set: Some(SetImpl::Native(Arc::new(|key, value, meta| {
            if key == "remote_source_status" {
                set_status(value, meta.state)
            } else {
                set_source(key, value, meta.state)
            }
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, _| Ok(vec![read()])))),
        ..Default::default()
    };
    Extend {
        exposes: exposes(),
        from_zigbee: vec![fz(
            CLUSTER,
            [MessageType::AttributeReport, MessageType::ReadResponse],
            vec![],
            Arc::new(|msg, _| convert(&msg.data)),
        )],
        to_zigbee: vec![tz],
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(kind: u8, id: u8, state: u8, value: Option<[u8; 2]>) -> Item {
        Item {
            kind,
            id,
            state,
            value,
        }
    }

    /// Byte layouts worked out from herdsman's `buildSonoffSnzb02dr2RemoteSourceElements`.
    #[test]
    fn elements_round_trip() {
        let items = [
            item(TEMPERATURE, 0, ONLINE, Some([0x34, 0x08])),
            item(HUMIDITY, 1, 2, None),
        ];
        let elements = build_elements(&items).unwrap();
        assert_eq!(
            elements,
            [1, 1, 0, 3, 11, 2, 0, 0, 1, 2, 0x34, 0x08, 1, 1, 2, 0]
        );
        assert_eq!(parse_elements(&json!(elements)), Some(items.to_vec()));
        assert_eq!(
            build_elements(&[]).unwrap_err().to_string(),
            "Invalid remote source SensorCount: 0"
        );
        assert_eq!(
            build_elements(&[item(0, 0, 1, None), item(0, 0, 2, None)])
                .unwrap_err()
                .to_string(),
            "Duplicate remote source item (type=0, id=0)"
        );
        // a humidity above 100 % is rejected, a wrong length too
        assert_eq!(
            parse_elements(&json!([1, 1, 0, 3, 7, 1, 1, 0, 1, 2, 0x11, 0x27])),
            None
        );
        assert_eq!(parse_elements(&json!([1, 1, 0, 3, 9, 0])), None);
    }

    #[test]
    fn values_are_hundredths_within_range() {
        assert_eq!(
            encode_value(TEMPERATURE, &json!(-5.5), "t").unwrap(),
            [0xda, 0xfd]
        );
        assert_eq!(
            encode_value(TEMPERATURE, &json!(61), "source_1_temperature")
                .unwrap_err()
                .to_string(),
            "Invalid source_1_temperature: temperature must be between -20 and 60"
        );
        assert_eq!(
            encode_value(HUMIDITY, &json!(100), "source_2_humidity")
                .unwrap_err()
                .to_string(),
            "Invalid source_2_humidity: humidity must be between 0 and 99.9"
        );
    }
}
