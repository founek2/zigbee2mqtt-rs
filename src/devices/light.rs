//! Lights — ports of herdsman-converters `m.light()`, `tuya.modernExtend.tuyaLight()`, the light
//! `fz` / `tz` converters (`light_onoff_brightness`, `light_color`, `light_colortemp`, ...) and
//! `lib/color.ts`.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

use anyhow::{Result, anyhow, bail};
use serde_json::{Map, Value as Json, json};

use super::exposes::{Expose, access, presets};
use super::native::{
    command, fz_on_off, fz_power_on_behavior, lookup, on_off_set, read,
    set_power_source_when_unknown, tz_power_on_behavior,
};
use super::{
    Action, CustomAttribute, CustomCluster, Extend, FromZigbee, FzImpl, GetImpl, Meta, Payload,
    SetImpl, SetResult, ToZigbee, ZclAction, number_json,
};
use crate::protocol::zcl::dt;

// --- lib/color.ts ---------------------------------------------------------------------------

/// `utils.mapNumberRange`
pub fn map_number_range(
    value: f64,
    from_low: f64,
    from_high: f64,
    to_low: f64,
    to_high: f64,
    precision: u32,
) -> f64 {
    js_precision_round(
        to_low + ((value - from_low) * (to_high - to_low)) / (from_high - from_low),
        precision,
    )
}

/// `utils.precisionRound` with JavaScript's `Math.round` (half rounds up).
pub fn js_precision_round(v: f64, precision: u32) -> f64 {
    let f = 10f64.powi(precision as i32);
    (v * f + 0.5).floor() / f
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgb(pub f64, pub f64, pub f64);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Xy(pub f64, pub f64);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hsv {
    pub hue: Option<f64>,
    pub saturation: Option<f64>,
    pub value: Option<f64>,
}

impl Rgb {
    pub fn gamma_corrected(self) -> Rgb {
        let t = |v: f64| {
            if v > 0.04045 {
                ((v + 0.055) / 1.055).powf(2.4)
            } else {
                v / 12.92
            }
        };
        Rgb(t(self.0), t(self.1), t(self.2))
    }

    pub fn to_xy(self) -> Xy {
        let Rgb(r, g, b) = self;
        let x = r * 0.664511 + g * 0.154324 + b * 0.162028;
        let y = r * 0.283881 + g * 0.668433 + b * 0.047685;
        let z = r * 0.000088 + g * 0.07231 + b * 0.986039;
        let sum = x + y + z;
        if sum == 0.0 {
            Xy(0.0, 0.0)
        } else {
            Xy(x / sum, y / sum)
        }
    }

    pub fn to_hsv(self) -> Hsv {
        let Rgb(r, g, b) = self;
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let d = max - min;
        let s = if max == 0.0 { 0.0 } else { d / max };
        let h = if max == min {
            0.0
        } else if max == r {
            (g - b + d * if g < b { 6.0 } else { 0.0 }) / (6.0 * d)
        } else if max == g {
            (b - r + d * 2.0) / (6.0 * d)
        } else {
            (r - g + d * 4.0) / (6.0 * d)
        };
        Hsv::new(Some(h * 360.0), Some(s * 100.0), Some(max * 100.0))
    }
}

impl Xy {
    pub fn rounded(self, precision: u32) -> Xy {
        Xy(
            js_precision_round(self.0, precision),
            js_precision_round(self.1, precision),
        )
    }

    /// `ColorXY.toMireds`
    pub fn to_mireds(self) -> f64 {
        let n = (self.0 - 0.332) / (0.1858 - self.1);
        let kelvin = (437.0 * n.powi(3) + 3601.0 * n.powi(2) + 6861.0 * n + 5517.0).abs();
        1_000_000.0 / kelvin
    }

    /// `ColorXY.fromMireds` (the lookup covers 1000 K .. 20009 K).
    pub fn from_mireds(mireds: f64) -> Option<Xy> {
        let kelvin = (1_000_000.0 / mireds + 0.5).floor();
        if !(1000.0..20010.0).contains(&kelvin) {
            return None;
        }
        let index = ((kelvin as u32 - super::kelvin_xy::START) / super::kelvin_xy::STEP) as usize;
        let (x, y) = *super::kelvin_xy::TABLE.get(index)?;
        Some(Xy(x, y))
    }

    /// `ColorXY.toRGB`
    pub fn to_rgb(self) -> Rgb {
        let z = 1.0 - self.0 - self.1;
        let y = 1.0;
        let x = (y / self.1) * self.0;
        let zz = (y / self.1) * z;
        let mut r = x * 1.656492 - y * 0.354851 - zz * 0.255038;
        let mut g = -x * 0.707196 + y * 1.655397 + zz * 0.036152;
        let mut b = x * 0.051713 - y * 0.121364 + zz * 1.01153;
        if r > b && r > g && r > 1.0 {
            g /= r;
            b /= r;
            r = 1.0;
        } else if g > b && g > r && g > 1.0 {
            r /= g;
            b /= g;
            g = 1.0;
        } else if b > r && b > g && b > 1.0 {
            r /= b;
            g /= b;
            b = 1.0;
        }
        let fix = |v: f64| if v.is_nan() || v < 0.0 { 0.0 } else { v };
        Rgb(fix(r), fix(g), fix(b))
    }

    pub fn to_hsv(self) -> Hsv {
        self.to_rgb().to_hsv()
    }
}

impl Hsv {
    pub fn new(hue: Option<f64>, saturation: Option<f64>, value: Option<f64>) -> Self {
        Self {
            hue: hue.map(|h| h % 360.0),
            saturation,
            value,
        }
    }

    pub fn rounded(self, precision: u32) -> Hsv {
        let r = |v: Option<f64>| v.map(|v| js_precision_round(v, precision));
        Hsv {
            hue: r(self.hue),
            saturation: r(self.saturation),
            value: r(self.value),
        }
    }

    pub fn to_rgb(self) -> Rgb {
        let h = self.hue.unwrap_or(0.0) / 360.0;
        let s = self.saturation.unwrap_or(100.0) / 100.0;
        let v = self.value.unwrap_or(100.0) / 100.0;
        let i = (h * 6.0).floor();
        let f = h * 6.0 - i;
        let p = v * (1.0 - s);
        let q = v * (1.0 - f * s);
        let t = v * (1.0 - (1.0 - f) * s);
        match (i as i64).rem_euclid(6) {
            0 => Rgb(v, t, p),
            1 => Rgb(q, v, p),
            2 => Rgb(p, v, t),
            3 => Rgb(p, q, v),
            4 => Rgb(t, p, v),
            _ => Rgb(v, p, q),
        }
    }

    pub fn to_xy(self) -> Xy {
        self.to_rgb().to_xy()
    }

    pub fn to_mireds(self) -> f64 {
        self.to_xy().to_mireds()
    }
}

/// A color given to `convertSet` (`Color.fromConverterArg`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Color {
    Hsv(Hsv),
    Rgb(Rgb),
    Xy(Xy),
}

fn split3(s: &str) -> Option<(f64, f64, f64)> {
    let v: Vec<f64> = s
        .split(',')
        .map(|p| p.trim().parse::<f64>().map(f64::trunc))
        .collect::<std::result::Result<_, _>>()
        .ok()?;
    (v.len() == 3).then(|| (v[0], v[1], v[2]))
}

fn from_hex(hex: &str) -> Rgb {
    let n = i64::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0);
    Rgb(
        ((n >> 16) & 255) as f64 / 255.0,
        ((n >> 8) & 255) as f64 / 255.0,
        (n & 255) as f64 / 255.0,
    )
}

