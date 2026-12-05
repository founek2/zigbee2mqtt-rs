//! `gledoptoLight()` (devices/gledopto.ts): `m.light` whose converters stretch transitions
//! (×3.3), always give a color change a transition, and report the light ON after a color /
//! color temperature change.

use std::sync::Arc;

use serde_json::{Value as Json, json};

use crate::devices::converters::named_command;
use crate::devices::light::{LightArgs, light};
use crate::devices::{Action, Extend, Meta, Payload, SetImpl, SetResult, ToZigbee, number_json};

type Inner = crate::devices::NativeSet;

/// The message with `transition` stretched (and a default for colors).
fn patched_message(meta: &Meta, key: &str) -> Payload {
    let mut message = meta.message.clone();
    if let Some(t) = message.get("transition").and_then(Json::as_f64) {
        message.insert("transition".into(), number_json(t * 3.3));
    }
    // CCT to RGB doesn't work without a transition (the CCT LEDs stay on)
    if key == "color" && !message.get("transition").is_some_and(crate::js::truthy) {
        message.insert("transition".into(), json!(0.4));
    }
    message
}

fn call(inner: &Inner, key: &str, value: &Json, meta: &Meta) -> anyhow::Result<SetResult> {
    let message = patched_message(meta, key);
    inner(
        key,
        value,
        &Meta {
            message: &message,
            ..*meta
        },
    )
}

/// `gledopto_light_onoff_brightness`: GL-S-007ZS / GL-C-009 don't turn on with
/// moveToLevelWithOnOff: an On (and a second) first.
fn onoff_brightness(inner: Inner) -> SetImpl {
    SetImpl::Native(Arc::new(move |key, value, meta| {
        let mut result = call(&inner, key, value, meta)?;
        let on = meta
            .message
            .get("state")
            .and_then(Json::as_str)
            .is_some_and(|s| s.eq_ignore_ascii_case("on"));
        if on && matches!(meta.model, "GL-S-007ZS" | "GL-C-009") {
            let later = std::mem::take(&mut result.actions);
            result
                .actions
                .push(named_command("genOnOff", "on", Json::Null)?);
            result
                .actions
                .extend(later.into_iter().map(|a| Action::Delayed {
                    ms: 1000,
                    action: Box::new(a),
                }));
        }
        Ok(result)
    }))
}

/// `gledopto_light_color` / `gledopto_light_colortemp` / `gledopto_light_color_colortemp`.
fn color(inner: Inner, both: bool) -> SetImpl {
    use crate::devices::light::Xy;
    SetImpl::Native(Arc::new(move |key, value, meta| {
        let mut result = call(&inner, key, value, meta)?;
        result.state.insert("state".into(), json!("ON"));
        if both && key == "color" {
            let color = result.state.get("color");
            let xy = color.and_then(|c| Some((c.get("x")?.as_f64()?, c.get("y")?.as_f64()?)));
            if let Some((x, y)) = xy {
                // Math.round(ColorXY.toMireds())
                let mireds = crate::js::math_round(Xy(x, y).to_mireds());
                result
                    .state
                    .insert("color_temp".into(), number_json(mireds));
            }
        } else if both {
            let mireds = result.state.get("color_temp").and_then(Json::as_f64);
            if let Some(xy) = mireds.and_then(Xy::from_mireds) {
                let xy = xy.rounded(4);
                result
                    .state
                    .insert("color".into(), json!({"x": xy.0, "y": xy.1}));
            }
        }
        Ok(result)
    }))
}

/// `gledoptoLight(args)`: `powerOnBehavior` off by default, colors in xy and hs.
pub fn gledopto_light(args: &LightArgs) -> Extend {
    let mut ext = light(args);
    let both = args.color.is_some() && args.color_temp.is_some();
    for tz in &mut ext.to_zigbee {
        replace(tz, both);
    }
    ext
}

fn replace(tz: &mut ToZigbee, both: bool) {
    let Some(SetImpl::Native(inner)) = tz.set.clone() else {
        return;
    };
    let has = |k: &str| tz.keys.iter().any(|x| x == k);
    if has("state") && has("brightness") {
        tz.keys
            .retain(|k| matches!(k.as_str(), "state" | "brightness" | "brightness_percent"));
        tz.set = Some(onoff_brightness(inner));
    } else if has("color") || (has("color_temp") && !has("color_temp_move")) {
        tz.set = Some(color(inner, both));
    }
}
