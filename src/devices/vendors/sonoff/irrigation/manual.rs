//! Manual irrigation defaults (`manualDefaultSettings`, 0x501d: 12 bytes) and the unified water
//! flow unit (`waterFlowUnit`, `unitOfWaterFlow` 0x5021). The default amount follows the flow
//! unit: changing the unit converts it through liters (`irrigation_amount_real_liter`).

use std::sync::Arc;

use serde_json::{Value as Json, json};

use crate::database::DeviceRecord;
use crate::devices::converters::fz;
use crate::devices::exposes::{Expose, access};
use crate::devices::{
    Action, Extend, GetImpl, Meta, Payload, REPORT, SetImpl, SetMeta, SetResult, ToZigbee,
    ZclAction, number_json,
};
use crate::js;

use super::super::CLUSTER;
use super::units::{
    FLOW_UNITS, amount_unit, amount_unit_code, bytes, convert, liters_per, normalize, unified,
    unified_version, write_array,
};

const MODES: [&str; 2] = ["duration", "capacity"];
const KEYS: [&str; 5] = [
    "irrigation_duration",
    "irrigation_mode",
    "irrigation_amount_unit",
    "irrigation_amount",
    "fail_safe",
];

fn config(e: Expose, description: &str) -> Expose {
    e.with_description(description).with_category("config")
}

fn manual_exposes(has_flow_meter: bool, device: Option<&DeviceRecord>) -> Vec<Expose> {
    let minutes = |name: &str, min: i64| {
        Expose::numeric(name, access::STATE_SET)
            .with_value_min(json!(min))
            .with_value_max(json!(719))
            .with_unit("min")
    };
    let mut out = vec![config(
        minutes("irrigation_duration", 1),
        "Default duration for manual irrigation",
    )];
    if has_flow_meter {
        let modes = MODES.iter().map(|m| json!(m)).collect();
        out.push(config(
            Expose::enumeration("irrigation_mode", access::STATE_SET, modes),
            "Default mode for manual irrigation",
        ));
        out.push(config(
            Expose::numeric("irrigation_amount", access::STATE_SET)
                .with_value_min(json!(0))
                .with_value_max(json!(10000)),
            "Default manual irrigation amount",
        ));
        out.push(config(
            minutes("fail_safe", 0),
            "Manual irrigation safety timeout",
        ));
        if !(device.is_none() || unified(device)) {
            let units = vec![json!("us_gallon"), json!("liter")];
            out.push(config(
                Expose::enumeration("irrigation_amount_unit", access::STATE_SET, units),
                "Default manual irrigation unit",
            ));
        }
    }
    out
}

/// `publishManualSettings`: the keys in herdsman's order, the optional ones when set.
fn publish(has_flow_meter: bool, s: &Payload) -> Payload {
    let mut out = Payload::new();
    let mut put = |k: &str, optional: bool| match s.get(k) {
        Some(v) => {
            out.insert(k.into(), v.clone());
        }
        // a missing required key is `undefined`: not published
        None if !optional => {}
        None => {}
    };
    put("irrigation_duration", false);
    if has_flow_meter {
        put("irrigation_mode", false);
        put("irrigation_amount_unit", true);
        put("irrigation_amount", false);
        put("irrigation_amount_real_liter", true);
        put("fail_safe", false);
    }
    out
}

/// The settings reported in `manualDefaultSettings`.
fn parse(has_flow_meter: bool, array: &[u8], meta: &Meta) -> Option<Payload> {
    if array.len() < 12 {
        tracing::error!(
            "manualDefaultSettings invalid length={}, expected>=12",
            array.len()
        );
        return None;
    }
    let be16 = |i: usize| f64::from(u16::from_be_bytes([array[i], array[i + 1]]));
    let (total, duration, volume, safety) = (be16(1), be16(3), be16(8), be16(10));
    let device = Some(meta.device);
    let mut s = Payload::new();
    s.insert(
        "irrigation_duration".into(),
        number_json(if duration != 0.0 { duration } else { total }),
    );
    if has_flow_meter {
        let mode = MODES.get(usize::from(array[0])).unwrap_or(&"duration");
        s.insert("irrigation_mode".into(), json!(mode));
        let unit = amount_unit(array[7], device);
        if let Some(unit) = unit {
            s.insert("irrigation_amount_unit".into(), json!(unit));
        }
        let liters = unit.map(|u| volume * liters_per(u));
        let flow_unit = normalize(meta.state.get("water_flow_unit"));
        let amount = match (liters, flow_unit) {
            (Some(l), Some(f)) => convert(l, f),
            _ => volume,
        };
        s.insert("irrigation_amount".into(), number_json(amount));
        if let (true, Some(l)) = (unified(device), liters) {
            s.insert("irrigation_amount_real_liter".into(), number_json(l));
        }
        s.insert("fail_safe".into(), number_json(safety));
    }
    if unified(device) {
        s.remove("irrigation_amount_unit");
    }
    Some(publish(has_flow_meter, &s))
}