fn from_hsl(h: f64, s: f64, l: f64) -> Hsv {
    let v = (s * l.min(100.0 - l)) / 100.0 + l;
    let sv = if v != 0.0 { 200.0 * (1.0 - l / v) } else { 0.0 };
    Hsv::new(Some(h), Some(sv), Some(v))
}

impl Color {
    pub fn from_converter_arg(value: &Json) -> Result<Color> {
        if let Some(s) = value.as_str()
            && s.starts_with('#')
        {
            return Ok(Color::Rgb(from_hex(s)));
        }
        let get = |k: &str| value.get(k).filter(|v| !v.is_null());
        let n = |k: &str| {
            get(k).and_then(|v| {
                v.as_f64()
                    .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
            })
        };
        let s = |k: &str| get(k).and_then(Json::as_str);
        if let (Some(x), Some(y)) = (n("x"), n("y")) {
            return Ok(Color::Xy(Xy(x, y)));
        }
        if let (Some(r), Some(g), Some(b)) = (n("r"), n("g"), n("b")) {
            return Ok(Color::Rgb(Rgb(r / 255.0, g / 255.0, b / 255.0)));
        }
        if let Some((r, g, b)) = s("rgb").and_then(split3) {
            return Ok(Color::Rgb(Rgb(r / 255.0, g / 255.0, b / 255.0)));
        }
        if let Some(hex) = s("hex") {
            return Ok(Color::Rgb(from_hex(hex)));
        }
        if let (Some(h), Some(sa), Some(l)) = (n("h"), n("s"), n("l")) {
            return Ok(Color::Hsv(from_hsl(h, sa, l)));
        }
        if let Some((h, sa, l)) = s("hsl").and_then(split3) {
            return Ok(Color::Hsv(from_hsl(h, sa, l)));
        }
        if let (Some(h), Some(sa), Some(b)) = (n("h"), n("s"), n("b")) {
            return Ok(Color::Hsv(Hsv::new(Some(h), Some(sa), Some(b))));
        }
        if let Some((h, sa, b)) = s("hsb").and_then(split3) {
            return Ok(Color::Hsv(Hsv::new(Some(h), Some(sa), Some(b))));
        }
        if let (Some(h), Some(sa), Some(v)) = (n("h"), n("s"), n("v")) {
            return Ok(Color::Hsv(Hsv::new(Some(h), Some(sa), Some(v))));
        }
        if let Some((h, sa, v)) = s("hsv").and_then(split3) {
            return Ok(Color::Hsv(Hsv::new(Some(h), Some(sa), Some(v))));
        }
        if let (Some(h), Some(sa)) = (n("h"), n("s")) {
            return Ok(Color::Hsv(Hsv::new(Some(h), Some(sa), None)));
        }
        if let Some(h) = n("h") {
            return Ok(Color::Hsv(Hsv::new(Some(h), None, None)));
        }
        if let Some(sa) = n("s") {
            return Ok(Color::Hsv(Hsv::new(None, Some(sa), None)));
        }
        if n("hue").is_some() || n("saturation").is_some() {
            return Ok(Color::Hsv(Hsv::new(n("hue"), n("saturation"), n("value"))));
        }
        bail!("Value does not contain valid color definition")
    }
}

/// `light.findColorTempRange` (cached `colorTempPhysicalMin` / `colorTempPhysicalMax`).
pub fn color_temp_range(meta: &Meta) -> (Option<f64>, Option<f64>) {
    let get = |a: &str| meta.cached("lightingColorCtrl", a).and_then(Json::as_f64);
    (get("colorTempPhysicalMin"), get("colorTempPhysicalMax"))
}

/// `light.clampColorTemp`
pub fn clamp_color_temp(v: f64, (min, max): (Option<f64>, Option<f64>)) -> f64 {
    match (min, max) {
        (Some(min), _) if v < min => min,
        (_, Some(max)) if v > max => max,
        _ => v,
    }
}

fn obj_f64(v: Option<&Json>, key: &str) -> Option<f64> {
    v.and_then(|c| c.get(key)).and_then(Json::as_f64)
}

/// `libColor.syncColorState`: keeps `color`, `color_temp` and `color_mode` consistent.
pub fn sync_color_state(
    new: &Payload,
    old: &Payload,
    range: (Option<f64>, Option<f64>),
    options: &Payload,
) -> Payload {
    let mut result = Payload::new();
    let color_sync = options
        .get("color_sync")
        .and_then(Json::as_bool)
        .unwrap_or(true);
    if !color_sync {
        for k in ["color_mode", "color", "color_temp"] {
            if let Some(v) = new.get(k) {
                result.insert(k.into(), v.clone());
            }
        }
        return result;
    }
    let (new_color, old_color) = (new.get("color"), old.get("color"));
    if let Some(m) = new.get("color_mode").or_else(|| old.get("color_mode")) {
        result.insert("color_mode".into(), m.clone());
    } else {
        if new.get("color_temp").is_some() {
            result.insert("color_mode".into(), json!("color_temp"));
        }
        if let Some(c) = new_color {
            result.insert(
                "color_mode".into(),
                json!(if c.get("hue").is_some() { "hs" } else { "xy" }),
            );
        }
    }
    let has = |c: Option<&Json>, a: &str, b: &str| {
        c.is_some_and(|c| c.get(a).is_some() && c.get(b).is_some())
    };
    let target_ct = old.get("color_temp").is_some() || new.get("color_temp").is_some();
    let target_hs = has(old_color, "hue", "saturation") || has(new_color, "hue", "saturation");
    let target_xy = has(old_color, "x", "y") || has(new_color, "x", "y");

    let mut color = Map::new();
    let pick = |k: &str| {
        new_color
            .and_then(|c| c.get(k))
            .or_else(|| old_color.and_then(|c| c.get(k)))
            .cloned()
    };
    let hs_object = |hsv: Hsv| {
        let mut m = Map::new();
        if let Some(h) = hsv.hue {
            m.insert("hue".into(), number_json(h));
        }
        if let Some(s) = hsv.saturation {
            m.insert("saturation".into(), number_json(s));
        }
        m
    };
    match result.get("color_mode").and_then(Json::as_str) {
        Some("hs") => {
            for k in ["hue", "saturation"] {
                if let Some(v) = pick(k) {
                    color.insert(k.into(), v);
                }
            }
            if let (Some(h), Some(s)) = (
                obj_f64(Some(&Json::Object(color.clone())), "hue"),
                obj_f64(Some(&Json::Object(color.clone())), "saturation"),
            ) {
                let hsv = Hsv::new(Some(h), Some(s), None);
                if target_ct {
                    result.insert(
                        "color_temp".into(),
                        number_json(clamp_color_temp(
                            js_precision_round(hsv.to_mireds(), 0),
                            range,
                        )),
                    );
                }
                if target_xy {
                    let xy = hsv.to_xy().rounded(4);
                    color.insert("x".into(), number_json(xy.0));
                    color.insert("y".into(), number_json(xy.1));
                }
            }
        }
        Some("xy") => {
            for k in ["x", "y"] {
                if let Some(v) = pick(k) {
                    color.insert(k.into(), v);
                }
            }
            let c = Json::Object(color.clone());
            if let (Some(x), Some(y)) = (obj_f64(Some(&c), "x"), obj_f64(Some(&c), "y")) {
                let xy = Xy(x, y);
                if target_ct {
                    result.insert(
                        "color_temp".into(),
                        number_json(clamp_color_temp(
                            js_precision_round(xy.to_mireds(), 0),
                            range,
                        )),
                    );
                }
                if target_hs {
                    color.extend(hs_object(xy.to_hsv().rounded(0)));
                }
            }
        }
        Some("color_temp") => {
            if let Some(ct) = new.get("color_temp").or_else(|| old.get("color_temp")) {
                result.insert("color_temp".into(), ct.clone());
                if let Some(xy) = ct.as_f64().and_then(Xy::from_mireds) {
                    if target_xy {
                        let r = xy.rounded(4);
                        color.insert("x".into(), number_json(r.0));
                        color.insert("y".into(), number_json(r.1));
                    }
                    if target_hs {
                        color.extend(hs_object(xy.to_hsv().rounded(0)));
                    }
                }
            }
        }
        _ => {}
    }
    if !color.is_empty() {
        result.insert("color".into(), Json::Object(color));
    }
    result
}

