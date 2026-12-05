//! The color part of a light's state (`color_mode`, `color`, `color_temp`) and herdsman-converters
//! `libColor.syncColorState`, which keeps the three consistent.

use std::str::FromStr;

use serde::{Serialize, Serializer};
use serde_json::{Map, Value as Json};

use super::color::{Hsv, Xy, clamp_color_temp};
use crate::devices::number::js_precision_round;
use crate::devices::{Fields, Payload, PayloadExt, number_json};

/// zigbee2mqtt's `color_mode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorMode {
    Xy,
    Hs,
    ColorTemp,
}

impl ColorMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Xy => "xy",
            Self::Hs => "hs",
            Self::ColorTemp => "color_temp",
        }
    }
}

impl FromStr for ColorMode {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, ()> {
        match s {
            "xy" => Ok(Self::Xy),
            "hs" => Ok(Self::Hs),
            "color_temp" => Ok(Self::ColorTemp),
            _ => Err(()),
        }
    }
}

impl Serialize for ColorMode {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl From<ColorMode> for Json {
    fn from(mode: ColorMode) -> Self {
        Self::from(mode.as_str())
    }
}

/// The color properties of a payload: `color_mode`, `color: {x, y, hue, saturation}` and
/// `color_temp`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ColorState {
    pub mode: Option<ColorMode>,
    pub x: Option<f64>,
    pub y: Option<f64>,
    pub hue: Option<f64>,
    pub saturation: Option<f64>,
    pub color_temp: Option<f64>,
}

impl ColorState {
    /// The color properties of `payload` (other properties and unknown modes are ignored).
    pub fn of(payload: &Payload) -> Self {
        let color = payload.get("color");
        let field = |k: &str| color.and_then(|c| c.get_f64(k));
        Self {
            mode: payload.get_str("color_mode").and_then(|m| m.parse().ok()),
            x: field("x"),
            y: field("y"),
            hue: field("hue"),
            saturation: field("saturation"),
            color_temp: payload.get_f64("color_temp"),
        }
    }

    /// `{color_mode: "xy", color: {x, y}}`
    pub fn xy(xy: Xy) -> Self {
        Self {
            mode: Some(ColorMode::Xy),
            x: Some(xy.0),
            y: Some(xy.1),
            ..Self::default()
        }
    }

    /// `{color_mode: "hs", color: {hue, saturation}}` of the components given.
    pub fn hs(hsv: Hsv) -> Self {
        Self {
            mode: Some(ColorMode::Hs),
            hue: hsv.hue,
            saturation: hsv.saturation,
            ..Self::default()
        }
    }

    /// `{color_mode: "color_temp", color_temp}`
    pub fn color_temp(mireds: f64) -> Self {
        Self {
            mode: Some(ColorMode::ColorTemp),
            color_temp: Some(mireds),
            ..Self::default()
        }
    }

    fn xy_value(&self) -> Option<Xy> {
        Some(Xy(self.x?, self.y?))
    }

    fn has_color(&self) -> bool {
        self.x.is_some() || self.y.is_some() || self.hue.is_some() || self.saturation.is_some()
    }

    fn set_xy(&mut self, xy: Xy) {
        (self.x, self.y) = (Some(xy.0), Some(xy.1));
    }

    fn set_hs(&mut self, hsv: Hsv) {
        (self.hue, self.saturation) = (hsv.hue, hsv.saturation);
    }

    /// The properties as a payload in herdsman's order: `color_mode`, `color` (hue and
    /// saturation first in `hs` mode), `color_temp`.
    pub fn to_payload(self) -> Payload {
        let mut p = Payload::new();
        if let Some(mode) = self.mode {
            p.set("color_mode", mode);
        }
        let mut color = Map::new();
        let mut put = |k: &str, v: Option<f64>| {
            if let Some(v) = v {
                color.set(k, number_json(v));
            }
        };
        let hs_first = self.mode == Some(ColorMode::Hs);
        if hs_first {
            put("hue", self.hue);
            put("saturation", self.saturation);
        }
        put("x", self.x);
        put("y", self.y);
        if !hs_first {
            put("hue", self.hue);
            put("saturation", self.saturation);
        }
        if !color.is_empty() {
            p.set("color", color);
        }
        if let Some(ct) = self.color_temp {
            p.set("color_temp", number_json(ct));
        }
        p
    }

