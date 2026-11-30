//! The `manuSpecificPhilips2` state / `multiColor` payload (herdsman `EncodeManuSpecificPhilips2`
//! / `DecodeManuSpecificPhilips2`, Bifrost's Hue Zigbee format) and the gradient scene encoding
//! (`encodeGradientColors`).

use anyhow::{Result, bail};

use crate::devices::light::{Rgb, Xy};
use crate::js;

/// `GRADIENT_COLORS_MAX_X` / `GRADIENT_COLORS_MAX_Y`
const MAX_X: f64 = 0.7347;
const MAX_Y: f64 = 0.8264;

/// Flags (`HueFlags`)
const ON_OFF: u16 = 0x0001;
const BRIGHTNESS: u16 = 0x0002;
const COLOR_MIREK: u16 = 0x0004;
const COLOR_XY: u16 = 0x0008;
const FADE_SPEED: u16 = 0x0010;
const EFFECT_TYPE: u16 = 0x0020;
const GRADIENT_PARAMS: u16 = 0x0040;
const EFFECT_SPEED: u16 = 0x0080;
const GRADIENT_COLORS: u16 = 0x0100;

/// The Hue effects (`effectLookupAll`, `HueEffectType`), by name.
pub const EFFECTS: [(&str, u8); 12] = [
    ("candle", 1),
    ("fireplace", 2),
    ("colorloop", 3),
    ("sunrise", 9),
    ("sparkle", 10),
    ("opal", 11),
    ("glisten", 12),
    ("sunset", 13),
    ("underwater", 14),
    ("cosmos", 15),
    ("sunbeam", 16),
    ("enchant", 17),
];

pub fn effect_type(name: &str) -> Option<u8> {
    EFFECTS.iter().find(|(n, _)| *n == name).map(|(_, t)| *t)
}

/// `effectNames`: the name of an effect type (`none` for 0)
pub fn effect_name(t: u8) -> Option<&'static str> {
    if t == 0 {
        return Some("none");
    }
    EFFECTS.iter().find(|(_, x)| *x == t).map(|(n, _)| *n)
}

/// `HueGradientStyle` by name
pub fn gradient_style(name: &str) -> Option<u8> {
    match name.to_lowercase().as_str() {
        "linear" => Some(0),
        "scattered" => Some(2),
        "mirrored" => Some(4),
        _ => None,
    }
}

pub fn gradient_style_name(style: u8) -> &'static str {
    match style {
        0 => "linear",
        2 => "scattered",
        4 => "mirrored",
        _ => "unknown",
    }
}

/// `Philips2Data`: every field optional; numbers as JavaScript has them (DataView truncates).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Philips2Data {
    pub on_off: Option<bool>,
    pub brightness: Option<f64>,
    pub color_mirek: Option<f64>,
    pub color_xy: Option<Xy>,
    pub fade_speed: Option<f64>,
    pub effect_type: Option<u8>,
    /// `(style, colors)`
    pub gradient_colors: Option<(u8, Vec<Xy>)>,
    pub effect_speed: Option<f64>,
    /// `(scale, offset)`
    pub gradient_params: Option<(f64, f64)>,
}

/// `DataView.setUint8` / `setUint16` (ToUint8 / ToUint16 of a number)
#[expect(clippy::cast_possible_truncation, reason = "modulo 2^8 like ToUint8")]
fn u8_of(v: f64) -> u8 {
    js::to_uint32(v) as u8
}

#[expect(clippy::cast_possible_truncation, reason = "modulo 2^16 like ToUint16")]
fn u16_of(v: f64) -> u16 {
    js::to_uint32(v) as u16
}

/// `scaleFloatToIntPow2(x, bits)`
fn scale_to_int(x: f64, bits: i32) -> f64 {
    x.clamp(0.0, 1.0) * (2f64.powi(bits) - 1.0)
}

/// `scaleIntPow2ToFloat(x, bits)`
fn scale_to_float(x: f64, bits: i32) -> f64 {
    x.clamp(0.0, 2f64.powi(bits) - 1.0) / (2f64.powi(bits) - 1.0)
}

/// `Math.min(Math.max(low, x), high)` (NaN stays NaN)
pub fn clamp(x: f64, low: f64, high: f64) -> f64 {
    if x.is_nan() { x } else { x.max(low).min(high) }
}

