//! Lights — ports of herdsman-converters `m.light()`, `tuya.modernExtend.tuyaLight()`, the light
//! `fz` / `tz` converters (`light_onoff_brightness`, `light_color`, `light_colortemp`, ...) and
//! `lib/color.ts`.

mod color;
mod fz;
mod kelvin_xy;
mod tz;

pub use tz::tz_light_onoff_brightness;

use anyhow::{Result, anyhow};
use serde_json::{Value as Json, json};

use crate::devices::converters::{
    command, fz_on_off, fz_power_on_behavior, lookup, read, tz_power_on_behavior,
};
use crate::devices::exposes::{Expose, access, presets};
use crate::devices::extends::set_power_source_when_unknown;
use crate::devices::{
    Action, CustomAttribute, CustomCluster, Extend, FromZigbee, Meta, Payload, SetResult,
    ZclAction, number_json,
};
use crate::protocol::zcl::dt;
use color::map_number_range;
use fz::{fz_brightness, fz_color_colortemp, fz_native};
use tz::{
    ignore, set_only, tz_brightness_move, tz_brightness_step, tz_color, tz_color_mode,
    tz_color_options, tz_colortemp_move, tz_colortemp_startup, tz_colortemp_step, tz_effect,
    tz_hue_saturation_move, tz_hue_saturation_step,
};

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

/// Light state remembered between `/set`s of a device (herdsman `globalStore`).
fn memory<T>(meta: &Meta, f: impl FnOnce(&mut Memory) -> T) -> T {
    meta.store.with(&meta.device.ieee_addr, "light", f)
}

/// `utils.getTransition` (`time` in 1/10 s).
#[expect(
    clippy::cast_possible_truncation,
    reason = "float to integer conversion of converter math, saturating like JavaScript numbers"
)]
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
            crate::devices::converters::tz_on_off()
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
            Expose::binary(
                "do_not_disturb",
                access::STATE_SET,
                json!(true),
                json!(false),
            )
            .with_description(
                "Controls state after power outage: false = on, true = restore previous state",
            )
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
                let v = lookup(value, &table)?
                    .as_u64()
                    .and_then(|v| u16::try_from(v).ok())
                    .unwrap_or(0);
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