    /// `libColor.syncColorState(newState, oldState, ..)`: this new color state with the
    /// representations the old state keeps (`color_temp`, `color.x/y`, `color.hue/saturation`)
    /// derived from the current mode; with `color_sync: false` only the new state.
    pub fn synced(
        &self,
        old: &Payload,
        range: (Option<f64>, Option<f64>),
        options: &Payload,
    ) -> Payload {
        if !options.get_bool("color_sync").unwrap_or(true) {
            return self.to_payload();
        }
        let old = Self::of(old);
        let mode = self.mode.or(old.mode).or_else(|| {
            if self.hue.is_some() {
                Some(ColorMode::Hs)
            } else if self.has_color() {
                Some(ColorMode::Xy)
            } else {
                self.color_temp.map(|_| ColorMode::ColorTemp)
            }
        });
        let target_ct = old.color_temp.is_some() || self.color_temp.is_some();
        let both = |a: Option<f64>, b: Option<f64>| a.is_some() && b.is_some();
        let target_hs = both(old.hue, old.saturation) || both(self.hue, self.saturation);
        let target_xy = both(old.x, old.y) || both(self.x, self.y);
        let pick = |new: Option<f64>, old: Option<f64>| new.or(old);
        let to_ct = |mireds: f64| clamp_color_temp(js_precision_round(mireds, 0), range);
        let mut out = Self {
            mode,
            ..Self::default()
        };
        match mode {
            Some(ColorMode::Hs) => {
                out.hue = pick(self.hue, old.hue);
                out.saturation = pick(self.saturation, old.saturation);
                if let (Some(h), Some(s)) = (out.hue, out.saturation) {
                    let hsv = Hsv::new(Some(h), Some(s), None);
                    if target_ct {
                        out.color_temp = Some(to_ct(hsv.to_mireds()));
                    }
                    if target_xy {
                        out.set_xy(hsv.to_xy().rounded(4));
                    }
                }
            }
            Some(ColorMode::Xy) => {
                out.x = pick(self.x, old.x);
                out.y = pick(self.y, old.y);
                if let Some(xy) = out.xy_value() {
                    if target_ct {
                        out.color_temp = Some(to_ct(xy.to_mireds()));
                    }
                    if target_hs {
                        out.set_hs(xy.to_hsv().rounded(0));
                    }
                }
            }
            Some(ColorMode::ColorTemp) => {
                out.color_temp = pick(self.color_temp, old.color_temp);
                if let Some(xy) = out.color_temp.and_then(Xy::from_mireds) {
                    if target_xy {
                        out.set_xy(xy.rounded(4));
                    }
                    if target_hs {
                        out.set_hs(xy.to_hsv().rounded(0));
                    }
                }
            }
            None => {}
        }
        out.to_payload()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn payload(v: Json) -> Payload {
        v.as_object().cloned().unwrap()
    }

    /// The JSON text, to compare the key order too.
    fn text(p: &Payload) -> String {
        serde_json::to_string(p).unwrap()
    }

    // The expected outputs are herdsman-converters 26.125 `syncColorState` for the same states
    // (an endpoint with colorTempPhysicalMin / Max 153 / 500, or none).
    const RANGE: (Option<f64>, Option<f64>) = (Some(153.0), Some(500.0));

    #[test]
    fn sync_keeps_the_old_representations() {
        let old = payload(json!({"color": {"x": 0.3, "y": 0.3}, "color_temp": 300}));
        let none = Payload::new();
        assert_eq!(
            text(&ColorState::color_temp(250.0).synced(&old, RANGE, &none)),
            r#"{"color_mode":"color_temp","color":{"x":0.3804,"y":0.3767},"color_temp":250}"#
        );
        let red = ColorState::hs(Hsv::new(Some(0.0), Some(100.0), None));
        assert_eq!(
            text(&red.synced(&old, RANGE, &none)),
            r#"{"color_mode":"hs","color":{"hue":0,"saturation":100,"x":0.7006,"y":0.2993},"color_temp":160}"#
        );
        let off = payload(json!({"color_sync": false}));
        assert_eq!(
            text(&red.synced(&old, RANGE, &off)),
            r#"{"color_mode":"hs","color":{"hue":0,"saturation":100}}"#
        );
    }

    #[test]
    fn the_mode_is_inferred_without_one() {
        let none = Payload::new();
        let hs = ColorState::of(&payload(json!({"color": {"hue": 120, "saturation": 50}})));
        assert_eq!(
            text(&hs.synced(&none, (None, None), &none)),
            r#"{"color_mode":"hs","color":{"hue":120,"saturation":50}}"#
        );
        let xy = ColorState::of(&payload(
            json!({"color": {"x": 0.3, "y": 0.3}, "color_temp": 300}),
        ));
        assert_eq!(
            text(&xy.synced(&none, (None, None), &none)),
            r#"{"color_mode":"xy","color":{"x":0.3,"y":0.3},"color_temp":129}"#
        );
    }
}
