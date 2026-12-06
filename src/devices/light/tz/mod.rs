//! Light `toZigbee` converters (`light_onoff_brightness`, `light_color`, `light_colortemp`, moves, steps, ...).
//!
//! Split by topic: brightness (`brightness.rs`), color and hue / saturation (`color.rs`), color
//! temperature (`colortemp.rs`) and effects (`effects.rs`).

mod brightness;
mod color;
mod colortemp;
mod effects;

use crate::devices::{Action, SetResult, ToZigbee, ZclAction};

pub(crate) use brightness::onoff_brightness_set;
pub(crate) use brightness::tz_brightness_step;
pub use brightness::{
    tz_brightness_move, tz_light_onoff_brightness, tz_light_onoff_brightness_when,
};
pub(crate) use color::{
    color_set, tz_color, tz_color_mode, tz_color_options, tz_color_via_color,
    tz_hue_saturation_move, tz_hue_saturation_step,
};
pub(crate) use colortemp::{tz_colortemp_move, tz_colortemp_startup, tz_colortemp_step};
pub(crate) use effects::{effect_set, tz_effect};

pub(crate) fn ignore(key: &str) -> ToZigbee {
    ToZigbee::new([key]).on_set(|_, _, _| Ok(SetResult::default()))
}

pub(super) fn read_owned(cluster: &str, attributes: Vec<String>) -> Action {
    Action::Zcl(ZclAction::read(cluster, attributes))
}
