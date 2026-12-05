//! The Lumi parts of herdsman's `lumiLight` extend: `lumi_bulb_interval` (the light state in the
//! genBasic Mi struct) and `lumi_light_power_outage_memory`, and the RGB effect colors.

use std::sync::Arc;

use serde_json::{Value as Json, json};

use super::MANUFACTURER_CODE;
use super::settings::{lumi_read, lumi_write};
use crate::devices::converters::fz;
use crate::devices::exposes::{Expose, access};
use crate::devices::{
    Action, Extend, FromZigbee, GetImpl, MessageType, Payload, SetImpl, SetResult, ToZigbee,
    ZclAction,
};
use crate::js;

/// `lumi_bulb_interval`: state / brightness / color temperature from the `65281` struct
/// (keys 100, 101, 102); missing values are left out like herdsman's `undefined`.
pub fn fz_bulb_interval() -> FromZigbee {
    fz(
        "genBasic",
        [MessageType::AttributeReport, MessageType::ReadResponse],
        vec![],
        Arc::new(|msg, _| {
            let data = msg.data.get("65281").filter(|v| js::truthy(v))?;
            let on = data.get("100").and_then(Json::as_f64) == Some(1.0);
            let mut p =
                Payload::from_iter([("state".into(), json!(if on { "ON" } else { "OFF" }))]);
            for (key, name) in [("101", "brightness"), ("102", "color_temp")] {
                if let Some(v) = data.get(key).filter(|v| !v.is_null()) {
                    p.insert(name.into(), v.clone());
                }
            }
            Some(p)
        }),
    )
}

/// `lumi_light_power_outage_memory`: genBasic `65305` (bool) with the Lumi manufacturer code.
pub fn tz_light_power_outage_memory() -> ToZigbee {
    ToZigbee {
        keys: vec!["power_outage_memory".into()],
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            let write = ZclAction::write(
                "genBasic",
                vec![(
                    "65305".into(),
                    Some(0x10),
                    json!(u8::from(js::truthy(value))),
                )],
            )
            .manufacturer(MANUFACTURER_CODE);
            Ok(SetResult {
                actions: vec![Action::Zcl(write)],
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        }))),
        ..Default::default()
    }
}

/// `lumiRgbToXY`: sRGB (0–255) to CIE xy, `(0, 0)` for black.
fn rgb_to_xy(r: f64, g: f64, b: f64) -> (f64, f64) {
    let linear = |c: f64| {
        let c = c / 255.0;
        if c > 0.04045 {
            ((c + 0.055) / 1.055).powf(2.4)
        } else {
            c / 12.92
        }
    };
    let (r, g, b) = (linear(r), linear(g), linear(b));
    let x = r * 0.412_456_4 + g * 0.357_576_1 + b * 0.180_437_5;
    let y = r * 0.212_672_9 + g * 0.715_152_2 + b * 0.072_175;
    let z = r * 0.019_333_9 + g * 0.119_192 + b * 0.950_304_1;
    let sum = x + y + z;
    if sum == 0.0 {
        return (0.0, 0.0);
    }
    (x / sum, y / sum)
}

/// `lumiEncodeRgbColor`: `{r, g, b}` as big endian x and y scaled to 0–65535.
pub(super) fn encode_rgb_color(color: &Json) -> anyhow::Result<[u8; 4]> {
    let channel = |c: &str| color.get(c).filter(|_| color.is_object());
    let (Some(r), Some(g), Some(b)) = (channel("r"), channel("g"), channel("b")) else {
        anyhow::bail!(
            "Invalid color format. Expected {{r: 0-255, g: 0-255, b: 0-255}}, got: {color}"
        );
    };
    let (r, g, b) = (js::number(r), js::number(g), js::number(b));
    if [r, g, b].iter().any(|c| *c < 0.0 || *c > 255.0) {
        anyhow::bail!(
            "RGB values must be between 0-255. Got r:{}, g:{}, b:{}",
            js::number_to_string(r),
            js::number_to_string(g),
            js::number_to_string(b)
        );
    }
    let (x, y) = rgb_to_xy(r, g, b);
    let [_, _, x1, x0] = js::to_uint32((x * 65535.0).round()).to_be_bytes();
    let [_, _, y1, y0] = js::to_uint32((y * 65535.0).round()).to_be_bytes();
    Ok([x1, x0, y1, y0])
}