// --- converters -----------------------------------------------------------------------------

/// Definition meta flags used by the light converters.
#[derive(Clone, Copy, Debug, Default)]
pub struct LightMeta {
    pub turns_off_at_brightness1: bool,
    pub move_to_level_with_on_off_disable: bool,
    pub supports_hue_and_saturation: bool,
    pub supports_enhanced_hue: bool,
    pub apply_red_fix: bool,
}

/// herdsman `globalStore` values of `light_onoff_brightness` per device.
#[derive(Default)]
struct Memory {
    brightness: Option<f64>,
    turned_off_with_transition: Option<bool>,
}

static MEMORY: LazyLock<Mutex<HashMap<String, Memory>>> = LazyLock::new(Default::default);

fn memory<T>(ieee: &str, f: impl FnOnce(&mut Memory) -> T) -> T {
    f(MEMORY
        .lock()
        .expect("poisoned")
        .entry(ieee.to_string())
        .or_default())
}

/// `utils.getTransition` (`time` in 1/10 s).
fn transition(meta: &Meta) -> Result<(u16, bool)> {
    let num = |v: &Json, what: &str| -> Result<f64> {
        v.as_f64()
            .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
            .ok_or_else(|| anyhow!("{what} must be a number, got {v}"))
    };
    if let Some(t) = meta.message.get("transition").filter(|v| !v.is_null()) {
        return Ok(((num(t, "transition")? * 10.0) as u16, true));
    }
    if let Some(t) = meta
        .options
        .get("transition")
        .filter(|v| !v.is_null() && v.as_str() != Some(""))
    {
        return Ok(((num(t, "transition")? * 10.0) as u16, true));
    }
    Ok((0, false))
}

/// Trailing `optionsMask` / `optionsOverride` of level / color commands.
fn with_options(mut payload: Vec<u8>) -> Vec<u8> {
    payload.extend_from_slice(&[0, 0]);
    payload
}

fn level_command(id: u8, level: u8, transtime: u16) -> Action {
    let mut p = vec![level];
    p.extend_from_slice(&transtime.to_le_bytes());
    command("genLevelCtrl", id, with_options(p))
}

const MOVE_TO_LEVEL: u8 = 0x00;
const MOVE_TO_LEVEL_WITH_ON_OFF: u8 = 0x04;

fn state_str<'a>(meta: &Meta<'a>) -> Option<&'a str> {
    meta.state.get("state").and_then(Json::as_str)
}

/// `tz.light_onoff_brightness.convertSet`
fn onoff_brightness_set(lm: LightMeta, meta: &Meta) -> Result<SetResult> {
    let message = meta.message;
    let ieee = meta.device.ieee_addr.as_str();
    let (transtime, specified) = transition(meta)?;
    // undefined: None, null / non-string: Some(None)
    let mut state: Option<Option<String>> = message
        .get("state")
        .map(|s| s.as_str().map(str::to_lowercase));
    let mut brightness: Option<f64> = if let Some(b) =
        message.get("brightness").filter(|v| !v.is_null())
    {
        Some(
            b.as_f64()
                .or_else(|| b.as_str().and_then(|s| s.parse().ok()))
                .unwrap_or(f64::NAN),
        )
    } else {
        message
            .get("brightness_percent")
            .filter(|v| !v.is_null())
            .map(|b| map_number_range(b.as_f64().unwrap_or(f64::NAN), 0.0, 100.0, 0.0, 255.0, 0))
    };
    if brightness == Some(255.0) {
        brightness = Some(254.0);
    }
    if let Some(b) = brightness
        && (b.is_nan() || !(0.0..=254.0).contains(&b))
    {
        bail!(
            "Brightness value of message: '{}' invalid, must be a number >= 0 and =< 254",
            Json::Object(message.clone())
        );
    }
    if let Some(Some(s)) = &state
        && !["on", "off", "toggle"].contains(&s.as_str())
    {
        bail!(
            "State value of message: '{}' invalid, must be 'ON', 'OFF' or 'TOGGLE'",
            Json::Object(message.clone())
        );
    }
    if !matches!(state, Some(Some(_))) && brightness.is_none() {
        bail!(
            "At least one of \"brightness\" or \"state\" must have a value: '{}'",
            Json::Object(message.clone())
        );
    }
    if state.is_none() {
        state = Some(Some(if lm.move_to_level_with_on_off_disable {
            state_str(meta).unwrap_or_default().to_lowercase()
        } else if brightness == Some(0.0) {
            "off".into()
        } else {
            "on".into()
        }));
    }
    let state = state.expect("set above");
    let mut publish_brightness = brightness.is_some();
    let target = match state.as_deref() {
        Some("toggle") => Some(if state_str(meta) == Some("ON") {
            "off"
        } else {
            "on"
        }),
        Some(s) => Some(if s == "off" {
            "off"
        } else if s == "on" {
            "on"
        } else {
            s
        }),
        None => None,
    };
    let state_brightness = meta.state.get("brightness").and_then(Json::as_f64);

    if target == Some("off") {
        brightness = if specified || brightness == Some(0.0) {
            Some(0.0)
        } else {
            None
        };
        if state_brightness.is_some() && state_str(meta) == Some("ON") {
            memory(ieee, |m| {
                m.brightness = state_brightness;
                m.turned_off_with_transition = Some(brightness.is_some());
            });
        }
    } else if target == Some("on")
        && brightness.is_none()
        && (specified || memory(ieee, |m| m.turned_off_with_transition == Some(true)))
    {
        // OnLevel: `level_config.on_level` from the state, else the cached attribute
        let on_level = meta
            .state
            .get("level_config")
            .and_then(|l| l.get("on_level"))
            .cloned()
            .or_else(|| meta.cached("genLevelCtrl", "onLevel").cloned())
            .unwrap_or(json!(0));
        let on_level = if on_level == json!(0) {
            json!("previous")
        } else {
            on_level
        };
        brightness = Some(if on_level == json!(255) || on_level == json!("previous") {
            memory(ieee, |m| m.brightness)
                .or(state_brightness)
                .unwrap_or(254.0)
        } else {
            on_level.as_f64().unwrap_or(254.0)
        });
        publish_brightness = true;
    }

    let Some(mut b) = brightness else {
        let mut result = on_off_set(state.as_ref().map(|s| json!(s)).as_ref(), meta)?;
        if result.state.get("state") == Some(&json!("ON")) && state_brightness == Some(0.0) {
            result.state.insert("brightness".into(), json!(1));
        }
        return Ok(result);
    };
    if b == 0.0 && (target == Some("on") || state.is_none()) {
        b = 1.0;
    }
    if b == 1.0 && lm.turns_off_at_brightness1 {
        b = 2.0;
    }
    if target != Some("off") {
        memory(ieee, |m| {
            m.brightness = Some(b);
            m.turned_off_with_transition = None;
        });
    }
    let mut actions = vec![];
    if lm.move_to_level_with_on_off_disable {
        if state_str(meta).map(str::to_lowercase).as_deref() != target {
            if target == Some("on") {
                actions.push(level_command(MOVE_TO_LEVEL, b as u8, transtime));
            }
            actions.extend(on_off_set(state.as_ref().map(|s| json!(s)).as_ref(), meta)?.actions);
        } else {
            actions.push(level_command(MOVE_TO_LEVEL, b as u8, transtime));
        }
    } else {
        let id = if state.is_none() {
            MOVE_TO_LEVEL
        } else {
            MOVE_TO_LEVEL_WITH_ON_OFF
        };
        actions.push(level_command(id, b as u8, transtime));
    }
    let mut result = Payload::new();
    if publish_brightness {
        result.insert("brightness".into(), number_json(b));
    }
    if state.is_some() && !lm.move_to_level_with_on_off_disable {
        result.insert("state".into(), json!(if b == 0.0 { "OFF" } else { "ON" }));
    }
    Ok(SetResult {
        actions,
        state: result,
    })
}

