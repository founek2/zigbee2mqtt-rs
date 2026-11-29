//! `tuya.modernExtend.tuyaLight()`: `m.light()` plus the Tuya brightness attribute, do not
//! disturb, color power on behavior, power on behavior, switch type and minimum brightness.

use std::sync::Arc;

use anyhow::{Result, anyhow};
use serde_json::{Value as Json, json};

use super::switch::{
    fz_power_on_behavior_2, fz_switch_type, tz_power_on_behavior_2, tz_switch_type,
};
use crate::devices::converters::{command, fz, lookup, read, table};
use crate::devices::exposes::{Expose, access, presets};
use crate::devices::light::{LightArgs, light, map_number_range};
use crate::devices::{
    Action, CustomAttribute, CustomCluster, Extend, FromZigbee, GetImpl, Payload, REPORT, SetImpl,
    SetResult, ToZigbee, ZclAction, number_json,
};
use crate::protocol::zcl::dt;

/// `minBrightness`
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MinBrightness {
    #[default]
    None,
    /// genLevelCtrl `0xfc00`
    Attribute,
    /// lightingColorCtrl `tuyaSetMinimumBrightness`
    Command,
}

/// `tuyaLight()` arguments; `light` must already carry the Tuya defaults (color temperature
/// without startup, color with the red fix).
#[derive(Clone, Debug)]
pub struct TuyaLightArgs {
    pub light: LightArgs,
    pub do_not_disturb: bool,
    pub color_power_on_behavior: bool,
    pub power_on_behavior: bool,
    pub switch_type: bool,
    pub min_brightness: MinBrightness,
    /// Only names the power on behavior exposes (`m.light` itself has no endpoints here).
    pub endpoint_names: Option<Vec<String>>,
}

fn set_only(
    key: &str,
    f: impl Fn(&str, &Json) -> Result<Vec<Action>> + Send + Sync + 'static,
) -> ToZigbee {
    ToZigbee {
        keys: vec![key.into()],
        set: Some(SetImpl::Native(Arc::new(move |key, value, _| {
            Ok(SetResult {
                actions: f(key, value)?,
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        }))),
        ..Default::default()
    }
}

/// `tuyaFz.brightness` (Tuya attribute 0xF000 of genLevelCtrl, 0..1000)
fn fz_brightness() -> FromZigbee {
    fz(
        "genLevelCtrl",
        REPORT,
        vec![],
        Arc::new(|msg, _| {
            let v = msg.data.get("61440")?.as_f64()?;
            Some(Payload::from_iter([(
                "brightness".to_string(),
                number_json(map_number_range(v, 0.0, 1000.0, 0.0, 255.0, 0)),
            )]))
        }),
    )
}

/// `tuya.tz.do_not_disturb`
pub fn tz_do_not_disturb() -> ToZigbee {
    set_only("do_not_disturb", |_, value| {
        let enable =
            u8::from(value.as_bool().unwrap_or(false) || value.as_f64().is_some_and(|v| v != 0.0));
        Ok(vec![command("lightingColorCtrl", 0xfa, vec![enable])])
    })
}

/// `tuya.tz.color_power_on_behavior` (`tuyaOnStartUp`)
fn tz_color_power_on_behavior() -> ToZigbee {
    let values = table(&[("initial", 0), ("previous", 1), ("customized", 2)]);
    set_only("color_power_on_behavior", move |_, value| {
        let v = lookup(value, &values)?
            .as_u64()
            .and_then(|v| u16::try_from(v).ok())
            .unwrap_or(0);
        let mut p = (v * 256).to_le_bytes().to_vec();
        p.extend_from_slice(&[0; 10]);
        Ok(vec![command("lightingColorCtrl", 0xf9, p)])
    })
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "utils.toNumber then Number.toString(16) of a brightness: integral in practice"
)]
fn number(value: &Json, key: &str) -> Result<i64> {
    value
        .as_f64()
        .or_else(|| value.as_str().and_then(|s| s.parse().ok()))
        .map(|v| v as i64)
        .ok_or_else(|| anyhow!("{key} must be a number, got {value}"))
}

/// `tuya.fz.min_brightness_attribute`: the first two hex digits of genLevelCtrl `0xfc00`
/// (herdsman's quirk: a minimum below 0x10 has a three digit value, e.g. `aff` → `af`).
fn fz_min_brightness_attribute() -> FromZigbee {
    fz(
        "genLevelCtrl",
        REPORT,
        vec![],
        Arc::new(|msg, meta| {
            let v = msg.data.get("64512")?.as_u64()?;
            let hex = format!("{v:x}");
            let value = i64::from_str_radix(&hex[..hex.len().min(2)], 16).ok()?;
            Some(Payload::from_iter([(
                meta.postfix("min_brightness", msg),
                json!(value),
            )]))
        }),
    )
}

/// `tuya.tz.min_brightness_attribute`: `<min hex>ff` written to genLevelCtrl `0xfc00`.
fn tz_min_brightness_attribute() -> ToZigbee {
    ToZigbee {
        keys: vec!["min_brightness".into()],
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            let n = number(value, key)?;
            let min_max = i64::from_str_radix(&format!("{n:x}ff"), 16)?;
            Ok(SetResult {
                actions: vec![Action::Zcl(ZclAction::Write {
                    endpoint: None,
                    cluster: "genLevelCtrl".into(),
                    attributes: vec![("64512".into(), Some(dt::UINT16), json!(min_max))],
                    manufacturer_code: None,
                    disable_response: true,
                })],
                state: Payload::from_iter([("min_brightness".to_string(), json!(n))]),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![read("genLevelCtrl", &["64512"])])
        }))),
        ..Default::default()
    }
}