/// `Number(value)` when it is an integer (`parseRequiredInt`).
fn integer(next: &Payload, field: &str) -> Option<i32> {
    let n = next.get(field).map_or(f64::NAN, js::number);
    if n.fract() != 0.0 || !n.is_finite() {
        tracing::error!("manual irrigation setting {field} expected integer.");
        return None;
    }
    Some(js::to_int32(n))
}

/// The settings with `key` changed, and the write; `None` (nothing done) for invalid settings.
/// The manual settings from the cached state, with herdsman's defaults.
fn cached(meta: &Meta) -> Payload {
    let state = |k: &str, default: Json| {
        meta.state
            .get(k)
            .filter(|v| !v.is_null())
            .cloned()
            .unwrap_or(default)
    };
    let unit_key = if unified(Some(meta.device)) {
        "water_flow_unit"
    } else {
        "irrigation_amount_unit"
    };
    [
        (
            "irrigation_duration",
            state("irrigation_duration", json!(10)),
        ),
        (
            "irrigation_mode",
            state("irrigation_mode", json!("duration")),
        ),
        ("irrigation_amount_unit", state(unit_key, json!("liter"))),
        ("irrigation_amount", state("irrigation_amount", json!(0))),
        ("fail_safe", state("fail_safe", json!(0))),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v))
    .collect()
}

fn set_defaults(has_flow_meter: bool, key: &str, value: &Json, meta: &Meta) -> Option<SetResult> {
    let device = Some(meta.device);
    let mut next = cached(meta);
    next.insert(key.into(), value.clone());
    let mode = next
        .get("irrigation_mode")
        .and_then(Json::as_str)
        .and_then(|m| MODES.iter().position(|v| *v == m));
    let mut capacity_unit = 1;
    if has_flow_meter {
        if mode.is_none() {
            tracing::error!("irrigation_mode invalid value, expected one of: duration, capacity.");
            return None;
        }
        let unit = next.get("irrigation_amount_unit").filter(|v| !v.is_null());
        let Some(code) = amount_unit_code(Some(unit.unwrap_or(&json!("liter"))), device) else {
            tracing::error!(
                "irrigation_amount_unit invalid value, expected one of: us_gallon, liter."
            );
            return None;
        };
        capacity_unit = code;
    }
    let duration = integer(&next, "irrigation_duration");
    let volume = if has_flow_meter {
        integer(&next, "irrigation_amount")
    } else {
        Some(10)
    };
    let safety = if has_flow_meter {
        integer(&next, "fail_safe")
    } else {
        Some(10)
    };
    let (duration, volume, safety) = (duration?, volume?, safety?);
    // `[(v >> 8) & 0xff, v & 0xff]`
    let be = |v: i32| {
        let b = v.to_be_bytes();
        [b[2], b[3]]
    };
    let mut array = vec![if has_flow_meter {
        u8::try_from(mode.unwrap_or(0)).unwrap_or(0)
    } else {
        0
    }];
    array.extend(be(duration));
    array.extend(be(duration));
    array.extend(be(10));
    array.push(capacity_unit);
    array.extend(be(volume));
    array.extend(be(safety));
    if unified(device) {
        if let (true, Some(unit)) = (has_flow_meter, amount_unit(capacity_unit, device)) {
            let liters = f64::from(volume) * liters_per(unit);
            next.insert("irrigation_amount_real_liter".into(), number_json(liters));
        }
        next.remove("irrigation_amount_unit");
    }
    Some(SetResult {
        actions: vec![write_array(0x501d, &array)],
        state: publish(has_flow_meter, &next),
    })
}

