//! herdsman's legacy Tuya datapoint converters (lib/legacy.ts): covers, switches and sensors.

mod cover;
mod sensors;
mod switch;

pub use cover::{fz_legacy_cover, legacy_cover, tz_legacy_cover_control, tz_legacy_cover_options};
pub use sensors::{fz_air_quality, fz_dinrail_switch, fz_ts0222, fz_water_leak};
pub use switch::{fz_legacy_switch, fz_moes_switch, tz_legacy_switch_state, tz_moes_switch};

use serde_json::Value as Json;

use super::datapoints::data_value;
use crate::devices::ZclMessage;

/// `msg.data.dpValues`
fn dp_values(msg: &ZclMessage) -> impl Iterator<Item = &Json> {
    msg.data
        .get("dpValues")
        .and_then(Json::as_array)
        .into_iter()
        .flatten()
}

fn dp_of(dp_value: &Json) -> Option<u8> {
    dp_value["dp"].as_u64().and_then(|d| u8::try_from(d).ok())
}

/// `firstDpValue`: most legacy converters only look at the first datapoint of a message.
fn first_dp_value(msg: &ZclMessage) -> Option<(u8, Json)> {
    let dp_value = dp_values(msg).next()?;
    Some((dp_of(dp_value)?, data_value(dp_value)))
}
