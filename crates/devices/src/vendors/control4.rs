//! `vibrantLight()` (devices/control4.ts): `m.light` for the Control4 Vibrant lamps, whose
//! genLevelCtrl uses a 0-100 scale instead of 0-254 (a moveToLevel above 100 is ignored); the
//! SR260 remote's controller identity (`sr260()`).

use std::sync::Arc;

use serde_json::Value as Json;

use crate::light::{LightArgs, light, map_number_range};
use crate::{
    CustomReadResponse, Extend, Fields, FixedRead, FixedReads, FixedValue, NativeSet, Payload,
    PayloadExt, SetMeta, number_json,
};
use protocol::js;
use protocol::zcl::dt;

/// `scale(value, from, to)`: `Math.round(Number(value) * to / from)`, `null` / `undefined` as
/// they are.
fn scale(value: Option<&Json>, from: f64, to: f64) -> Option<Json> {
    match value {
        None | Some(Json::Null) => value.cloned(),
        Some(v) => Some(number_json(js::math_round(js::number(v) * to / from))),
    }
}

/// The `/set` message on the device's scale: `brightness_percent` as a brightness, a plain
/// "ON" (or a TOGGLE that turns on) with the previous brightness, which the bulb would
/// otherwise replace with full brightness.
fn device_message(set: &SetMeta) -> Payload {
    let mut message = set.message.clone();
    if let Some(percent) = message
        .remove("brightness_percent")
        .filter(|p| !p.is_null())
    {
        let level = map_number_range(js::number(&percent), 0.0, 100.0, 0.0, 254.0, 0);
        message.set("brightness", number_json(level));
    }
    let on_off = message.get_str("state").map(str::to_uppercase);
    let previous = set.meta.state.get("brightness").filter(|b| !b.is_null());
    let turns_on = match on_off.as_deref() {
        Some("ON") => true,
        Some("TOGGLE") => set.meta.state.get_str("state") == Some("OFF"),
        _ => false,
    };
    if message.get("brightness").is_none_or(Json::is_null)
        && let Some(previous) = previous.filter(|_| turns_on)
    {
        message.set("state", "ON");
        message.set("brightness", previous.clone());
    }
    if let Some(b) = scale(message.get("brightness"), 254.0, 100.0) {
        message.set("brightness", b);
    }
    message
}

/// `tzBrightness`: `tz.light_onoff_brightness` on the device's scale.
fn onoff_brightness(inner: NativeSet) -> NativeSet {
    Arc::new(move |key, value, set| {
        let message = device_message(set);
        let mut state = set.meta.state.clone();
        match scale(state.get("brightness"), 254.0, 100.0) {
            Some(b) => state.set("brightness", b),
            None => {
                state.remove("brightness");
            }
        }
        let mut set = set.with_message(&message);
        set.meta.state = &state;
        let mut result = inner(key, value, &set)?;
        if let Some(b) =
            scale(result.state.get("brightness"), 100.0, 254.0).filter(|b| !b.is_null())
        {
            result.state.set("brightness", b);
        }
        Ok(result)
    })
}

/// `vibrantLight(args)`
pub fn vibrant_light(args: &LightArgs) -> Extend {
    let mut ext = light(args);
    for tz in &mut ext.to_zigbee {
        let has = |k: &str| tz.keys.iter().any(|x| x == k);
        if let Some(inner) = tz
            .native_set()
            .cloned()
            .filter(|_| has("state") && has("brightness"))
        {
            *tz = std::mem::take(tz).with_set(onoff_brightness(inner));
        }
    }
    for fz in &mut ext.from_zigbee {
        // fzBrightness; fz.level_config, the other genLevelCtrl converter, never publishes a
        // `brightness`, so wrapping it changes nothing
        if let Some(inner) = fz
            .native()
            .cloned()
            .filter(|_| fz.cluster == "genLevelCtrl")
        {
            *fz = fz.clone().with_convert(move |msg, meta| {
                let mut result = inner(msg, meta)?;
                if let Some(b) =
                    scale(result.get("brightness"), 100.0, 254.0).filter(|b| !b.is_null())
                {
                    result.set("brightness", b);
                }
                Some(result)
            });
        }
    }
    ext
}

/// `sr260()`'s `customReadResponse`: the SR260 keeps rejoining until its controller identity
/// (attributes 8-10 of genPowerCfg on its endpoint 2, profile 0xC25D) is answered. Any other
/// attribute it reads (0x000C, 0x0001) comes back unsupported; answering those with the identity
/// makes it rejoin over and over. The coordinator's address is `c4Coordinator` of the device's
/// meta, which its configure sets.
static SR260_IDENTITY: FixedReads = FixedReads {
    cluster: 0x0001,
    endpoint: 2,
    profile: 0xc25d,
    src_endpoint: 2,
    attributes: &[
        FixedRead {
            id: 8,
            data_type: dt::UINT16,
            value: FixedValue::Number(0),
        },
        FixedRead {
            id: 9,
            data_type: dt::IEEE_ADDR,
            value: FixedValue::DeviceMeta("c4Coordinator"),
        },
        FixedRead {
            id: 10,
            data_type: dt::UINT8,
            value: FixedValue::Number(2),
        },
    ],
};

/// The SR260's genPowerCfg reads on endpoint 2 answered with its controller identity.
pub fn sr260_identity() -> Extend {
    Extend {
        read_response: Some(CustomReadResponse::Fixed(&SR260_IDENTITY)),
        ..Extend::default()
    }
}
