//! `philipsLightTz` of `philips.m.light`: claims the core light keys; by default it calls the
//! standard light converters (as zigbee2mqtt would), with the `hue_native_control` option it sends
//! one atomic `manuSpecificPhilips2` `multiColor` command instead.

use std::sync::Arc;

use anyhow::Result;
use serde_json::{Value as Json, json};

use super::codec::{self, Philips2Data, clamp};
use super::{multi_color, read_state, supports};
use crate::devices::exposes::{Expose, access};
use crate::devices::light::{Color, Xy, color_temp_range, map_number_range, sync_color_state};
use crate::devices::utils::to_number;
use crate::devices::{
    Action, GetImpl, Meta, NativeSet, Payload, SetImpl, SetMeta, SetResult, ToZigbee, number_json,
};

/// Keys sent atomically with `hue_native_control`
pub const NATIVE_KEYS: [&str; 7] = [
    "state",
    "brightness",
    "brightness_percent",
    "color",
    "color_temp",
    "color_temp_percent",
    "transition",
];

/// `philips2Keys`: keys without a standard converter
pub const PHILIPS2_KEYS: [&str; 5] = [
    "effect_speed",
    "gradient_scale",
    "gradient_offset",
    "gradient_style",
    "effect_color",
];

pub fn claimed(key: &str) -> bool {
    NATIVE_KEYS.contains(&key) || PHILIPS2_KEYS.contains(&key)
}

/// The standard converters the wrapper delegates to: `(keys, set, get)`.
pub type Inner = Vec<(Vec<String>, Option<NativeSet>, Option<GetImpl>)>;

/// V8's `Array.prototype.sort` on a short array (TimSort: a natural run, then binary insertion)
/// with herdsman's comparator, which only looks at its first argument.
fn v8_sort<T: Clone>(v: &mut [T], compare: impl Fn(&T, &T) -> i32) {
    let n = v.len();
    if n < 2 {
        return;
    }
    // CountAndMakeRun(0, n)
    let mut run = 2;
    let descending = compare(&v[1], &v[0]) < 0;
    for i in 2..n {
        let order = compare(&v[i], &v[i - 1]);
        if (descending && order >= 0) || (!descending && order < 0) {
            break;
        }
        run += 1;
    }
    if descending {
        v[..run].reverse();
    }
    // BinaryInsertionSort(0, run, n)
    for start in run..n {
        let pivot = v[start].clone();
        let (mut left, mut right) = (0, start);
        while left < right {
            let mid = left + ((right - left) >> 1);
            if compare(&pivot, &v[mid]) < 0 {
                right = mid;
            } else {
                left = mid + 1;
            }
        }
        v[left..=start].rotate_right(1);
    }
}

/// The message entries in the order herdsman calls the standard converters: state and
/// brightness first when turning off, last otherwise.
pub fn delegation_order(message: &Payload) -> Vec<(String, Json)> {
    let off = message
        .get("state")
        .and_then(Json::as_str)
        .is_some_and(|s| s.eq_ignore_ascii_case("off"));
    let sorter = if off { 1 } else { -1 };
    let mut entries: Vec<(String, Json)> = message
        .iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    v8_sort(&mut entries, |a, _| {
        if matches!(a.0.as_str(), "state" | "brightness" | "brightness_percent") {
            sorter
        } else {
            -sorter
        }
    });
    entries
}

/// A color argument as xy (`Color.fromConverterArg`; hsv / rgb gamma corrected, rounded to 4).
pub fn color_xy(value: &Json) -> Result<Xy> {
    Ok(match Color::from_converter_arg(value)? {
        Color::Hsv(h) => h.to_rgb().gamma_corrected().to_xy().rounded(4),
        Color::Rgb(rgb) => rgb.gamma_corrected().to_xy().rounded(4),
        Color::Xy(xy) => xy,
    })
}

fn given<'a>(m: &'a Payload, k: &str) -> Option<&'a Json> {
    m.get(k).filter(|v| !v.is_null())
}

/// Calls the standard converters for the claimed keys of the message (each converter once).
fn delegate(inner: &Inner, set: &SetMeta) -> Result<SetResult> {
    let mut used = vec![false; inner.len()];
    let mut result = SetResult::default();
    for (key, value) in delegation_order(set.message) {
        if !claimed(&key) || PHILIPS2_KEYS.contains(&key.as_str()) {
            continue;
        }
        let found = inner
            .iter()
            .enumerate()
            .find(|(i, (keys, convert, _))| !used[*i] && keys.contains(&key) && convert.is_some());
        if let Some((i, (_, Some(convert), _))) = found {
            used[i] = true;
            let r = convert(&key, &value, set)?;
            result.actions.extend(r.actions);
            result.state.extend(r.state);
        }
    }
    Ok(result)
}