/// `tz.light_onoff_brightness`; with `transition_fix` herdsman's `TS0505B_1_transitionFixesOnOffBrightness`
/// (Tuya TS0505B: transition 0 behaves like 1 s, a transition to off overrides a later on).
pub fn tz_light_onoff_brightness(lm: LightMeta, transition_fix: bool) -> ToZigbee {
    ToZigbee {
        endpoints: None,
        keys: [
            "state",
            "brightness",
            "brightness_percent",
            "on_time",
            "off_wait_time",
        ]
        .map(String::from)
        .to_vec(),
        options: vec![presets::transition()],
        set: Some(SetImpl::Native(Arc::new(move |_, _, meta| {
            if !transition_fix {
                return onoff_brightness_set(lm, meta);
            }
            let (time, _) = transition(meta)?;
            let mut seconds = f64::from(time) / 10.0;
            let mut message = meta.message.clone();
            if seconds == 0.0 {
                let wanted = message
                    .get("state")
                    .and_then(Json::as_str)
                    .map(str::to_lowercase);
                if wanted.as_deref() == Some("off") {
                    message = Payload::from_iter([("state".to_string(), json!("OFF"))]);
                } else {
                    seconds = 0.1;
                    message.insert("transition".into(), json!(seconds));
                }
            }
            let patched = Meta {
                message: &message,
                ..*meta
            };
            let mut result = onoff_brightness_set(lm, &patched)?;
            if seconds != 0.0 {
                let ms = (seconds * 1000.0) as u64 + 100;
                result.actions.push(Action::Delayed {
                    ms,
                    action: Box::new(read("genOnOff", &["onOff"])),
                });
            }
            Ok(result)
        }))),
        get: Some(GetImpl::Native(Arc::new(|key, _| {
            Ok(match key {
                "brightness" => vec![read("genLevelCtrl", &["currentLevel"])],
                "state" => vec![read("genOnOff", &["onOff"])],
                _ => vec![],
            })
        }))),
    }
}

fn ignore(key: &str) -> ToZigbee {
    ToZigbee {
        endpoints: None,
        keys: vec![key.into()],
        options: vec![],
        set: Some(SetImpl::Native(Arc::new(
            |_, _, _| Ok(SetResult::default()),
        ))),
        get: None,
    }
}

fn set_only(
    keys: &[&str],
    options: Vec<Expose>,
    f: impl Fn(&str, &Json, &Meta) -> Result<SetResult> + Send + Sync + 'static,
) -> ToZigbee {
    ToZigbee {
        endpoints: None,
        keys: keys.iter().map(|k| (*k).to_string()).collect(),
        options,
        set: Some(SetImpl::Native(Arc::new(f))),
        get: None,
    }
}

fn number(value: &Json, key: &str) -> Result<f64> {
    value
        .as_f64()
        .or_else(|| value.as_str().and_then(|s| s.parse().ok()))
        .ok_or_else(|| anyhow!("{key} must be a number, got {value}"))
}

/// `tz.light_brightness_move`
fn tz_brightness_move() -> ToZigbee {
    set_only(
        &["brightness_move", "brightness_move_onoff"],
        vec![],
        |key, value, _| {
            if value == &json!("stop") || value.as_f64() == Some(0.0) {
                return Ok(SetResult {
                    actions: vec![
                        command("genLevelCtrl", 0x03, vec![0, 0]),
                        Action::Delayed {
                            ms: 500,
                            action: Box::new(read("genOnOff", &["onOff"])),
                        },
                        Action::Delayed {
                            ms: 500,
                            action: Box::new(read("genLevelCtrl", &["currentLevel"])),
                        },
                    ],
                    state: Payload::new(),
                });
            }
            let v = number(value, key)?;
            let id = if key.ends_with("onoff") { 0x05 } else { 0x01 };
            let payload = with_options(vec![if v > 0.0 { 0 } else { 1 }, v.abs().min(255.0) as u8]);
            Ok(SetResult {
                actions: vec![command("genLevelCtrl", id, payload)],
                state: Payload::new(),
            })
        },
    )
}

/// `tz.light_brightness_step`
fn tz_brightness_step(lm: LightMeta) -> ToZigbee {
    set_only(
        &["brightness_step", "brightness_step_onoff"],
        vec![presets::transition()],
        move |key, value, meta| {
            let on_off = key.ends_with("_onoff");
            let v = number(value, key)?;
            let (transtime, _) = transition(meta)?;
            let mut p = vec![if v > 0.0 { 0 } else { 1 }, v.abs().min(255.0) as u8];
            p.extend_from_slice(&transtime.to_le_bytes());
            let mut actions = vec![command(
                "genLevelCtrl",
                if on_off { 0x06 } else { 0x02 },
                with_options(p),
            )];
            let mut state = Payload::new();
            if let Some(current) = meta.state.get("brightness").and_then(Json::as_f64) {
                let is_on = state_str(meta) == Some("ON");
                let mut b = if on_off || is_on {
                    current + v
                } else {
                    current
                };
                if v == 0.0 {
                    actions.push(read("genLevelCtrl", &["currentLevel"]));
                }
                b = b
                    .min(254.0)
                    .max(if on_off || state_str(meta) == Some("OFF") {
                        0.0
                    } else {
                        1.0
                    });
                if lm.turns_off_at_brightness1 {
                    if on_off && v < 0.0 && b == 1.0 {
                        b = 0.0;
                    } else if on_off && v > 0.0 && current == 0.0 {
                        b += 1.0;
                    }
                }
                state.insert("brightness".into(), number_json(b));
                state.insert("state".into(), json!(if b == 0.0 { "OFF" } else { "ON" }));
            }
            Ok(SetResult { actions, state })
        },
    )
}

/// `tz.light_colortemp.convertSet`
fn colortemp_set(key: &str, value: &Json, meta: &Meta) -> Result<SetResult> {
    let range = color_temp_range(meta);
    let mut value = value.clone();
    if key == "color_temp_percent" {
        let v = number(&value, key)?;
        value = json!(
            map_number_range(
                v,
                0.0,
                100.0,
                range.0.unwrap_or(154.0),
                range.1.unwrap_or(500.0),
                0
            )
            .to_string()
        );
    }
    if let Some(s) = value.as_str() {
        let preset = match s {
            "warmest" => range.1.map(Json::from),
            "warm" => Some(json!(454)),
            "neutral" => Some(json!(370)),
            "cool" => Some(json!(250)),
            "coolest" => range.0.map(Json::from),
            _ => None,
        };
        if let Some(p) = preset {
            value = p;
        } else if matches!(s, "warmest" | "coolest") {
            bail!(
                "color_temp must be a number, got '{s}' (color temperature range of the device unknown)"
            );
        }
    }
    let v = clamp_color_temp(number(&value, key)?, range);
    let (transtime, _) = transition(meta)?;
    let mut p = (v as u16).to_le_bytes().to_vec();
    p.extend_from_slice(&transtime.to_le_bytes());
    let new = Payload::from_iter([
        ("color_mode".to_string(), json!("color_temp")),
        ("color_temp".to_string(), number_json(v)),
    ]);
    Ok(SetResult {
        actions: vec![command("lightingColorCtrl", 0x0a, with_options(p))],
        state: sync_color_state(&new, meta.state, range, meta.options),
    })
}

