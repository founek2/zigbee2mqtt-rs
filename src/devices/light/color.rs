//! Port of herdsman-converters `lib/color.ts`: RGB / XY / HSV / color temperature conversions and
//! the `color` state kept in sync with `color_mode`.

use anyhow::{Result, bail};
use serde_json::{Map, Value as Json, json};

use crate::devices::number::js_precision_round;

use crate::devices::{ConvertTarget, Meta, Payload, SetMeta, number_json};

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
    /// `ColorRGB.fromHex`
    pub fn from_hex(hex: &str) -> Rgb {
        from_hex(hex)
    }

    /// `ColorRGB.toHEX` (`(v * 255).toFixed(0)` per channel)
    #[expect(clippy::cast_possible_truncation, reason = "a rounded channel value")]
    pub fn to_hex(self) -> String {
        let channel = |v: f64| {
            let n = (v * 255.0).round();
            if n < 0.0 {
                format!("-{:x}", (-n) as i64)
            } else {
                format!("{:02x}", n as i64)
            }
        };
        format!("#{}{}{}", channel(self.0), channel(self.1), channel(self.2))
    }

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
    #[expect(
        clippy::cast_possible_truncation,
        reason = "float to integer conversion of converter math, saturating like JavaScript numbers"
    )]
    pub fn from_mireds(mireds: f64) -> Option<Xy> {
        let kelvin = crate::js::math_round(1_000_000.0 / mireds);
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

    #[expect(
        clippy::cast_possible_truncation,
        reason = "float to integer conversion of converter math, saturating like JavaScript numbers"
    )]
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

    /// `ColorHSV.colorCorrected(meta)`: the hue mapped through the `hue_correction` option.
    #[must_use]
    pub fn color_corrected(self, options: &Payload) -> Hsv {
        let Some(map) = options.get("hue_correction").and_then(Json::as_array) else {
            return self;
        };
        let points: Vec<(f64, f64)> = map
            .iter()
            .filter_map(|m| Some((m.get("in")?.as_f64()?, m.get("out")?.as_f64()?)))
            .collect();
        Hsv {
            hue: self.hue.map(|h| interpolate_hue(h, &points)),
            ..self
        }
    }

    /// `ColorHSV.toObject(false, false)`: `{hue, saturation}` of the components given.
    pub fn to_hs_object(self) -> Map<String, Json> {
        let mut m = Map::new();
        if let Some(h) = self.hue {
            m.insert("hue".into(), number_json(h));
        }
        if let Some(s) = self.saturation {
            m.insert("saturation".into(), number_json(s));
        }
        m
    }
}

/// `ColorHSV.interpolateHue`: ranged linear interpolation through `(in, out)` points.
fn interpolate_hue(hue: f64, points: &[(f64, f64)]) -> f64 {
    if points.len() < 2 {
        return hue;
    }
    let left = points
        .iter()
        .filter(|p| p.0 <= hue)
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .copied()
        .unwrap_or((0.0, 0.0));
    let right = points
        .iter()
        .filter(|p| p.0 > hue)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .copied()
        .unwrap_or((359.0, 359.0));
    let ratio = 1.0 - (right.0 - hue) / (right.0 - left.0);
    crate::js::math_round(left.1 + ratio * (right.1 - left.1))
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

const COLOR_CTRL: &str = "lightingColorCtrl";

/// `light.findColorTempRange` (cached `colorTempPhysicalMin` / `colorTempPhysicalMax`); for a
/// group the range all members support.
pub fn color_temp_range(set: &SetMeta) -> (Option<f64>, Option<f64>) {
    if let ConvertTarget::Group(group) = set.target {
        let values = |a: &'static str| {
            group.members.iter().filter_map(move |m| {
                m.device
                    .endpoints
                    .get(&m.endpoint.to_string())?
                    .cached_attribute(COLOR_CTRL, a)?
                    .as_f64()
            })
        };
        return (
            values("colorTempPhysicalMin").reduce(f64::max),
            values("colorTempPhysicalMax").reduce(f64::min),
        );
    }
    cached_color_temp_range(&set.meta)
}

/// [`color_temp_range`] of the device itself (a fromZigbee converter has no group).
pub fn cached_color_temp_range(meta: &Meta) -> (Option<f64>, Option<f64>) {
    let get = |a: &str| meta.cached(COLOR_CTRL, a).and_then(Json::as_f64);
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
    let hs_object = Hsv::to_hs_object;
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

    #[test]
    fn hue_correction_interpolates_like_herdsman() {
        // herdsman-converters `ColorHSV.interpolateHue` with the same map
        let options: Payload = serde_json::from_value(json!({"hue_correction":
            [{"in": 20, "out": 25}, {"in": 109, "out": 104}, {"in": 200, "out": 210}]}))
        .unwrap();
        let hues: Vec<f64> = [10.0, 20.0, 60.0, 150.0, 300.0]
            .iter()
            .map(|h| {
                Hsv::new(Some(*h), Some(50.0), None)
                    .color_corrected(&options)
                    .hue
                    .unwrap()
            })
            .collect();
        assert_eq!(hues, [13.0, 25.0, 61.0, 152.0, 304.0]);
        let plain = Hsv::new(Some(10.0), None, None);
        assert_eq!(plain.color_corrected(&Payload::new()), plain);
    }
}