/// `data.colorMirek` of `color_temp` / `color_temp_percent` (presets, physical range)
fn color_mirek(message: &Payload, set: &SetMeta) -> Option<f64> {
    let (min, max) = color_temp_range(set);
    let preset = |name: &str| match name {
        "warmest" => Some(max),
        "warm" => Some(Some(454.0)),
        "neutral" => Some(Some(370.0)),
        "cool" => Some(Some(250.0)),
        "coolest" => Some(min),
        _ => None,
    };
    let value = match given(message, "color_temp_percent") {
        Some(p) => {
            let t = map_number_range(
                crate::js::number(p),
                0.0,
                100.0,
                min.unwrap_or(154.0),
                max.unwrap_or(500.0),
                0,
            );
            return Some(t);
        }
        None => given(message, "color_temp")?,
    };
    match value.as_str().and_then(preset) {
        // a preset without a known range is undefined
        Some(p) => p,
        None => Some(crate::js::number(value)),
    }
}

/// The Philips2 data of the native path and the state it publishes.
fn native_data(message: &Payload, set: &SetMeta) -> Result<(Philips2Data, Payload)> {
    let (mut d, mut state) = (Philips2Data::default(), Payload::new());
    if let Some(s) = message.get("state").and_then(Json::as_str) {
        let s = s.to_lowercase();
        if matches!(s.as_str(), "on" | "off" | "toggle") {
            let on = if s == "toggle" {
                set.meta.state.get("state").and_then(Json::as_str) != Some("ON")
            } else {
                s == "on"
            };
            d.on_off = Some(on);
            state.insert("state".into(), json!(if on { "ON" } else { "OFF" }));
        }
    }
    if let Some(b) = given(message, "brightness") {
        d.brightness = Some(clamp(crate::js::number(b), 1.0, 254.0));
    } else if let Some(p) = given(message, "brightness_percent") {
        let b = map_number_range(crate::js::number(p), 0.0, 100.0, 0.0, 255.0, 0);
        d.brightness = Some(clamp(b, 1.0, 254.0));
    }
    if let Some(b) = d.brightness {
        state.insert("brightness".into(), number_json(b));
    }
    if let Some(c) = given(message, "color") {
        let xy = color_xy(c)?;
        d.color_xy = Some(xy);
        state.insert("color_mode".into(), json!("xy"));
        state.insert("color".into(), json!({"x": xy.0, "y": xy.1}));
    }
    if given(message, "color_temp").is_some() || given(message, "color_temp_percent").is_some() {
        let mirek = color_mirek(message, set);
        d.color_mirek = mirek;
        state.insert("color_mode".into(), json!("color_temp"));
        if let Some(m) = mirek {
            state.insert("color_temp".into(), number_json(m));
        }
    }
    let fade = |t: f64| crate::js::math_round(t * 10.0);
    if let Some(t) = given(message, "transition") {
        d.fade_speed = Some(fade(crate::js::number(t)));
    } else if let Some(t) = given(set.meta.options, "transition").filter(|t| t.as_str() != Some(""))
    {
        d.fade_speed = Some(fade(to_number(t, Some("transition"))?));
    }
    if let Some(s) = given(message, "effect_speed") {
        d.effect_speed = Some(clamp(crate::js::number(s), 0.0, 1.0));
    }
    if let Some(s) = given(message, "gradient_scale") {
        let offset = d.gradient_params.map_or(0.0, |p| p.1);
        d.gradient_params = Some((crate::js::number(s), offset));
    }
    if let Some(o) = given(message, "gradient_offset") {
        let scale = d.gradient_params.map_or(1.0, |p| p.0);
        d.gradient_params = Some((scale, crate::js::number(o)));
    }
    if let Some(style) = given(message, "gradient_style")
        && codec::gradient_style(&crate::js::string(style)).is_some()
    {
        state.insert("gradient_style".into(), style.clone());
    }
    native_effects(message, &set.meta, &mut d, &mut state)?;
    Ok((d, state))
}

/// The active effect kept (or stopped) on a color change, `effect_color`.
fn native_effects(
    message: &Payload,
    meta: &Meta,
    d: &mut Philips2Data,
    state: &mut Payload,
) -> Result<()> {
    let active = meta
        .state
        .get("effect")
        .and_then(Json::as_str)
        .filter(|e| *e != "none")
        .and_then(|e| Some((e, codec::effect_type(e)?)));
    if (d.color_xy.is_some() || d.color_mirek.is_some()) && !message.contains_key("effect") {
        let update = meta.options.get("effect_color_mode").and_then(Json::as_str) == Some("update");
        match active {
            Some((name, t)) if update => {
                d.effect_type = Some(t);
                state.insert("effect".into(), json!(name));
            }
            _ => {
                state.insert("effect".into(), json!("none"));
            }
        }
    }
    if let Some(c) = given(message, "effect_color") {
        let xy = color_xy(c)?;
        d.color_xy = Some(xy);
        state.insert("color_mode".into(), json!("xy"));
        state.insert("color".into(), json!({"x": xy.0, "y": xy.1}));
        if let Some((name, t)) = active {
            d.effect_type = Some(t);
            state.insert("effect".into(), json!(name));
        }
    }
    Ok(())
}

