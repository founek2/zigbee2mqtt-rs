//! Modern extends callable from scripts (`on_off(#{..})`, `numeric(#{..})`, `light(#{..})`, ...),
//! registered in groups by topic.

mod args;
mod attributes;
mod basic;
mod light;
mod metering;
mod quirks;
mod thermostat;

use rhai::Engine;

pub(crate) use args::battery_args;
pub(super) use args::{access_value, reporting_config};
pub(crate) use attributes::{action_enum_lookup, attribute_extend};
pub(crate) use light::{cover_meta, light_args};

pub(crate) fn register_extends(engine: &mut Engine) {
    basic::register_basic(engine);
    basic::register_endpoints(engine);
    attributes::register_attributes(engine);
    metering::register_metering(engine);
    metering::register_commands(engine);
    quirks::register_quirks(engine);
    light::register_light(engine);
    thermostat::register_thermostat(engine);
    quirks::register_custom_clusters(engine);
    basic::register_battery_helpers(engine);
}