/// `EncodeManuSpecificPhilips2(data)`: the flags and the fields in wire order.
#[expect(
    clippy::cast_possible_truncation,
    reason = "at most 9 gradient colors, 12 bit coordinates packed into bytes"
)]
pub fn encode(d: &Philips2Data) -> Vec<u8> {
    let mut out = vec![0, 0];
    let mut flags = 0u16;
    let put16 = |out: &mut Vec<u8>, v: f64| out.extend(u16_of(v).to_le_bytes());
    if let Some(on) = d.on_off {
        flags |= ON_OFF;
        out.push(u8::from(on));
    }
    if let Some(b) = d.brightness {
        flags |= BRIGHTNESS;
        out.push(u8_of(clamp(b, 1.0, 254.0)));
    }
    if let Some(m) = d.color_mirek {
        flags |= COLOR_MIREK;
        put16(&mut out, m);
    }
    if let Some(Xy(x, y)) = d.color_xy {
        flags |= COLOR_XY;
        put16(&mut out, scale_to_int(x, 16));
        put16(&mut out, scale_to_int(y, 16));
    }
    if let Some(f) = d.fade_speed {
        flags |= FADE_SPEED;
        put16(&mut out, f);
    }
    if let Some(t) = d.effect_type {
        flags |= EFFECT_TYPE;
        out.push(t);
    }
    if let Some((style, colors)) = &d.gradient_colors {
        flags |= GRADIENT_COLORS;
        let n = colors.len().min(9);
        out.extend([4 + 3 * n as u8, (n as u8) << 4, *style, 0, 0]);
        for Xy(x, y) in colors.iter().take(n) {
            let sx = js::to_uint32(scale_to_int(x / MAX_X, 12));
            let sy = js::to_uint32(scale_to_int(y / MAX_Y, 12));
            out.extend([
                (sx & 0xff) as u8,
                (((sy & 0xf) << 4) | ((sx & 0xf00) >> 8)) as u8,
                ((sy >> 4) & 0xff) as u8,
            ]);
        }
    }
    if let Some(s) = d.effect_speed {
        flags |= EFFECT_SPEED;
        out.push(u8_of(scale_to_int(s, 8)));
    }
    if let Some((scale, offset)) = d.gradient_params {
        flags |= GRADIENT_PARAMS;
        // Math.round(clamp(v * 8, 0, 255))
        out.push(u8_of((clamp(scale * 8.0, 0.0, 255.0) + 0.5).floor()));
        out.push(u8_of((clamp(offset * 8.0, 0.0, 255.0) + 0.5).floor()));
    }
    out[..2].copy_from_slice(&flags.to_le_bytes());
    out
}

/// `DecodeManuSpecificPhilips2(data)`; `None` when the data ends early (a DataView RangeError).
pub fn decode(data: &[u8]) -> Option<Philips2Data> {
    let byte = |p: usize| data.get(p).copied();
    let word = |p: usize| Some(f64::from(u16::from_le_bytes([byte(p)?, byte(p + 1)?])));
    let flags = u16::from_le_bytes([byte(0)?, byte(1)?]);
    let mut d = Philips2Data::default();
    let mut p = 2;
    if flags & ON_OFF != 0 {
        d.on_off = Some(byte(p)? != 0);
        p += 1;
    }
    if flags & BRIGHTNESS != 0 {
        d.brightness = Some(f64::from(byte(p)?));
        p += 1;
    }
    if flags & COLOR_MIREK != 0 {
        d.color_mirek = Some(word(p)?);
        p += 2;
    }
    if flags & COLOR_XY != 0 {
        d.color_xy = Some(Xy(
            scale_to_float(word(p)?, 16),
            scale_to_float(word(p + 2)?, 16),
        ));
        p += 4;
    }
    if flags & FADE_SPEED != 0 {
        d.fade_speed = Some(word(p)?);
        p += 2;
    }
    if flags & EFFECT_TYPE != 0 {
        d.effect_type = Some(byte(p)?);
        p += 1;
    }
    if flags & GRADIENT_COLORS != 0 {
        let size = usize::from(byte(p)?);
        let count = usize::from(byte(p + 1)? >> 4);
        let raw = byte(p + 2)?;
        let style = if matches!(raw, 0 | 2 | 4) { raw } else { 0 };
        let mut colors = vec![];
        for i in 0..count {
            let (a, b, c) = (
                u32::from(byte(p + 5 + i * 3)?),
                u32::from(byte(p + 6 + i * 3)?),
                u32::from(byte(p + 7 + i * 3)?),
            );
            colors.push(Xy(
                scale_to_float(f64::from(((b & 0xf) << 8) | a), 12) * MAX_X,
                scale_to_float(f64::from((c << 4) | ((b & 0xf0) >> 4)), 12) * MAX_Y,
            ));
        }
        d.gradient_colors = Some((style, colors));
        p += size + 1;
    }
    if flags & EFFECT_SPEED != 0 {
        d.effect_speed = Some(scale_to_float(f64::from(byte(p)?), 8));
        p += 1;
    }
    if flags & GRADIENT_PARAMS != 0 {
        d.gradient_params = Some((f64::from(byte(p)?) / 8.0, f64::from(byte(p + 1)?) / 8.0));
    }
    Some(d)
}

