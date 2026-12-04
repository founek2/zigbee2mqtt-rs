//! `lumiLight`: herdsman's light extend with the Lumi attributes.

use rhai::Map;
use serde_json::json;

use super::{flag, sub_extend};
use crate::devices::Extend;
use crate::devices::exposes::{access, presets};
use crate::devices::script::RhaiResult;
use crate::devices::script::convert::to_dyn;
use crate::devices::script::extend_fns::light_args;
use crate::devices::vendors::lumi;

/// `lumiLight(args)`: `m.light({effect: false, powerOnBehavior: false, ...args})` where
/// `color_temp: true` is a range of `color_temp_range` (default `[153, 370]`) without startup,
/// plus `lumi_bulb_interval`, `lumi_specific`, power outage count and device temperature
/// (default on) and the power outage memory flavour: `"switch"`, `"light"` or `"enum"`.
pub(super) fn light(args: &Map) -> RhaiResult<Extend> {
    let mut m = Map::new();
    m.insert("effect".into(), false.into());
    m.insert("power_on_behavior".into(), false.into());
    for (k, v) in args {
        m.insert(k.clone(), v.clone());
    }
    if flag(args, "color_temp", false) {
        let range = args
            .get("color_temp_range")
            .cloned()
            .unwrap_or_else(|| to_dyn(&json!([153, 370])));
        let mut ct = Map::new();
        ct.insert("range".into(), range);
        ct.insert("startup".into(), false.into());
        m.insert("color_temp".into(), ct.into());
    } else {
        m.remove("color_temp");
    }
    let mut ext = crate::devices::light::light(&light_args(&m, false, false)?);
    ext.from_zigbee.push(lumi::fz_bulb_interval());
    ext.from_zigbee.push(lumi::fz_specific(Default::default()));
    if flag(args, "power_outage_count", true) {
        ext.exposes.push(presets::power_outage_count(true));
    }
    if flag(args, "device_temperature", true) {
        ext.exposes.push(presets::device_temperature());
    }
    match args
        .get("power_outage_memory")
        .map(ToString::to_string)
        .as_deref()
    {
        Some("switch") => {
            ext.to_zigbee.push(lumi::tz_switch_power_outage_memory());
            ext.exposes.push(presets::power_outage_memory());
        }
        Some("light") => {
            ext.to_zigbee.push(lumi::tz_light_power_outage_memory());
            ext.exposes
                .push(presets::power_outage_memory().with_access(access::STATE_SET));
        }
        Some("enum") => {
            let sub = sub_extend(
                "power_on_behavior",
                json!({"lookup": [["on", 0], ["previous", 1], ["off", 2]]}),
            )?;
            ext.to_zigbee.extend(sub.to_zigbee);
            ext.exposes.extend(sub.exposes);
        }
        _ => {}
    }
    Ok(ext)
}