/// The `{r, g, b}` color composite of the effect and segment colors.
pub(super) fn rgb_color() -> Expose {
    let channel = |c: &str, name: &str| {
        Expose::numeric(c, access::SET)
            .with_value_min(json!(0))
            .with_value_max(json!(255))
            .with_description(&format!("{name} (0-255)"))
    };
    Expose::composite("color", "color", access::SET)
        .with_feature(channel("r", "Red"))
        .with_feature(channel("g", "Green"))
        .with_feature(channel("b", "Blue"))
}

/// `lumiRGBEffectColors`: the colors of the dynamic effects, written as
/// `[0, count, xy...]` to manuSpecificLumi `0x0523` on endpoint 1.
pub fn rgb_effect_colors() -> Extend {
    let expose = Expose::list("effect_colors", access::SET, rgb_color())
        .with_description("Array of RGB color objects for dynamic effects (1-8 colors).")
        .with_length(1, 8)
        .with_category("config");
    let set = SetImpl::Native(Arc::new(|_, value, set| {
        let default = json!([{"r": 255, "g": 0, "b": 0}, {"r": 0, "g": 255, "b": 0}, {"r": 0, "g": 0, "b": 255}]);
        let colors = Some(value)
            .filter(|v| js::truthy(v))
            .or_else(|| {
                set.meta
                    .state
                    .get("effect_colors")
                    .filter(|v| js::truthy(v))
            })
            .unwrap_or(&default);
        let list = colors
            .as_array()
            .filter(|l| (1..=8).contains(&l.len()))
            .ok_or_else(|| anyhow::anyhow!("Must provide array of 1-8 RGB color objects"))?;
        let mut packet = vec![0x00, u8::try_from(list.len())?];
        for color in list {
            packet.extend(encode_rgb_color(color)?);
        }
        let write = ZclAction::write(
            "manuSpecificLumi",
            vec![("1315".into(), Some(0x41), json!(packet))],
        )
        .endpoint(1)
        .manufacturer(MANUFACTURER_CODE)
        .disable_response(true);
        Ok(SetResult {
            actions: vec![Action::Zcl(write)],
            state: Payload::from_iter([("effect_colors".into(), colors.clone())]),
        })
    }));
    Extend {
        exposes: vec![expose],
        to_zigbee: vec![ToZigbee {
            keys: vec!["effect_colors".into()],
            set: Some(set),
            ..Default::default()
        }],
        ..Default::default()
    }
}

/// `lumi_dimmer_mode`: RGBW (one channel) or dual color temperature (both channels) of the
/// lightstrip driver, manuSpecificLumi `0x0509` and the channels `0x050F`.
pub fn tz_dimmer_mode() -> ToZigbee {
    ToZigbee {
        keys: vec!["dimmer_mode".into()],
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            let mode = crate::devices::utils::assert_string(value, Some(key))?.to_lowercase();
            let lookup = [("rgbw", json!(3)), ("dual_ct", json!(1))];
            let v = crate::devices::utils::get_from_lookup(&json!(mode), &lookup)?.clone();
            let channels = if mode == "rgbw" { 1 } else { 3 };
            Ok(SetResult {
                actions: vec![
                    lumi_write(1289, 0x23, v),
                    lumi_write(1295, 0x23, json!(channels)),
                ],
                state: Payload::from_iter([("dimmer_mode".into(), json!(mode))]),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![lumi_read(0x0509)])
        }))),
        ..Default::default()
    }
}
