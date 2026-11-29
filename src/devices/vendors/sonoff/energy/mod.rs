//! SONOFF power monitoring plugs (herdsman-converters `devices/sonoff.ts`): overload protection,
//! consumption history records, local fast scenes and the plugs' own `fromZigbee` converters.

mod consumption;
mod overload;
mod records;

pub use consumption::{clear_consumption_history, read_consumption_record};
pub use overload::overload_protection;
pub use records::read_record_with_multi_consumption;

use std::sync::Arc;

use serde_json::{Value as Json, json};

use crate::devices::converters::{cached, fz, fz_on_off};
use crate::devices::{FromZigbee, FzImpl, Payload, REPORT, number_json};

use crate::devices::vendors::sonoff::helpers::state;

/// `fzLocal.on_off_clear_electricity`: `fz.on_off`, plus `power` / `current` 0 when turned off
/// (the device keeps reporting them after turning off).
pub fn fz_on_off_clear_electricity() -> FromZigbee {
    let on_off = fz_on_off();
    let FzImpl::Native(inner) = on_off.convert.clone() else {
        return on_off;
    };
    FromZigbee {
        convert: FzImpl::Native(Arc::new(move |msg, meta| {
            let mut result = inner(msg, meta);
            if msg.data.get("onOff").and_then(Json::as_f64) == Some(0.0) {
                let p = result.get_or_insert_with(Payload::new);
                p.insert("power".into(), json!(0));
                p.insert("current".into(), json!(0));
            }
            result
        })),
        ..on_off
    }
}

/// S61SZBTPB `total_energy_consumption` (the `fzConvert` of its `m.numeric`): seMetering
/// `currentSummDelivered` scaled by the endpoint's cached `multiplier` / `divisor`.
pub fn fz_total_energy_consumption() -> FromZigbee {
    fz(
        "seMetering",
        REPORT,
        vec![],
        Arc::new(|msg, meta| {
            let value = msg.data.get("currentSummDelivered")?.as_f64()?;
            if value.is_nan() || value == 281_474_976_710_655.0 {
                return None;
            }
            let multiplier = cached(meta, msg, "seMetering", "multiplier")
                .filter(|v| *v != 0.0)
                .unwrap_or(1.0);
            let divisor = cached(meta, msg, "seMetering", "divisor")
                .filter(|v| *v != 0.0)
                .unwrap_or(1000.0);
            Some(state(
                "total_energy_consumption",
                number_json(value * multiplier / divisor),
            ))
        }),
    )
}

// overload protection (S60ZBTPF / S60ZBTPG)