/// `tz.light_color.convertSet`
fn color_set(lm: LightMeta, value: &Json, meta: &Meta) -> Result<SetResult> {
    let color = Color::from_converter_arg(value)?;
    let (transtime, _) = transition(meta)?;
    let mut new = Payload::new();
    let mut actions = vec![];
    let tt = transtime.to_le_bytes();
    match color {
        Color::Hsv(hsv) if lm.supports_hue_and_saturation => {
            new.insert("color_mode".into(), json!("hs"));
            let mut c = Map::new();
            if let Some(h) = hsv.hue {
                c.insert("hue".into(), number_json(h));
            }
            if let Some(s) = hsv.saturation {
                c.insert("saturation".into(), number_json(s));
            }
            new.insert("color".into(), Json::Object(c));
            if let Some(v) = hsv.value
                && value.is_object()
            {
                actions.push(level_command(
                    MOVE_TO_LEVEL_WITH_ON_OFF,
                    map_number_range(v, 0.0, 100.0, 0.0, 254.0, 0) as u8,
                    transtime,
                ));
            }
            match (hsv.hue, hsv.saturation) {
                (Some(h), Some(s)) => {
                    let sat = map_number_range(s, 0.0, 100.0, 0.0, 254.0, 0) as u8;
                    if lm.supports_enhanced_hue {
                        let mut p = (map_number_range(h, 0.0, 360.0, 0.0, 65535.0, 0) as u16)
                            .to_le_bytes()
                            .to_vec();
                        p.push(sat);
                        p.extend_from_slice(&tt);
                        actions.push(command("lightingColorCtrl", 0x43, with_options(p)));
                    } else {
                        let mut p = vec![map_number_range(h, 0.0, 360.0, 0.0, 254.0, 0) as u8, sat];
                        p.extend_from_slice(&tt);
                        actions.push(command("lightingColorCtrl", 0x06, with_options(p)));
                    }
                }
                (Some(h), None) => {
                    let direction =
                        value.get("direction").and_then(Json::as_u64).unwrap_or(0) as u8;
                    if lm.supports_enhanced_hue {
                        let mut p = (map_number_range(h, 0.0, 360.0, 0.0, 65535.0, 0) as u16)
                            .to_le_bytes()
                            .to_vec();
                        p.push(direction);
                        p.extend_from_slice(&tt);
                        actions.push(command("lightingColorCtrl", 0x40, with_options(p)));
                    } else {
                        let mut p = vec![
                            map_number_range(h, 0.0, 360.0, 0.0, 254.0, 0) as u8,
                            direction,
                        ];
                        p.extend_from_slice(&tt);
                        actions.push(command("lightingColorCtrl", 0x00, with_options(p)));
                    }
                }
                (None, Some(s)) => {
                    let mut p = vec![map_number_range(s, 0.0, 100.0, 0.0, 254.0, 0) as u8];
                    p.extend_from_slice(&tt);
                    actions.push(command("lightingColorCtrl", 0x03, with_options(p)));
                }
                (None, None) => {}
            }
        }
        _ => {
            let mut xy = match color {
                Color::Rgb(rgb) => rgb.gamma_corrected().to_xy().rounded(4),
                Color::Hsv(hsv) => hsv.to_xy().rounded(4),
                Color::Xy(xy) => xy,
            };
            if lm.apply_red_fix && xy.0 == 0.701 && xy.1 == 0.299 {
                xy = Xy(0.7006, 0.2993);
            }
            new.insert("color_mode".into(), json!("xy"));
            new.insert(
                "color".into(),
                json!({"x": number_json(xy.0), "y": number_json(xy.1)}),
            );
            let mut p = (map_number_range(xy.0, 0.0, 1.0, 0.0, 65535.0, 0) as u16)
                .to_le_bytes()
                .to_vec();
            p.extend_from_slice(
                &(map_number_range(xy.1, 0.0, 1.0, 0.0, 65535.0, 0) as u16).to_le_bytes(),
            );
            p.extend_from_slice(&tt);
            actions.push(command("lightingColorCtrl", 0x07, with_options(p)));
        }
    }
    Ok(SetResult {
        actions,
        state: sync_color_state(&new, meta.state, color_temp_range(meta), meta.options),
    })
}

/// `light.readColorAttributes`
fn color_attributes(lm: LightMeta, meta: &Meta, extra: &[&str]) -> Vec<String> {
    let mut attrs = vec!["colorMode".to_string()];
    let color = meta.message.get("color").filter(|c| !c.is_null());
    let wants =
        |k: &str| color.is_none() || color.is_some_and(|c| c.get(k).is_some_and(|v| !v.is_null()));
    if wants("x") {
        attrs.push("currentX".into());
    }
    if wants("y") {
        attrs.push("currentY".into());
    }
    if lm.supports_hue_and_saturation {
        if wants("hue") {
            attrs.push(
                if lm.supports_enhanced_hue {
                    "enhancedCurrentHue"
                } else {
                    "currentHue"
                }
                .into(),
            );
        }
        if wants("saturation") {
            attrs.push("currentSaturation".into());
        }
    }
    attrs.extend(extra.iter().map(|a| (*a).to_string()));
    attrs
}

fn read_owned(cluster: &str, attributes: Vec<String>) -> Action {
    Action::Zcl(ZclAction::Read {
        endpoint: None,
        cluster: cluster.into(),
        attributes,
        manufacturer_code: None,
    })
}

/// `tz.light_color_colortemp` / `tz.light_colortemp` / `tz.light_color`
fn tz_color(lm: LightMeta, color: bool, color_temp: bool) -> ToZigbee {
    let mut keys = vec![];
    if color {
        keys.push("color".to_string());
    }
    if color_temp {
        keys.extend(["color_temp".to_string(), "color_temp_percent".to_string()]);
    }
    ToZigbee {
        endpoints: None,
        keys,
        options: vec![presets::color_sync(), presets::transition()],
        set: Some(SetImpl::Native(Arc::new(
            move |key, value, meta| match key {
                "color" => color_set(lm, value, meta),
                _ => colortemp_set(key, value, meta),
            },
        ))),
        get: Some(GetImpl::Native(Arc::new(move |_, meta| {
            Ok(vec![match (color, color_temp) {
                (true, true) => read_owned(
                    "lightingColorCtrl",
                    color_attributes(lm, meta, &["colorTemperature"]),
                ),
                (true, false) => read_owned("lightingColorCtrl", color_attributes(lm, meta, &[])),
                _ => read("lightingColorCtrl", &["colorMode", "colorTemperature"]),
            }])
        }))),
    }
}

fn tz_color_mode() -> ToZigbee {
    ToZigbee {
        endpoints: None,
        keys: vec!["color_mode".into()],
        options: vec![],
        set: None,
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![read("lightingColorCtrl", &["colorMode"])])
        }))),
    }
}

fn tz_color_options() -> ToZigbee {
    ToZigbee {
        endpoints: None,
        keys: vec!["color_options".into()],
        options: vec![],
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            if !value.is_object() {
                bail!("'{key}' must be an object");
            }
            let options = i64::from(
                value
                    .get("execute_if_off")
                    .and_then(Json::as_bool)
                    .unwrap_or(false),
            );
            Ok(SetResult {
                actions: vec![super::native::write(
                    "lightingColorCtrl",
                    "options",
                    json!(options),
                )],
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![read("lightingColorCtrl", &["options"])])
        }))),
    }
}

