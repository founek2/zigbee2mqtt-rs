//! Lights — ports of herdsman-converters `m.light()`, `tuya.modernExtend.tuyaLight()`, the light
//! `fz` / `tz` converters (`light_onoff_brightness`, `light_color`, `light_colortemp`, ...) and
//! `lib/color.ts`.

mod color;
mod color_state;
mod fz;
mod kelvin_xy;
mod level_config;
mod tz;

pub(crate) use color::{Color, Hsv, Rgb, Xy, clamp_color_temp};
pub use color::{cached_color_temp_range, color_temp_range, map_number_range};
pub use color_state::{ColorMode, ColorState};
pub(crate) use fz::fz_brightness as fz_level_brightness;
pub(crate) use level_config::{fz_level_config, on_level, tz_level_config};
pub use tz::{
    OnOffBrightnessFix, tz_brightness_move, tz_light_onoff_brightness,
    tz_light_onoff_brightness_when,
};
pub(crate) use tz::{color_set, effect_set, onoff_brightness_set};
pub(crate) use tz::{ignore as tz_ignore, tz_color, tz_color_via_color as tz_via_color, tz_effect};

use anyhow::Result;
use serde_json::{Value as Json, json};

use crate::DefinitionFlags;
use crate::converters::{
    cluster_command, fz_on_off, fz_power_on_behavior, read, tz_power_on_behavior,
};
use crate::exposes::{Expose, presets};
use crate::extends::{ReportingConfig, expose_endpoints, set_power_source_when_unknown};
use crate::{
    Action, DeviceCondition, EndpointSelector, Extend, Fields, Meta, ReadThen, SetMeta, SetResult,
    ZclAction,
};
use fz::fz_brightness;
pub(crate) use fz::fz_color_colortemp;
use model::database::DeviceRecord;
use protocol::js::buffer::{Endian, IntFormat, checked_int};
use protocol::js::number_json;
use protocol::zcl::specific::{ClusterCommand, WithOptions, gen_level_ctrl};
use tz::ignore;
pub(crate) use tz::{
    tz_brightness_step, tz_color_mode, tz_color_options, tz_colortemp_move, tz_colortemp_startup,
    tz_colortemp_step, tz_hue_saturation_move, tz_hue_saturation_step,
};

/// Definition meta flags used by the light converters.
#[derive(Clone, Copy, Debug, Default)]
pub struct LightMeta {
    pub turns_off_at_brightness1: bool,
    pub move_to_level_with_on_off_disable: bool,
    pub supports_hue_and_saturation: bool,
    pub apply_red_fix: bool,
    /// When an OFF with transition is sent as a plain OFF because the light is already OFF.
    pub no_off_transition_when_off: NoOffTransition,
}

/// Definition meta `noOffTransitionWhenOff`: a flag, or a function of the device.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NoOffTransition {
    #[default]
    Never,
    Always,
    /// `ikeaLight`: the firmware (`softwareBuildID`) is a valid loose semver above this version
    FirmwareAfter(&'static str),
}

impl NoOffTransition {
    pub fn applies(self, device: &DeviceRecord) -> bool {
        match self {
            Self::Never => false,
            Self::Always => true,
            Self::FirmwareAfter(version) => device
                .sw_build_id
                .as_deref()
                .is_some_and(|sw| crate::semver::gt_loose(sw, version)),
        }
    }
}

impl From<bool> for NoOffTransition {
    fn from(always: bool) -> Self {
        if always { Self::Always } else { Self::Never }
    }
}

/// herdsman `globalStore` values of `light_onoff_brightness` per device.
#[derive(Default)]
struct Memory {
    brightness: Option<f64>,
    turned_off_with_transition: Option<bool>,
}

/// Light state remembered between `/set`s of a device (herdsman `globalStore`).
fn memory<T>(meta: &Meta, f: impl FnOnce(&mut Memory) -> T) -> T {
    meta.store.with(meta.device.ieee_addr, "light", f)
}

/// `utils.getTransition` (`time` in 1/10 s): `utils.toNumber` of the message's or the options'
/// `transition` (`parseFloat`, so `"1.5s"` is 1.5), times 10. herdsman writes the time into the
/// frame with Node's `writeUInt16LE`: a fraction is cut off, a value out of range is its
/// `RangeError`.
pub(crate) fn transition(set: &SetMeta) -> Result<(u16, bool)> {
    let time = |v: &Json| -> Result<u16> {
        let tenths = crate::utils::to_number(v, Some("transition"))? * 10.0;
        let format = IntFormat::unsigned(2, Endian::Little);
        Ok(u16::try_from(checked_int(&number_json(tenths), format)?)?)
    };
    if let Some(t) = set.message.defined("transition") {
        return Ok((time(t)?, true));
    }
    if let Some(t) = set
        .meta
        .options
        .get("transition")
        .filter(|v| !v.is_null() && v.as_str() != Some(""))
    {
        return Ok((time(t)?, true));
    }
    Ok((0, false))
}

