//! SONOFF water valves: the SWV cyclic programs and its on / off converter, and the SWV-ZF /
//! SWV-ZN irrigation settings, plans, status and records.

mod cyclic;
mod history;
mod manual;
mod plans;
mod settings;
mod status;
mod units;

use std::sync::Arc;

use crate::devices::converters::{on_off_set, tz_on_off};
use crate::devices::utils::assert_number;
use crate::devices::{Meta, SetImpl, ToZigbee, number_json};

pub use cyclic::{Cyclic, cyclic_irrigation};
pub use history::read_swvzf_record;
pub use manual::{manual_default_settings, water_flow_unit};
pub use plans::irrigation_plan_settings_and_report;
pub use settings::{
    irrigation_plan_remove, irrigation_plan_removed_report, rain_delay, rain_delay_end_datetime,
    seasonal_watering_adjustment, valve_abnormal_state, valve_alarm_settings,
};
pub use status::irrigation_schedule_status;

/// `tzLocal.on_off_fixed_on_time`: `tz.on_off` with `on_time` given in tenths of the seconds
/// `tz.on_off` multiplies it into (https://github.com/Koenkk/zigbee2mqtt/issues/27980).
pub fn tz_on_off_fixed_on_time() -> ToZigbee {
    ToZigbee {
        set: Some(SetImpl::Native(Arc::new(|_, _, meta| {
            let Some(on_time) = meta.message.get("on_time").filter(|v| !v.is_null()) else {
                return on_off_set(meta.message.get("state"), meta);
            };
            let on_time = assert_number(on_time, Some("on_time"))?;
            let mut message = meta.message.clone();
            message.insert("on_time".into(), number_json(on_time / 10.0));
            let meta = Meta {
                message: &message,
                ..*meta
            };
            on_off_set(message.get("state"), &meta)
        }))),
        ..tz_on_off()
    }
}