/// `tz.light_colortemp_move`
fn tz_colortemp_move() -> ToZigbee {
    set_only(
        &["colortemp_move", "color_temp_move"],
        vec![],
        |key, value, meta| {
            let (mut minimum, mut maximum) = (0.0, 600.0);
            let (rate, movemode) = if let Some(s) = value.as_str() {
                minimum = 153.0;
                maximum = 370.0;
                let rate = meta
                    .message
                    .get("rate")
                    .filter(|v| !v.is_null())
                    .map_or(Ok(55.0), |r| number(r, "rate"))?;
                match s.to_lowercase().as_str() {
                    "stop" | "release" | "0" => (1.0, 0),
                    "up" | "1" => (rate, 1),
                    "down" => (rate, 3),
                    _ => bail!(
                        "{key}: invalid string value \"{s}\". Expected \"stop\", \"release\", \"0\", \"up\", \"1\", or \"down\""
                    ),
                }
            } else if let Some(n) = value.as_f64() {
                if n == 0.0 {
                    (1.0, 0)
                } else {
                    (n.abs(), if n > 0.0 { 1 } else { 3 })
                }
            } else if value.is_object() {
                let r = value
                    .get("rate")
                    .filter(|v| !v.is_null())
                    .ok_or_else(|| anyhow!("{key}: object must contain 'rate' property"))?;
                let r = number(r, &format!("{key}.rate"))?;
                if let Some(m) = value.get("minimum").filter(|v| !v.is_null()) {
                    minimum = number(m, &format!("{key}.minimum"))?;
                }
                if let Some(m) = value.get("maximum").filter(|v| !v.is_null()) {
                    maximum = number(m, &format!("{key}.maximum"))?;
                }
                if minimum >= maximum {
                    bail!("{key}: minimum ({minimum}) must be less than maximum ({maximum})");
                }
                if r == 0.0 {
                    (1.0, 0)
                } else {
                    (r.abs(), if r > 0.0 { 1 } else { 3 })
                }
            } else {
                bail!(
                    "{key}: invalid value type. Expected number, string, or object with rate property"
                );
            };
            let mut p = vec![movemode];
            p.extend_from_slice(&(rate as u16).to_le_bytes());
            p.extend_from_slice(&(minimum as u16).to_le_bytes());
            p.extend_from_slice(&(maximum as u16).to_le_bytes());
            let mut actions = vec![command("lightingColorCtrl", 0x4b, with_options(p))];
            if movemode == 0 {
                actions.push(Action::Delayed {
                    ms: 100,
                    action: Box::new(read(
                        "lightingColorCtrl",
                        &["colorTemperature", "colorMode"],
                    )),
                });
            }
            Ok(SetResult {
                actions,
                state: Payload::new(),
            })
        },
    )
}

/// `tz.light_colortemp_step`
fn tz_colortemp_step() -> ToZigbee {
    set_only(
        &["color_temp_step"],
        vec![presets::transition()],
        |key, value, meta| {
            let v = number(value, key)?;
            let (transtime, _) = transition(meta)?;
            let mut p = vec![if v > 0.0 { 1 } else { 3 }];
            p.extend_from_slice(&(v.abs() as u16).to_le_bytes());
            p.extend_from_slice(&transtime.to_le_bytes());
            p.extend_from_slice(&0u16.to_le_bytes());
            p.extend_from_slice(&600u16.to_le_bytes());
            let ms = 100 + u64::from(transtime) * 100;
            Ok(SetResult {
                actions: vec![
                    command("lightingColorCtrl", 0x4c, with_options(p)),
                    Action::Delayed {
                        ms,
                        action: Box::new(read("lightingColorCtrl", &["colorTemperature"])),
                    },
                ],
                state: Payload::new(),
            })
        },
    )
}

/// `tz.light_colortemp_startup`
fn tz_colortemp_startup() -> ToZigbee {
    ToZigbee {
        endpoints: None,
        keys: vec!["color_temp_startup".into()],
        options: vec![],
        set: Some(SetImpl::Native(Arc::new(|key, value, meta| {
            let range = color_temp_range(meta);
            let preset = |s: &str| match s {
                "warmest" => range.1,
                "warm" => Some(454.0),
                "neutral" => Some(370.0),
                "cool" => Some(250.0),
                "coolest" => range.0,
                "previous" => Some(65535.0),
                _ => None,
            };
            let mut v = match value.as_str().and_then(preset) {
                Some(p) => p,
                None => number(value, key)?,
            };
            if v != 65535.0 {
                v = clamp_color_temp(v, range);
            }
            Ok(SetResult {
                actions: vec![super::native::write(
                    "lightingColorCtrl",
                    "startUpColorTemperature",
                    number_json(v),
                )],
                state: Payload::from_iter([(key.to_string(), number_json(v))]),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![read(
                "lightingColorCtrl",
                &["startUpColorTemperature"],
            )])
        }))),
    }
}

/// `tz.light_hue_saturation_move.convertSet` for `hue_move` / `saturation_move`.
fn hue_saturation_move(key: &str, value: &Json) -> Result<Vec<Action>> {
    let hue = key == "hue_move";
    let stop = value == &json!("stop") || value.as_f64() == Some(0.0);
    let (rate, movemode) = if stop {
        (1.0, 0)
    } else {
        let v = number(value, key)?;
        (v.abs(), if v > 0.0 { 1 } else { 3 })
    };
    let mut actions = vec![command(
        "lightingColorCtrl",
        if hue { 0x01 } else { 0x04 },
        with_options(vec![movemode, rate.min(255.0) as u8]),
    )];
    if stop {
        let attr = if hue {
            "currentHue"
        } else {
            "currentSaturation"
        };
        actions.push(Action::Delayed {
            ms: 100,
            action: Box::new(read("lightingColorCtrl", &[attr, "colorMode"])),
        });
    }
    Ok(actions)
}

fn tz_hue_saturation_move() -> ToZigbee {
    set_only(&["hue_move", "saturation_move"], vec![], |key, value, _| {
        Ok(SetResult {
            actions: hue_saturation_move(key, value)?,
            state: Payload::new(),
        })
    })
}

/// `tz.light_hue_saturation_step`
fn tz_hue_saturation_step() -> ToZigbee {
    set_only(
        &["hue_step", "saturation_step"],
        vec![presets::transition()],
        |key, value, meta| {
            let v = number(value, key)?;
            let hue = key == "hue_step";
            let (transtime, _) = transition(meta)?;
            let p = vec![
                if v > 0.0 { 1 } else { 3 },
                v.abs().min(255.0) as u8,
                transtime.min(255) as u8,
            ];
            let attr = if hue {
                "currentHue"
            } else {
                "currentSaturation"
            };
            Ok(SetResult {
                actions: vec![
                    command(
                        "lightingColorCtrl",
                        if hue { 0x02 } else { 0x05 },
                        with_options(p),
                    ),
                    Action::Delayed {
                        ms: 100 + u64::from(transtime) * 100,
                        action: Box::new(read("lightingColorCtrl", &[attr, "colorMode"])),
                    },
                ],
                state: Payload::new(),
            })
        },
    )
}

/// `tz.effect`
fn tz_effect() -> ToZigbee {
    set_only(&["effect", "alert", "flash"], vec![], |key, value, meta| {
        if key != "effect" {
            bail!("'{key}' is deprecated and not supported");
        }
        let v = value
            .as_str()
            .ok_or_else(|| anyhow!("'{key}' must be a string"))?
            .to_lowercase();
        let actions = match v.as_str() {
            "colorloop" => {
                let t = meta
                    .message
                    .get("transition")
                    .filter(|v| !v.is_null())
                    .map_or(Ok(15.0), |t| number(t, "transition"))?;
                let speed = (255.0 / t).round().clamp(1.0, 255.0);
                hue_saturation_move("hue_move", &json!(speed))?
            }
            "stop_colorloop" => hue_saturation_move("hue_move", &json!("stop"))?,
            _ => {
                let table: Vec<(String, Json)> = [
                    ("blink", 0),
                    ("breathe", 1),
                    ("okay", 2),
                    ("channel_change", 11),
                    ("finish_effect", 254),
                    ("stop_effect", 255),
                ]
                .iter()
                .map(|(k, v)| ((*k).to_string(), json!(v)))
                .collect();
                let id = lookup(&json!(v), &table)?.as_u64().unwrap_or(0) as u8;
                vec![command("genIdentify", 0x40, vec![id, 0])]
            }
        };
        Ok(SetResult {
            actions,
            state: Payload::new(),
        })
    })
}

fn fz_native(
    cluster: &str,
    f: impl Fn(&super::ZclMessage, &Meta) -> Option<Payload> + Send + Sync + 'static,
    options: Vec<Expose>,
) -> FromZigbee {
    FromZigbee {
        cluster: cluster.into(),
        types: vec!["attributeReport".into(), "readResponse".into()],
        options,
        convert: FzImpl::Native(Arc::new(f)),
    }
}

/// `fz.brightness`
fn fz_brightness() -> FromZigbee {
    fz_native(
        "genLevelCtrl",
        |msg, meta| {
            let v = msg.data.get("currentLevel")?;
            Some(Payload::from_iter([(
                meta.postfix("brightness", msg),
                v.clone(),
            )]))
        },
        vec![],
    )
}

/// `fz.color_colortemp`
fn fz_color_colortemp() -> FromZigbee {
    fz_native(
        "lightingColorCtrl",
        |msg, meta| {
            let d = &msg.data;
            let n = |k: &str| d.get(k).and_then(Json::as_f64);
            let mut result = Payload::new();
            if let Some(v) = d.get("colorTemperature") {
                result.insert("color_temp".into(), v.clone());
            }
            if let Some(v) = d.get("startUpColorTemperature") {
                result.insert("color_temp_startup".into(), v.clone());
            }
            if let Some(v) = d.get("colorMode") {
                let mode = match v.as_u64() {
                    Some(0) => json!("hs"),
                    Some(1) => json!("xy"),
                    Some(2) => json!("color_temp"),
                    _ => v.clone(),
                };
                result.insert("color_mode".into(), mode);
            }
            if [
                "currentX",
                "currentY",
                "currentSaturation",
                "currentHue",
                "enhancedCurrentHue",
            ]
            .iter()
            .any(|k| d.contains_key(*k))
            {
                let mut c = Map::new();
                if let Some(x) = n("currentX") {
                    c.insert(
                        "x".into(),
                        number_json(map_number_range(x, 0.0, 65535.0, 0.0, 1.0, 4)),
                    );
                }
                if let Some(y) = n("currentY") {
                    c.insert(
                        "y".into(),
                        number_json(map_number_range(y, 0.0, 65535.0, 0.0, 1.0, 4)),
                    );
                }
                if let Some(s) = n("currentSaturation") {
                    c.insert(
                        "saturation".into(),
                        number_json(map_number_range(s, 0.0, 254.0, 0.0, 100.0, 0)),
                    );
                }
                if let Some(h) = n("currentHue") {
                    c.insert(
                        "hue".into(),
                        number_json(map_number_range(h, 0.0, 254.0, 0.0, 360.0, 0)),
                    );
                }
                if let Some(h) = n("enhancedCurrentHue") {
                    c.insert(
                        "hue".into(),
                        number_json(map_number_range(h, 0.0, 65535.0, 0.0, 360.0, 1)),
                    );
                }
                result.insert("color".into(), Json::Object(c));
            }
            if let Some(o) = n("options") {
                result.insert(
                    "color_options".into(),
                    json!({"execute_if_off": (o as u64) & 1 > 0}),
                );
            }
            let synced =
                sync_color_state(&result, meta.state, color_temp_range(meta), meta.options);
            result.extend(synced);
            Some(result)
        },
        vec![presets::color_sync()],
    )
}

// --- extends --------------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct ColorArgs {
    pub modes: Vec<String>,
    pub apply_red_fix: bool,
    pub enhanced_hue: bool,
}