/// `Zcl.ManufacturerCode.IKEA_OF_SWEDEN`. A vendor in the generic light code on purpose:
/// herdsman's generic `utils.getTransition` checks for IKEA itself, for every light.
pub(crate) const IKEA: u16 = 0x117c;

/// `utils.getTransition(entity, "brightness", meta)`: IKEA lights skip the brightness when it is
/// set with a color and a transition, so the brightness is set without one (zigbee2mqtt issue
/// 1810). herdsman checks every member of a group; a group is represented by the member whose
/// converter runs.
fn brightness_transition(set: &SetMeta) -> Result<(u16, bool)> {
    let with_color = ["color", "color_temp"]
        .iter()
        .any(|k| set.message.get(*k).is_some_and(|v| !v.is_null()));
    if set.meta.device.manuf_id == Some(IKEA) && with_color {
        return Ok((0, false));
    }
    transition(set)
}

/// A level / color command with herdsman-converters' `optionalParams` (`optionsMask` and
/// `optionsOverride` 0), left out when the definition has `omitOptionalLevelAndColorParams`
/// (herdsman `getMetaValue(.., "allEqual")`: for a group, when every member's has it):
/// `light_command(set, gen_level_ctrl::Move { movemode, rate, ..Default::default() })`.
/// Commands herdsman always sends with the options use `cluster_command(c.with_options())`.
pub(crate) fn light_command<C: ClusterCommand + WithOptions>(set: &SetMeta, command: C) -> Action {
    if set.definition_flag(|f| f.omit_optional_level_and_color_params) {
        cluster_command(command)
    } else {
        cluster_command(command.with_options())
    }
}

/// genLevelCtrl `moveToLevelWithOnOff` (`with_on_off`) or `moveToLevel`, like [`light_command`].
pub(crate) fn level_command(set: &SetMeta, with_on_off: bool, level: u8, transtime: u16) -> Action {
    use gen_level_ctrl::{MoveToLevel, MoveToLevelWithOnOff};
    if with_on_off {
        light_command(
            set,
            MoveToLevelWithOnOff {
                level,
                transtime,
                ..Default::default()
            },
        )
    } else {
        light_command(
            set,
            MoveToLevel {
                level,
                transtime,
                ..Default::default()
            },
        )
    }
}

/// herdsman `await utils.sleep(ms); await getEntityOrFirstGroupMember(entity).read(..)`: the
/// light, or a group's first member, is read `ms` later; the `/set` waits for the answer, which
/// is published like a report.
pub(crate) fn read_after(ms: u64, cluster: &str, attributes: &[&str]) -> [Action; 2] {
    let read = ZclAction::read(cluster, attributes.iter().copied());
    let read = ReadThen::new(read, |_, _| Ok(SetResult::default())).from_member();
    [Action::Wait { ms }, read.into()]
}

fn state_str<'a>(meta: &Meta<'a>) -> Option<&'a str> {
    meta.state.get_str("state")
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
    /// definition meta `noOffTransitionWhenOff`
    pub no_off_transition_when_off: NoOffTransition,
    /// `moveToLevelWithOnOffDisable` as a function of the device
    pub move_disable_when: Option<DeviceCondition>,
    /// `endpointNames`: a light (effect, power on behavior) per endpoint
    pub endpoint_names: Option<Vec<String>>,
    /// `homeassistant`: discovery overrides of the light expose
    pub homeassistant: Option<Json>,
    /// `levelConfig.features`: the `level_config` expose
    pub level_config: Option<Vec<String>>,
    /// `levelReportingConfig`: the `currentLevel` reporting of `configureReporting`
    pub level_reporting: Option<ReportingConfig>,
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
            no_off_transition_when_off: NoOffTransition::Never,
            move_disable_when: None,
            endpoint_names: None,
            homeassistant: None,
            level_config: None,
            level_reporting: None,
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
            apply_red_fix: self.color.as_ref().is_some_and(|c| c.apply_red_fix),
            no_off_transition_when_off: self.no_off_transition_when_off,
        }
    }
}

/// `setupAttributes(device, ..)`: every endpoint with the cluster binds, reports and reads.
fn setup_attributes(cluster: &str, attributes: &[(&str, u16)]) -> Action {
    let reporting: Vec<_> = attributes
        .iter()
        .map(|(a, min)| {
            let cfg = ReportingConfig {
                min: *min,
                max: 65000,
                change: Some(1.0),
            };
            (*a, cfg)
        })
        .collect();
    setup_reporting_of(cluster, &reporting)
}

/// `setupAttributes(device, ..)` on every endpoint with the cluster.
fn setup_reporting_of(cluster: &str, attributes: &[(&str, ReportingConfig)]) -> Action {
    Action::ForEachEndpoint {
        endpoints: EndpointSelector::InputCluster(cluster.into()),
        actions: crate::extends::setup_attributes(cluster, attributes, true),
    }
}