/// `Buffer.from(hex, "hex")`: pairs of hex digits up to the first invalid one.
pub fn hex_bytes(hex: &str) -> Vec<u8> {
    hex.as_bytes()
        .chunks_exact(2)
        .map_while(|p| u8::from_str_radix(std::str::from_utf8(p).ok()?, 16).ok())
        .collect()
}

pub fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// `Math.round(v).toString(16)` (NaN as "NaN")
#[expect(clippy::cast_possible_truncation, reason = "a rounded coordinate")]
fn js_hex(v: f64) -> String {
    let r = (v + 0.5).floor();
    if r.is_nan() {
        "NaN".into()
    } else if r < 0.0 {
        format!("-{:x}", (-r) as u64)
    } else {
        format!("{:x}", r as u64)
    }
}

/// `encodeRGBToScaledGradient(hex)`
fn scaled_gradient(hex: &str) -> String {
    let Xy(x, y) = Rgb::from_hex(hex).to_xy();
    let xx: Vec<char> = format!("{:0>3}", js_hex(x * 4095.0 / MAX_X))
        .chars()
        .collect();
    let yy: Vec<char> = format!("{:0>3}", js_hex(y * 4095.0 / MAX_Y))
        .chars()
        .collect();
    [xx[1], xx[2], yy[2], xx[0], yy[0], yy[1]].iter().collect()
}

/// `encodeGradientColors(colors, {reverse: true, style, fadeSpeed})` as hex
#[expect(
    clippy::cast_possible_truncation,
    reason = "the fade speed is clamped to 16 bits"
)]
pub fn encode_gradient(colors: &[String], style: u8, fade_speed: Option<f64>) -> Result<String> {
    if colors.len() > 9 {
        bail!("Expected up to 9 colors, got {}", colors.len());
    }
    if colors.is_empty() {
        bail!("Expected at least 1 color, got 0");
    }
    let n = colors.len();
    let fade = match fade_speed.filter(|f| f.is_finite()) {
        Some(f) => clamp((f + 0.5).floor(), 0.0, 65535.0) as u32,
        None => 4,
    };
    let encoded: String = colors.iter().rev().map(|c| scaled_gradient(c)).collect();
    Ok(format!(
        "5001{:02x}{:02x}{:02x}{:02x}{style:02x}0000{encoded}{:02x}00",
        fade & 0xff,
        (fade >> 8) & 0xff,
        1 + 3 * (n + 1),
        n << 4,
        n << 3,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_decode_round_trip() {
        let d = Philips2Data {
            on_off: Some(true),
            brightness: Some(300.0),
            color_xy: Some(Xy(0.5, 0.25)),
            fade_speed: Some(4.0),
            effect_type: Some(1),
            effect_speed: Some(0.5),
            ..Default::default()
        };
        let bytes = encode(&d);
        // flags 0x00bb, on, brightness clamped to 254, x 0x7fff, y 0x3fff, fade 4, candle,
        // speed 127 (0.5 * 255 truncated)
        assert_eq!(to_hex(&bytes), "bb0001feff7fff3f0400017f");
        let back = decode(&bytes).unwrap();
        assert_eq!(back.brightness, Some(254.0));
        assert_eq!(back.effect_type, Some(1));
        assert_eq!(encode(&Philips2Data::default()), vec![0, 0]);
        assert!(
            decode(&[0x01, 0x00]).is_none(),
            "the on/off byte is missing"
        );
    }

    #[test]
    fn gradient_encoding_matches_herdsman() {
        // encodeGradientColors(["#ff0000", "#00ff00"], {reverse: true})
        assert_eq!(
            encode_gradient(&["#ff0000".into(), "#00ff00".into()], 0, None).unwrap(),
            "500104000a20000000c153e741bf5c1000"
        );
    }
}