#[derive(Clone, Debug)]
pub struct LightArgs {
    pub effect: bool,
    pub power_on_behavior: bool,
    pub configure_reporting: bool,
    pub brightness: bool,
    /// `(range, startup)`
    pub color_temp: Option<([i64; 2], bool)>,
    pub color: Option<ColorArgs>,
    pub turns_off_at_brightness1: bool,
    pub move_to_level_with_on_off_disable: bool,
}

impl Default for LightArgs {
    fn default() -> Self {
        Self {
            effect: true,
            power_on_behavior: true,
            configure_reporting: false,
            brightness: true,
            color_temp: None,
            color: None,
            turns_off_at_brightness1: false,
            move_to_level_with_on_off_disable: false,
        }
    }
}

impl LightArgs {
    pub fn meta(&self) -> LightMeta {
        LightMeta {
            turns_off_at_brightness1: self.turns_off_at_brightness1,
            move_to_level_with_on_off_disable: self.move_to_level_with_on_off_disable,
            supports_hue_and_saturation: self
                .color
                .as_ref()
                .is_some_and(|c| c.modes.iter().any(|m| m == "hs")),
            supports_enhanced_hue: self.color.as_ref().is_some_and(|c| c.enhanced_hue),
            apply_red_fix: self.color.as_ref().is_some_and(|c| c.apply_red_fix),
        }
    }
}

/// `m.light()`
pub fn light(args: &LightArgs) -> Extend {
    let lm = args.meta();
    let mut light = Expose::light();
    if args.brightness {
        light = light.with_brightness();
    }
    let mut from_zigbee = vec![fz_on_off()];
    if args.brightness {
        from_zigbee.push(fz_brightness());
    }
    let mut to_zigbee = vec![
        if args.brightness {
            tz_light_onoff_brightness(lm, false)
        } else {
            super::native::tz_on_off()
        },
        ignore("transition"),
    ];
    if args.brightness {
        to_zigbee.extend([ignore("rate"), tz_brightness_move(), tz_brightness_step(lm)]);
    }
    if args.color_temp.is_some() || args.color.is_some() {
        from_zigbee.push(fz_color_colortemp());
        to_zigbee.push(tz_color(
            lm,
            args.color.is_some(),
            args.color_temp.is_some(),
        ));
        to_zigbee.extend([tz_color_mode(), tz_color_options()]);
    }
    if let Some((range, startup)) = args.color_temp {
        light = light.with_color_temp(range);
        to_zigbee.extend([tz_colortemp_move(), tz_colortemp_step()]);
        if startup {
            to_zigbee.push(tz_colortemp_startup());
            light = light.with_color_temp_startup(range);
        }
    }
    if let Some(color) = &args.color {
        let modes: Vec<&str> = color.modes.iter().map(String::as_str).collect();
        light = light.with_color(&modes);
        to_zigbee.extend([tz_hue_saturation_move(), tz_hue_saturation_step()]);
    }
    let mut exposes = vec![light];
    if args.effect {
        let mut effect = presets::effect();
        if args.color.is_some()
            && let Some(v) = effect.values.as_mut()
        {
            v.extend([json!("colorloop"), json!("stop_colorloop")]);
        }
        exposes.push(effect);
        to_zigbee.push(tz_effect());
    }
    if args.power_on_behavior {
        exposes.push(presets::power_on_behavior(&[
            "off", "on", "toggle", "previous",
        ]));
        from_zigbee.push(fz_power_on_behavior());
        to_zigbee.push(tz_power_on_behavior());
    }
    // lightConfigure: power source, colorCapabilities and color temperature range
    let optional = |a: Action| Action::Optional(Box::new(a));
    let mut configure = vec![
        set_power_source_when_unknown("Mains (single phase)"),
        optional(read("lightingColorCtrl", &["colorCapabilities"])),
        optional(read(
            "lightingColorCtrl",
            &["colorTempPhysicalMin", "colorTempPhysicalMax"],
        )),
    ];
    if args.configure_reporting {
        let report = |cluster: &str, attribute: &str, min: u16| {
            Action::Zcl(ZclAction::ConfigureReporting {
                endpoint: None,
                cluster: cluster.into(),
                attribute: attribute.into(),
                min,
                max: 65000,
                change: json!(1),
            })
        };
        configure.extend([
            Action::Zcl(ZclAction::Bind {
                endpoint: None,
                cluster: "genOnOff".into(),
            }),
            report("genOnOff", "onOff", 0),
        ]);
        if args.brightness {
            configure.extend([
                Action::Zcl(ZclAction::Bind {
                    endpoint: None,
                    cluster: "genLevelCtrl".into(),
                }),
                report("genLevelCtrl", "currentLevel", 5),
            ]);
        }
        if args.color_temp.is_some() || args.color.is_some() {
            configure.push(Action::Zcl(ZclAction::Bind {
                endpoint: None,
                cluster: "lightingColorCtrl".into(),
            }));
        }
        if args.color_temp.is_some() {
            configure.push(report("lightingColorCtrl", "colorTemperature", 10));
        }
        if let Some(c) = &args.color {
            if c.modes.iter().any(|m| m == "xy") {
                configure.extend([
                    report("lightingColorCtrl", "currentX", 10),
                    report("lightingColorCtrl", "currentY", 10),
                ]);
            }
            if c.modes.iter().any(|m| m == "hs") {
                let hue = if c.enhanced_hue {
                    "enhancedCurrentHue"
                } else {
                    "currentHue"
                };
                configure.extend([
                    report("lightingColorCtrl", hue, 10),
                    report("lightingColorCtrl", "currentSaturation", 10),
                ]);
            }
        }
    }
    configure.push(set_power_source_when_unknown("Mains (single phase)"));
    Extend {
        exposes,
        from_zigbee,
        to_zigbee,
        configure,
        ..Default::default()
    }
}

