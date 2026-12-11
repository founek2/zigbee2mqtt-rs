//! [`Action::WriteLocalTime`] lowered: the write with the time when it runs.

use serde_json::json;

use super::computed;
use crate::{Action, ZclAction, ZclOptions};
use protocol::zcl::SendPolicy;

/// herdsman `constants.OneJanuary2000`, in milliseconds.
const ONE_JANUARY_2000_MS: i64 = 946_684_800_000;

impl Action {
    /// herdsman-converters `m.writeTimeDaily({endpointId})`: genTime `time` of `endpoint`,
    /// written with `sendPolicy: "queue"`.
    #[must_use]
    pub fn write_time_daily(endpoint: u8) -> Action {
        let write = ZclAction::write("genTime", vec![("time".into(), None, json!(0))]);
        Action::WriteLocalTime(Box::new(Action::WithOptions {
            options: ZclOptions::send_policy(SendPolicy::Queue),
            action: Box::new(write.endpoint(endpoint)),
        }))
    }
}

/// [`Action::WriteLocalTime`]: `write` with its attribute values set when it runs.
pub(super) fn write_local_time(write: &Action) -> Action {
    let write = write.clone();
    computed(move |_| vec![with_time(write.clone(), local_seconds_since_2000())])
}

fn with_time(action: Action, seconds: i64) -> Action {
    match action {
        Action::Zcl(write) => Action::Zcl(zcl_with_time(write, seconds)),
        Action::WithOptions { options, action } => Action::WithOptions {
            options,
            action: Box::new(zcl_with_time(*action, seconds)),
        },
        other => other,
    }
}

fn zcl_with_time(action: ZclAction, seconds: i64) -> ZclAction {
    match action {
        ZclAction::Write {
            endpoint,
            cluster,
            attributes,
            manufacturer_code,
            disable_response,
        } => ZclAction::Write {
            endpoint,
            cluster,
            attributes: (attributes.into_iter())
                .map(|(name, data_type, _)| (name, data_type, json!(seconds)))
                .collect(),
            manufacturer_code,
            disable_response,
        },
        other => other,
    }
}

/// `Math.round((Date.now() - OneJanuary2000) / 1000 + new Date().getTimezoneOffset() * -1 * 60)`
fn local_seconds_since_2000() -> i64 {
    let now = chrono::Local::now();
    let offset = i64::from(now.offset().local_minus_utc());
    // whole milliseconds rounded to seconds like `Math.round` (half up)
    (now.timestamp_millis() - ONE_JANUARY_2000_MS + 500).div_euclid(1000) + offset
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seconds_since_2000_in_local_time() {
        let offset = i64::from(chrono::Local::now().offset().local_minus_utc());
        let expected = chrono::Utc::now().timestamp() - ONE_JANUARY_2000_MS / 1000 + offset;
        assert!((local_seconds_since_2000() - expected).abs() <= 1);
    }

    /// The time goes into every attribute of the write, under its options.
    #[test]
    fn time_replaces_the_values() {
        let Action::WriteLocalTime(write) = Action::write_time_daily(1) else {
            panic!("not a WriteLocalTime");
        };
        let Action::WithOptions { action, .. } = with_time(*write, 42) else {
            panic!("options lost");
        };
        let ZclAction::Write {
            attributes,
            endpoint,
            ..
        } = *action
        else {
            panic!("not a write");
        };
        assert_eq!(endpoint, Some(1));
        assert_eq!(attributes, vec![("time".into(), None, json!(42))]);
    }
}