fn philips_set(inner: &Inner, key: &str, value: &Json, set: &SetMeta) -> Result<SetResult> {
    let native = set.meta.options.get("hue_native_control") == Some(&json!(true));
    let mut delegated = SetResult::default();
    let filtered: Payload;
    let message = if !native || !supports(&set.meta, "manuSpecificPhilips2") {
        delegated = delegate(inner, set)?;
        if !set
            .message
            .keys()
            .any(|k| PHILIPS2_KEYS.contains(&k.as_str()))
        {
            return Ok(delegated);
        }
        // the Philips2 keys of the message are sent natively
        filtered = set
            .message
            .iter()
            .filter(|(k, _)| PHILIPS2_KEYS.contains(&k.as_str()))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        if native { set.message } else { &filtered }
    } else {
        set.message
    };
    let (mut d, mut state) = native_data(message, set)?;
    // an effect resets the brightness: sent afterwards
    let deferred = if d.effect_type.is_some() && !message.contains_key("effect") {
        d.brightness.take()
    } else {
        None
    };
    let payload = codec::encode(&d);
    let mut actions = delegated.actions;
    if payload.len() <= 2 {
        // nothing for Philips2: the standard converter of this key
        if let Some((_, Some(convert), _)) = inner
            .iter()
            .find(|(keys, _, _)| keys.iter().any(|k| k == key))
        {
            let r = convert(key, value, set)?;
            actions.extend(r.actions);
            return Ok(SetResult {
                actions,
                state: r.state,
            });
        }
        return Ok(SetResult {
            actions,
            state: Payload::new(),
        });
    }
    actions.push(multi_color(payload));
    if let Some(b) = deferred {
        let only = Philips2Data {
            brightness: Some(b),
            ..Default::default()
        };
        actions.push(multi_color(codec::encode(&only)));
        state.insert("brightness".into(), number_json(b));
    }
    if d.effect_type.is_some() {
        actions.push(Action::Delayed {
            ms: 1000,
            action: Box::new(Action::Optional(Box::new(read_state()))),
        });
    }
    let colors = sync_color_state(
        &state,
        set.meta.state,
        color_temp_range(set),
        set.meta.options,
    );
    state.extend(colors);
    Ok(SetResult { actions, state })
}

/// `philipsLightTz`
pub fn philips_light_tz(inner: Inner) -> ToZigbee {
    let inner = Arc::new(inner);
    let get_inner = inner.clone();
    ToZigbee {
        keys: NATIVE_KEYS
            .iter()
            .chain(PHILIPS2_KEYS.iter())
            .map(|k| (*k).to_string())
            .collect(),
        options: vec![
            Expose::binary("hue_native_control", access::SET, json!(true), json!(false))
                .with_description("Control this light using a Philips-specific protocol instead of standard Zigbee commands. When enabled, on/off, brightness, color, and color temperature are combined into single atomic commands. This is required to use the Effect color update mode. When disabled (default), standard Zigbee commands are used, which preserves the usual behavior, including simulating on/off transitions."),
            Expose::enumeration("effect_color_mode", access::SET, vec![json!("stop"), json!("update")])
                .with_description("Controls what happens when color is changed while an effect is active (requires Hue native control). 'stop' (default): color change stops the effect (Hue app behavior). 'update': color change re-sends the effect with the new color."),
        ],
        set: Some(SetImpl::Native(Arc::new(move |key, value, set| {
            philips_set(&inner, key, value, set)
        }))),
        get: Some(GetImpl::Native(Arc::new(move |key, set| {
            if supports(&set.meta, "manuSpecificPhilips2") {
                return Ok(vec![Action::Optional(Box::new(read_state()))]);
            }
            match get_inner.iter().find(|(keys, _, get)| get.is_some() && keys.iter().any(|k| k == key)) {
                Some((_, _, Some(GetImpl::Native(get)))) => get(key, set),
                _ => Ok(vec![]),
            }
        }))),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn order(message: Json) -> Vec<String> {
        delegation_order(message.as_object().unwrap())
            .into_iter()
            .map(|(k, _)| k)
            .collect()
    }

    /// The orders V8 produces (node: `Object.entries(m).sort(herdsman's comparator)`).
    #[test]
    fn delegation_order_is_v8s() {
        // the comparator ignores its second argument: herdsman's intent ("state first when
        // turning off") is not what V8 does
        assert_eq!(
            order(json!({"state": "ON", "color": {}, "brightness": 5, "transition": 1})),
            ["brightness", "state", "color", "transition"]
        );
        assert_eq!(
            order(json!({"state": "OFF", "color": {}, "brightness": 5, "transition": 1})),
            ["transition", "color", "state", "brightness"]
        );
        assert_eq!(
            order(json!({"color": {}, "state": "ON"})),
            ["state", "color"]
        );
        assert_eq!(
            order(json!({"brightness": 3, "color": {}, "state": "OFF", "color_temp": 3})),
            ["color_temp", "color", "brightness", "state"]
        );
    }
}