/// `tuyaFz.brightness` (Tuya attribute 0xF000 of genLevelCtrl, 0..1000)
fn tuya_fz_brightness() -> FromZigbee {
    fz_native(
        "genLevelCtrl",
        |msg, _| {
            let v = msg.data.get("61440")?.as_f64()?;
            Some(Payload::from_iter([(
                "brightness".to_string(),
                number_json(map_number_range(v, 0.0, 1000.0, 0.0, 255.0, 0)),
            )]))
        },
        vec![],
    )
}

/// `tuya.modernExtend.tuyaLight()`; `args` must already carry the Tuya defaults
/// (no power on behavior, color temperature without startup, color with red fix).
pub fn tuya_light(args: &LightArgs, do_not_disturb: bool, color_power_on_behavior: bool) -> Extend {
    let mut ext = light(&LightArgs {
        power_on_behavior: false,
        ..args.clone()
    });
    ext.from_zigbee.push(tuya_fz_brightness());
    if do_not_disturb {
        ext.to_zigbee
            .push(set_only(&["do_not_disturb"], vec![], |key, value, _| {
                let enable = u8::from(
                    value.as_bool().unwrap_or(false) || value.as_f64().is_some_and(|v| v != 0.0),
                );
                Ok(SetResult {
                    actions: vec![command("lightingColorCtrl", 0xfa, vec![enable])],
                    state: Payload::from_iter([(key.to_string(), value.clone())]),
                })
            }));
        ext.exposes.push(
            Expose::binary("do_not_disturb", access::STATE_SET, json!(true), json!(false))
                .with_description("Controls state after power outage: false = on, true = restore previous state. Power-cycle twice to ignore this setting and force on")
                .with_category("config"),
        );
    }
    if args.color.is_some() && color_power_on_behavior {
        ext.to_zigbee.push(set_only(
            &["color_power_on_behavior"],
            vec![],
            |key, value, _| {
                let table: Vec<(String, Json)> =
                    [("initial", 0), ("previous", 1), ("customized", 2)]
                        .iter()
                        .map(|(k, v)| ((*k).to_string(), json!(v)))
                        .collect();
                let v = lookup(value, &table)?.as_u64().unwrap_or(0) as u16;
                let mut p = (v * 256).to_le_bytes().to_vec();
                p.extend_from_slice(&[0; 10]);
                Ok(SetResult {
                    actions: vec![command("lightingColorCtrl", 0xf9, p)],
                    state: Payload::from_iter([(key.to_string(), value.clone())]),
                })
            },
        ));
        ext.exposes.push(
            Expose::enumeration(
                "color_power_on_behavior",
                access::STATE_SET,
                vec![json!("initial"), json!("previous"), json!("customized")],
            )
            .with_description("Power on behavior state")
            .with_category("config"),
        );
    }
    // addTuyaLightingColorCtrlCluster
    let attr = |id: u16, name: &str| CustomAttribute {
        id,
        name: name.into(),
        data_type: dt::UINT8,
        manufacturer_code: None,
    };
    ext.custom_clusters.push(CustomCluster {
        id: 0x0300,
        name: "lightingColorCtrl".into(),
        attributes: vec![attr(0xf000, "tuyaRgbMode"), attr(0xf001, "tuyaBrightness")],
    });
    ext
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_conversions_match_herdsman() {
        // red as sent by Home Assistant
        let xy = Rgb(1.0, 0.0, 0.0).gamma_corrected().to_xy().rounded(4);
        assert_eq!(xy, Xy(0.7006, 0.2993));
        assert_eq!(js_precision_round(Xy(0.4573, 0.41).to_mireds(), 0), 366.0);
        let xy = Xy::from_mireds(250.0).unwrap();
        assert_eq!(xy.rounded(4), Xy(0.3804, 0.3767));
        assert_eq!(Xy::from_mireds(10.0), None);
        let hsv = Xy(0.701, 0.299).to_hsv().rounded(0);
        assert_eq!((hsv.hue, hsv.saturation), (Some(0.0), Some(100.0)));
        assert_eq!(map_number_range(0.5, 0.0, 1.0, 0.0, 65535.0, 0), 32768.0);
    }

    #[test]
    fn converter_args() {
        assert_eq!(
            Color::from_converter_arg(&json!({"x": 0.3, "y": "0.4"})).unwrap(),
            Color::Xy(Xy(0.3, 0.4))
        );
        assert_eq!(
            Color::from_converter_arg(&json!({"hex": "#FF0000"})).unwrap(),
            Color::Rgb(Rgb(1.0, 0.0, 0.0))
        );
        assert_eq!(
            Color::from_converter_arg(&json!("#00ff00")).unwrap(),
            Color::Rgb(Rgb(0.0, 1.0, 0.0))
        );
        assert_eq!(
            Color::from_converter_arg(&json!({"rgb": "0,0,255"})).unwrap(),
            Color::Rgb(Rgb(0.0, 0.0, 1.0))
        );
        assert!(Color::from_converter_arg(&json!({"foo": 1})).is_err());
    }

    #[test]
    fn sync_color_state_from_color_temp() {
        let old = json!({"color": {"x": 0.3, "y": 0.3}, "color_temp": 300})
            .as_object()
            .cloned()
            .unwrap();
        let new = json!({"color_mode": "color_temp", "color_temp": 250})
            .as_object()
            .cloned()
            .unwrap();
        let out = sync_color_state(&new, &old, (Some(153.0), Some(500.0)), &Payload::new());
        assert_eq!(
            Json::Object(out),
            json!({"color_mode": "color_temp", "color_temp": 250, "color": {"x": 0.3804, "y": 0.3767}})
        );
    }
}