/// `m.light` configure: `light.configure` (power source, color capabilities and temperature
/// range of every color endpoint), the reporting of `configureReporting`, power source.
fn light_configure(args: &LightArgs) -> Vec<Action> {
    let optional = |a: Action| Action::Optional(Box::new(a));
    let mut configure = vec![
        set_power_source_when_unknown("Mains (single phase)"),
        // try { capabilities; temperature range } catch {} per endpoint
        optional(Action::ForEachEndpoint {
            endpoints: EndpointSelector::InputCluster("lightingColorCtrl".into()),
            actions: vec![Action::Try {
                actions: vec![
                    read("lightingColorCtrl", &["colorCapabilities"]),
                    read(
                        "lightingColorCtrl",
                        &["colorTempPhysicalMin", "colorTempPhysicalMax"],
                    ),
                ],
                fallback: vec![],
            }],
        }),
    ];
    if args.configure_reporting {
        configure.push(setup_attributes("genOnOff", &[("onOff", 0)]));
        if args.brightness {
            // `{min: "5_SECONDS", max: "MAX", change: 1, ...levelReportingConfig}`
            let level = args.level_reporting.unwrap_or(ReportingConfig {
                min: 5,
                max: 65000,
                change: Some(1.0),
            });
            configure.push(setup_reporting_of(
                "genLevelCtrl",
                &[("currentLevel", level)],
            ));
        }
        if args.color_temp.is_some() {
            configure.push(setup_attributes(
                "lightingColorCtrl",
                &[("colorTemperature", 10)],
            ));
        }
        if let Some(c) = &args.color {
            let mut attributes = vec![];
            if c.modes.iter().any(|m| m == "xy") {
                attributes.extend([("currentX", 10), ("currentY", 10)]);
            }
            if c.modes.iter().any(|m| m == "hs") {
                let hue = if c.enhanced_hue {
                    "enhancedCurrentHue"
                } else {
                    "currentHue"
                };
                attributes.extend([(hue, 10), ("currentSaturation", 10)]);
            }
            configure.push(setup_attributes("lightingColorCtrl", &attributes));
        }
    }
    configure.push(set_power_source_when_unknown("Mains (single phase)"));
    configure
}

/// `m.light()`
pub fn light(args: &LightArgs) -> Extend {
    let lm = args.meta();
    let mut light = Expose::light();
    if args.brightness {
        light = light.with_brightness();
    }
    if let Some(ha) = &args.homeassistant {
        light = light.with_homeassistant(ha.clone());
    }
    let mut from_zigbee = vec![fz_on_off()];
    if args.brightness {
        from_zigbee.extend([fz_brightness(), fz_level_config()]);
    }
    let names = args.endpoint_names.as_deref();
    // exposeEndpoints(baseLightExpose) first: features added afterwards inherit the endpoint
    let mut lights = expose_endpoints(light, names);
    let mut onoff = if args.brightness {
        tz_light_onoff_brightness_when(lm, args.move_disable_when.clone(), OnOffBrightnessFix::None)
    } else {
        crate::converters::tz_on_off()
    };
    // `{...tz.light_onoff_brightness, endpoints: endpointNames}`
    onoff.endpoints.clone_from(&args.endpoint_names);
    let mut to_zigbee = vec![onoff, ignore("transition")];
    if args.brightness {
        to_zigbee.extend([
            tz_level_config(),
            ignore("rate"),
            tz_brightness_move(),
            tz_brightness_step(lm),
        ]);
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
        lights = lights
            .into_iter()
            .map(|l| l.with_color_temp(range))
            .collect();
        to_zigbee.extend([tz_colortemp_move(), tz_colortemp_step()]);
        if startup {
            to_zigbee.push(tz_colortemp_startup());
            lights = lights
                .into_iter()
                .map(|l| l.with_color_temp_startup(range))
                .collect();
        }
    }
    if let Some(color) = &args.color {
        let modes: Vec<&str> = color.modes.iter().map(String::as_str).collect();
        lights = lights.into_iter().map(|l| l.with_color(&modes)).collect();
        to_zigbee.extend([tz_hue_saturation_move(), tz_hue_saturation_step()]);
    }
    if let Some(features) = args.level_config.as_ref().filter(|_| args.brightness) {
        lights = lights
            .into_iter()
            .map(|l| l.with_level_config(features))
            .collect();
    }
    let mut exposes = lights;
    if args.effect {
        let mut effect = presets::effect();
        if args.color.is_some()
            && let Some(v) = effect.values.as_mut()
        {
            v.extend([json!("colorloop"), json!("stop_colorloop")]);
        }
        exposes.extend(expose_endpoints(effect, names));
        to_zigbee.push(tz_effect());
    }
    if args.power_on_behavior {
        exposes.extend(expose_endpoints(
            presets::power_on_behavior(&["off", "on", "toggle", "previous"]),
            names,
        ));
        from_zigbee.push(fz_power_on_behavior());
        to_zigbee.push(tz_power_on_behavior());
    }
    let configure = light_configure(args);
    Extend {
        exposes,
        from_zigbee,
        to_zigbee,
        configure,
        flags: DefinitionFlags {
            supports_enhanced_hue: args.color.as_ref().is_some_and(|c| c.enhanced_hue),
            ..Default::default()
        },
        ..Default::default()
    }
}