/// `sonoffExtend.manualDefaultSettings(hasFlowMeter)`
pub fn manual_default_settings(has_flow_meter: bool) -> Extend {
    let from_zigbee = fz(
        CLUSTER,
        REPORT,
        vec![],
        Arc::new(move |msg, meta| {
            let value = msg
                .data
                .get("manualDefaultSettings")
                .filter(|v| js::truthy(v))?;
            parse(has_flow_meter, &bytes(value)?, meta)
        }),
    );
    let keys: &[&str] = if has_flow_meter { &KEYS } else { &KEYS[..1] };
    let read = Action::Zcl(ZclAction::read(CLUSTER, ["manualDefaultSettings"]));
    Extend {
        dynamic_exposes: vec![Arc::new(move |device, _| {
            manual_exposes(has_flow_meter, device)
        })],
        from_zigbee: vec![from_zigbee],
        to_zigbee: vec![ToZigbee {
            endpoints: None,
            keys: keys.iter().map(|k| (*k).to_string()).collect(),
            options: vec![],
            set: Some(SetImpl::Native(Arc::new(move |key, value, set| {
                Ok(set_defaults(has_flow_meter, key, value, &set.meta).unwrap_or_default())
            }))),
            get: Some(GetImpl::Native(Arc::new(move |_, _| {
                Ok(vec![read.clone()])
            }))),
        }],
        ..Default::default()
    }
}

/// The default amount in the new flow unit, converted through liters, and whether the legacy
/// `irrigation_amount_unit` is cleared.
fn convert_amount(state: &Payload, unit: &str, out: &mut Payload) {
    let Some(amount) = state.get("irrigation_amount").and_then(Json::as_f64) else {
        return;
    };
    let legacy = state.get("irrigation_amount_unit").filter(|v| !v.is_null());
    let Some(source) = normalize(legacy.or(state.get("water_flow_unit"))) else {
        return;
    };
    if source == unit {
        return;
    }
    let real = state
        .get("irrigation_amount_real_liter")
        .and_then(Json::as_f64);
    let liters = real.unwrap_or(amount * liters_per(source));
    out.insert(
        "irrigation_amount".into(),
        number_json(convert(liters, unit)),
    );
    out.insert("irrigation_amount_real_liter".into(), number_json(liters));
    if state.contains_key("irrigation_amount_unit") {
        out.insert("irrigation_amount_unit".into(), Json::Null);
    }
}

/// `sonoffExtend.waterFlowUnit()`
pub fn water_flow_unit() -> Extend {
    let from_zigbee = fz(
        CLUSTER,
        REPORT,
        vec![],
        Arc::new(|msg, meta| {
            let code = msg.data.get("unitOfWaterFlow")?.as_u64()?;
            let unit = FLOW_UNITS.get(usize::try_from(code).ok()?)?;
            let mut out = Payload::from_iter([("water_flow_unit".to_string(), json!(unit))]);
            convert_amount(meta.state, unit, &mut out);
            Some(out)
        }),
    );
    let set = Arc::new(|_: &str, value: &Json, set: &SetMeta| {
        if !unified(Some(set.meta.device)) {
            let version = unified_version(set.meta.device);
            tracing::warn!(
                "water_flow_unit is only supported by SWV firmware >= {version}, skip writing unitOfWaterFlow."
            );
            return Ok(SetResult::default());
        }
        let Some(unit) = normalize(Some(value)) else {
            tracing::error!(
                "water_flow_unit invalid value, expected one of: liter, us_gallon, imperial_gallon."
            );
            return Ok(SetResult::default());
        };
        let code = FLOW_UNITS.iter().position(|u| *u == unit).unwrap_or(0);
        let write = ZclAction::write(CLUSTER, vec![("unitOfWaterFlow".into(), None, json!(code))]);
        let mut state = Payload::from_iter([("water_flow_unit".to_string(), json!(unit))]);
        convert_amount(set.meta.state, unit, &mut state);
        Ok(SetResult {
            actions: vec![Action::Zcl(write)],
            state,
        })
    });
    let get = Arc::new(|_: &str, set: &SetMeta| {
        Ok(if unified(Some(set.meta.device)) {
            vec![Action::Zcl(ZclAction::read(CLUSTER, ["unitOfWaterFlow"]))]
        } else {
            vec![]
        })
    });
    Extend {
        dynamic_exposes: vec![Arc::new(|device, _| {
            if device.is_none() || unified(device) {
                let units = FLOW_UNITS.iter().map(|u| json!(u)).collect();
                vec![config(
                    Expose::enumeration("water_flow_unit", access::ALL, units),
                    "Unified water flow unit",
                )]
            } else {
                vec![]
            }
        })],
        from_zigbee: vec![from_zigbee],
        to_zigbee: vec![ToZigbee {
            endpoints: None,
            keys: vec!["water_flow_unit".into()],
            options: vec![],
            set: Some(SetImpl::Native(set)),
            get: Some(GetImpl::Native(get)),
        }],
        ..Default::default()
    }
}
