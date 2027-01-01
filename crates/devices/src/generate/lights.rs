//! `extenderOnOffLight`: `onOff` for the endpoints that aren't lights, a light per light
//! endpoint (Philips lights as `philips.m.light`).

use serde_json::{Value as Json, json};

use super::{Endpoint, Generated, Inputs, call, names};
use crate::PayloadExt;

/// `Zcl.ManufacturerCode.SIGNIFY_NETHERLANDS_B_V`
const SIGNIFY: u16 = 0x100b;
/// `HA_PROFILE_ID`, `ENDPOINT_DEVICE_TYPE.HAOnOffLight`
const HA_PROFILE: u16 = 0x0104;
const HA_ON_OFF_LIGHT: u16 = 0x0100;

/// An endpoint with level or color control, or an HA on / off light.
fn is_light(e: &Endpoint) -> bool {
    e.supports("lightingColorCtrl")
        || e.supports("genLevelCtrl")
        || (e.profile_id == Some(HA_PROFILE) && e.device_id == Some(HA_ON_OFF_LIGHT))
}

pub(super) fn on_off_light(d: &Inputs, eps: &[&Endpoint]) -> Vec<Generated> {
    // "only the first endpoint" of all the extender's endpoints, lights or not
    let first = d.only_first(eps);
    let lights: Vec<&Endpoint> = eps.iter().copied().filter(|e| is_light(e)).collect();
    let on_off: Vec<&Endpoint> = eps.iter().copied().filter(|e| !is_light(e)).collect();
    let mut out = vec![];
    if !on_off.is_empty() {
        let args = if first {
            json!({})
        } else {
            json!({"endpoint_names": names(&on_off)})
        };
        let skip: &[&str] = if first {
            &["state", "on", "off", "power_on_behavior"]
        } else {
            &[]
        };
        out.push(Generated::skipping(call("on_off", &args), skip));
    }
    for ep in lights {
        out.push(light(d, ep, first));
    }
    out
}

fn light(d: &Inputs, ep: &Endpoint, first: bool) -> Generated {
    let mut skip: Vec<&str> = if first {
        vec!["state", "on", "off", "power_on_behavior"]
    } else {
        vec![]
    };
    let philips = d.manuf_id == Some(SIGNIFY);
    let mut args = serde_json::Map::new();
    if philips {
        // philips.m.light defaults (the arguments m.light gets)
        args.set("turns_off_at_brightness1", true);
    }
    if !first {
        args.set("endpoint_names", json!([ep.ep_id.to_string()]));
    }
    if ep.supports("genLevelCtrl") {
        if first {
            skip.extend(["brightness", "level_config"]);
        }
    } else {
        args.set("brightness", false);
    }
    // in case the read fails, all features (31)
    let caps = if ep.supports("lightingColorCtrl") {
        ep.bits("lightingColorCtrl", "colorCapabilities", 31)
    } else {
        0
    };
    let (hs, enhanced, xy, temp) = (caps & 1 != 0, caps & 2 != 0, caps & 8 != 0, caps & 16 != 0);
    if temp {
        let min = ep.number("lightingColorCtrl", "colorTempPhysicalMin", 150.0);
        let max = ep.number("lightingColorCtrl", "colorTempPhysicalMax", 500.0);
        args.set(
            "color_temp",
            json!({"range": [crate::number_json(min), crate::number_json(max)]}),
        );
        if first {
            skip.extend(["color_temp", "color_temp_startup"]);
        }
    }
    if xy {
        let color = if philips {
            json!({"modes": ["xy", "hs"], "enhanced_hue": true})
        } else if hs || enhanced {
            let mut c = serde_json::Map::new();
            if hs {
                c.set("modes", json!(["xy", "hs"]));
            }
            if enhanced {
                c.set("enhanced_hue", true);
            }
            Json::Object(c)
        } else {
            json!(true)
        };
        args.set("color", color);
        if first {
            skip.extend(["color", "color_mode"]);
        }
    }
    if (xy || temp) && first {
        skip.extend(["color_mode", "", "color_options"]);
    }
    if philips {
        args.set("effect", false);
        args.set("hue_effect", true);
        // herdsman doesn't pass multiEndpointSkip for philips.m.light, which enables OTA
        return Generated {
            ota: true,
            ..Generated::new(call("philips_light", &Json::Object(args)))
        };
    }
    Generated::skipping(call("light", &Json::Object(args)), &skip)
}