/// `tuya.tz.min_brightness_command` (`tuyaSetMinimumBrightness`, 0xe0); set only.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the uint16 `minimum` parameter, saturating like the ZCL encoder"
)]
fn tz_min_brightness_command() -> ToZigbee {
    ToZigbee {
        keys: vec!["min_brightness".into()],
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            let v = value
                .as_f64()
                .ok_or_else(|| anyhow!("{key} is not a number, got {value}"))?;
            Ok(SetResult {
                actions: vec![command(
                    "lightingColorCtrl",
                    0xe0,
                    (v as u16).to_le_bytes().to_vec(),
                )],
                state: Payload::from_iter([("min_brightness".to_string(), value.clone())]),
            })
        }))),
        ..Default::default()
    }
}

fn config_exposes() -> (Expose, Expose) {
    let dnd = Expose::binary(
        "do_not_disturb",
        access::STATE_SET,
        json!(true),
        json!(false),
    )
    .with_description(
        "Controls state after power outage: false = on, true = restore previous state",
    )
    .with_category("config");
    let color_pob = Expose::enumeration(
        "color_power_on_behavior",
        access::STATE_SET,
        vec![json!("initial"), json!("previous"), json!("customized")],
    )
    .with_description("Power on behavior state")
    .with_category("config");
    (dnd, color_pob)
}

/// `tuyaExposes.switchType()`
fn switch_type_expose() -> Expose {
    Expose::enumeration(
        "switch_type",
        access::ALL,
        vec![json!("toggle"), json!("state"), json!("momentary")],
    )
    .with_description("Type of the switch")
    .with_category("config")
}

/// `withMinBrightness()` on every light expose.
fn with_min_brightness(exposes: &mut [Expose], feature_access: i64) {
    for e in exposes.iter_mut().filter(|e| e.kind == "light") {
        let min = Expose::numeric("min_brightness", feature_access)
            .with_value_min(json!(1))
            .with_value_max(json!(255))
            .with_description("Minimum light brightness");
        *e = e.clone().with_feature(min);
    }
}

/// `tuya.modernExtend.tuyaLight()`
pub fn tuya_light(args: &TuyaLightArgs) -> Extend {
    let mut ext = light(&LightArgs {
        power_on_behavior: false,
        ..args.light.clone()
    });
    ext.from_zigbee.push(fz_brightness());
    let (dnd, color_pob) = config_exposes();
    if args.do_not_disturb {
        ext.to_zigbee.push(tz_do_not_disturb());
        ext.exposes.push(dnd);
    }
    if args.power_on_behavior {
        ext.from_zigbee.push(fz_power_on_behavior_2());
        ext.to_zigbee.push(tz_power_on_behavior_2());
        let pob = || presets::power_on_behavior(&["off", "previous", "on"]);
        match &args.endpoint_names {
            Some(eps) => ext
                .exposes
                .extend(eps.iter().map(|ep| pob().with_endpoint(ep))),
            None => ext.exposes.push(pob()),
        }
    }
    if args.switch_type {
        ext.from_zigbee.push(fz_switch_type());
        ext.to_zigbee.push(tz_switch_type());
        ext.exposes.push(switch_type_expose());
    }
    match args.min_brightness {
        MinBrightness::None => {}
        MinBrightness::Attribute => {
            ext.from_zigbee.push(fz_min_brightness_attribute());
            ext.to_zigbee.push(tz_min_brightness_attribute());
            with_min_brightness(&mut ext.exposes, access::ALL);
        }
        MinBrightness::Command => {
            ext.to_zigbee.push(tz_min_brightness_command());
            with_min_brightness(&mut ext.exposes, access::STATE_SET);
        }
    }
    if args.light.color.is_some() && args.color_power_on_behavior {
        ext.to_zigbee.push(tz_color_power_on_behavior());
        ext.exposes.push(color_pob);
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
