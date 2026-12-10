//! [`Action::WriteLocalTime`] lowered: a genTime write of the time when it runs.

use serde_json::json;

use super::device_step;
use crate::{Action, ZclAction, ZclOptions};
use protocol::zcl::SendPolicy;

/// herdsman `constants.OneJanuary2000`, in milliseconds.
const ONE_JANUARY_2000_MS: i64 = 946_684_800_000;

/// [`Action::WriteLocalTime`] (herdsman-converters `m.writeTimeDaily`): genTime `time` written
/// to `endpoint` with `sendPolicy: "queue"`. Device only.
pub(super) fn write_local_time(action: &Action, endpoint: u8) -> Action {
    device_step(action, move |_| {
        let write = ZclAction::write(
            "genTime",
            vec![("time".into(), None, json!(local_seconds_since_2000()))],
        );
        vec![Action::WithOptions {
            options: ZclOptions::send_policy(SendPolicy::Queue),
            action: Box::new(write.endpoint(endpoint)),
        }]
    })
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
}
