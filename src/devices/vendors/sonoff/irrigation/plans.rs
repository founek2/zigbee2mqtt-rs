//! Irrigation plans (`irrigationPlanSettingsAndReport`): command 0x06 `irrigationPlanSettings`
//! writes one of six plans (28 bytes, big endian), the device answers with a status and reports
//! a plan with command 0x09 `irrigationPlanReport`.

use std::sync::Arc;

use serde_json::{Map, Value as Json, json};

use crate::database::DeviceRecord;
use crate::devices::converters::fz;
use crate::devices::exposes::{Expose, access};
use crate::devices::utils::assert_object;
use crate::devices::{
    Action, Extend, MessageType, Meta, Payload, SetImpl, SetMeta, SetResult, ToZigbee, ZclAction,
};
use crate::js;

use super::super::CLUSTER;
use super::super::helpers::{parse_raw_command, state};
use super::super::time::{UTC_EPOCH, format_utc, parse_iso_with_offset};
use super::units::{amount_unit, amount_unit_code, composite_endpoints, from_endpoints, unified};

const LOOP_MODES: [&str; 4] = ["odd_days", "even_days", "day_interval", "weekdays"];
const MODES: [&str; 3] = ["duration", "capacity", "duration_with_interval"];
const DAYS: [&str; 7] = [
    "sunday",
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
];

fn values(v: &[&str]) -> Vec<Json> {
    v.iter().map(|s| json!(s)).collect()
}

/// `irrigation_plan_settings` (`a` = SET) or `irrigation_plan_report` (`a` = STATE).
/// The features of the plan settings (writable, with ranges) or of the plan report.
#[derive(Clone, Copy)]
struct Features {
    settings: bool,
}

impl Features {
    fn access(self) -> i64 {
        if self.settings {
            access::SET
        } else {
            access::STATE
        }
    }

    fn num(self, name: &str) -> Expose {
        Expose::numeric(name, self.access())
    }

    /// A number with its range in the settings, a plain one in the report.
    fn bounded(self, name: &str, min: i64, max: i64) -> Expose {
        if self.settings {
            self.num(name)
                .with_value_min(json!(min))
                .with_value_max(json!(max))
        } else {
            self.num(name)
        }
    }

    /// [`Self::bounded`] with the unit minutes in the settings.
    fn minutes(self, name: &str, min: i64, max: i64) -> Expose {
        let e = self.bounded(name, min, max);
        if self.settings { e.with_unit("min") } else { e }
    }

    fn binary(self, name: &str) -> Expose {
        Expose::binary(name, self.access(), json!(true), json!(false))
    }

    /// When the plan runs: index, enable state, loop, enable date and start time.
    fn schedule(self, plan: Expose) -> Expose {
        let (a, effective) = (
            self.access(),
            if self.settings {
                "Only effective"
            } else {
                "Effective"
            },
        );
        let days = DAYS.iter().fold(
            Expose::composite("loop_type_week_days", "loop_type_week_days", a)
                .with_description(&format!("{effective} when loop_type_mode is weekdays")),
            |e, d| e.with_feature(self.binary(d)),
        );
        let (date, time) = if self.settings {
            (
                "Enable date in local YYYY-MM-DD format.",
                "Start time in local HH:mm format (24-hour, zero-padded).",
            )
        } else {
            (
                "Enable date in local YYYY-MM-DD format (local day start)",
                "Start time in local HH:mm format (24-hour)",
            )
        };
        let index = self.bounded("plan_index", 0, 5);
        plan.with_feature(if self.settings {
            index.with_description("Plan index")
        } else {
            index
        })
        .with_feature(self.binary("enable_state"))
        .with_feature(Expose::enumeration(
            "loop_type_mode",
            a,
            values(&LOOP_MODES),
        ))
        .with_feature(
            self.bounded("loop_type_interval_days", 1, 30)
                .with_description(&format!("{effective} when loop_type_mode is day_interval")),
        )
        .with_feature(days)
        .with_feature(Expose::text("enable_date", a).with_description(date))
        .with_feature(Expose::text("start_time", a).with_description(time))
    }

    /// How much it waters: mode, durations and (with a flow meter) the amount.
    fn amount(self, plan: Expose, has_flow_meter: bool, device: Option<&DeviceRecord>) -> Expose {
        let a = self.access();
        let modes: &[&str] = if has_flow_meter {
            &MODES
        } else {
            &["duration", "duration_with_interval"]
        };
        let mut e = plan
            .with_feature(Expose::enumeration("irrigation_mode", a, values(modes)))
            .with_feature(self.minutes("irrigation_total_duration", 0, 719))
            .with_feature(self.minutes("irrigation_duration", 1, 60))
            .with_feature(self.minutes("interval_duration", 1, 60));
        if has_flow_meter {
            let full = device.is_none() || unified(device);
            if !self.settings || !full {
                let units: &[&str] = if full {
                    &["us_gallon", "liter", "imperial_gallon"]
                } else {
                    &["us_gallon", "liter"]
                };
                e = e.with_feature(Expose::enumeration(
                    "irrigation_amount_unit",
                    a,
                    values(units),
                ));
            }
            e = e
                .with_feature(self.bounded("irrigation_amount", 1, 10000))
                .with_feature(self.minutes("fail_safe", 0, 719));
        }
        e
    }
}

fn plan_expose(has_flow_meter: bool, device: Option<&DeviceRecord>, settings: bool) -> Expose {
    let f = Features { settings };
    let plan = if settings {
        Expose::composite(
            "irrigation_plan_settings",
            "irrigation_plan_settings",
            access::STATE_SET,
        )
        .with_description("Set irrigation plan")
    } else {
        Expose::composite(
            "irrigation_plan_report",
            "irrigation_plan_report",
            access::STATE,
        )
        .with_description("Irrigation plan report")
    };
    f.amount(f.schedule(plan), has_flow_meter, device)
        .with_feature(
            Expose::text("create_datetime", f.access()).with_description(
                "Create datetime in ISO format with timezone (e.g. YYYY-MM-DDTHH:mm:ss+08:00)",
            ),
        )
}

/// The irrigation mode as published: without a flow meter only the two duration modes.
fn mode_name(has_flow_meter: bool, code: u8) -> &'static str {
    let mode = MODES.get(usize::from(code)).copied();
    match (has_flow_meter, mode) {
        (true, m) => m.unwrap_or("duration"),
        (false, Some("duration_with_interval")) => "duration_with_interval",
        (false, _) => "duration",
    }
}

/// An `irrigationPlanReport` payload (at least 28 bytes).
fn parse_report(has_flow_meter: bool, p: &[u8], device: &DeviceRecord) -> Option<Json> {
    if p.len() < 28 {
        return None;
    }
    let be16 = |i: usize| u16::from_be_bytes([p[i], p[i + 1]]);
    let be32 = |i: usize| i64::from(u32::from_be_bytes([p[i], p[i + 1], p[i + 2], p[i + 3]]));
    let (loop_mode, loop_value) = (p[2], p[3]);
    let enable_device = be32(4);
    let offset = crate::util::local_utc_offset_at(enable_device + UTC_EPOCH);
    let enable_date = format_utc(enable_device - offset + UTC_EPOCH, offset)[..10].to_string();
    let start = be32(9);
    let start_time = format!("{:02}:{:02}", start / 3600, (start % 3600) / 60);
    let week_days = |mask: u8| -> Json {
        Json::Object(
            DAYS.iter()
                .zip(0..)
                .map(|(d, bit)| ((*d).to_string(), json!(mask & (1 << bit) != 0)))
                .collect(),
        )
    };
    let mut plan = Map::new();
    plan.insert("plan_index".into(), json!(p[0]));
    plan.insert("enable_state".into(), json!(p[1] == 1));
    // an unknown mode is `undefined`: left out of the published JSON
    if let Some(m) = LOOP_MODES.get(usize::from(loop_mode)) {
        plan.insert("loop_type_mode".into(), json!(m));
    }
    plan.insert(
        "loop_type_interval_days".into(),
        json!(if loop_mode == 2 { loop_value } else { 0 }),
    );
    plan.insert(
        "loop_type_week_days".into(),
        week_days(if loop_mode == 3 { loop_value } else { 0 }),
    );
    plan.insert("enable_date".into(), json!(enable_date));
    plan.insert("start_time".into(), json!(start_time));
    plan.insert(
        "irrigation_mode".into(),
        json!(mode_name(has_flow_meter, p[8])),
    );
    plan.insert("irrigation_total_duration".into(), json!(be16(13)));
    plan.insert("irrigation_duration".into(), json!(be16(15)));
    plan.insert("interval_duration".into(), json!(be16(17)));
    if has_flow_meter {
        if let Some(unit) = amount_unit(p[19], Some(device)) {
            plan.insert("irrigation_amount_unit".into(), json!(unit));
        }
        plan.insert("irrigation_amount".into(), json!(be16(20)));
        plan.insert("fail_safe".into(), json!(be16(22)));
    }
    plan.insert(
        "create_datetime".into(),
        json!(format_utc(be32(24), offset)),
    );
    Some(Json::Object(plan))
}

/// `parseIntWithDefault`: unset is the default; anything else must be an integer in range.
fn int(value: &Map<String, Json>, field: &str, default: f64, min: f64, max: f64) -> Option<u32> {
    let n = value
        .get(field)
        .filter(|v| !v.is_null())
        .map_or(default, js::number);
    if n.fract() != 0.0 || !(min..=max).contains(&n) {
        tracing::error!(
            "irrigation_plan_settings invalid {field}, expected integer in range [{min}, {max}]."
        );
        return None;
    }
    Some(js::to_uint32(n))
}

/// `YYYY-MM-DD` as device seconds since 2000 (the date's start as if it were UTC).
fn enable_date(value: Option<&Json>) -> Option<u32> {
    const INVALID: &str =
        "irrigation_plan_settings invalid enable_date, expected local date in YYYY-MM-DD format.";
    let text = value.and_then(Json::as_str).filter(|t| {
        let b = t.as_bytes();
        b.len() == 10
            && b[4] == b'-'
            && b[7] == b'-'
            && b.iter()
                .enumerate()
                .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
    });
    let date = text.and_then(|t| chrono::NaiveDate::parse_from_str(t, "%Y-%m-%d").ok());
    let Some(date) = date.filter(|d| chrono::Datelike::year(d) >= 100) else {
        tracing::error!("{INVALID}");
        return None;
    };
    let seconds = date.and_hms_opt(0, 0, 0)?.and_utc().timestamp() - UTC_EPOCH;
    let Ok(device) = u32::try_from(seconds) else {
        tracing::error!(
            "irrigation_plan_settings invalid enable_date, converted 2000-local value out of uint32 range."
        );
        return None;
    };
    Some(device)
}

/// `HH:mm` as seconds after midnight.
fn start_time(value: Option<&Json>) -> Option<u32> {
    let b = value
        .and_then(Json::as_str)
        .map(str::as_bytes)
        .unwrap_or_default();
    let ok = b.len() == 5
        && b[2] == b':'
        && matches!(
            (b[0], b[1]),
            (b'0' | b'1', b'0'..=b'9') | (b'2', b'0'..=b'3')
        )
        && matches!((b[3], b[4]), (b'0'..=b'5', b'0'..=b'9'));
    if !ok {
        tracing::error!("irrigation_plan_settings invalid start_time, expected HH:mm.");
        return None;
    }
    let digits = |i: usize| u32::from(b[i] - b'0') * 10 + u32::from(b[i + 1] - b'0');
    Some(digits(0) * 3600 + digits(3) * 60)
}

/// The 28 byte plan, `None` (nothing sent) when a field is invalid.
fn encode(has_flow_meter: bool, v: &Map<String, Json>, meta: &Meta) -> Option<Vec<u8>> {
    let mut p = vec![u8::try_from(int(v, "plan_index", 0.0, 0.0, 5.0)?).ok()?];
    p.push(u8::from(v.get("enable_state").is_some_and(js::truthy)));
    let loop_mode = v
        .get("loop_type_mode")
        .and_then(Json::as_str)
        .and_then(|m| LOOP_MODES.iter().position(|l| *l == m))
        .unwrap_or(0);
    let loop_value = match loop_mode {
        2 => u8::try_from(int(v, "loop_type_interval_days", 1.0, 1.0, 30.0)?).ok()?,
        3 => v
            .get("loop_type_week_days")
            .and_then(Json::as_object)
            .map_or(0, |days| {
                DAYS.iter()
                    .zip(0..)
                    .filter(|(d, _)| days.get(**d) == Some(&json!(true)))
                    .fold(0, |m, (_, bit)| m | (1 << bit))
            }),
        _ => 0,
    };
    p.extend([u8::try_from(loop_mode).ok()?, loop_value]);
    p.extend(enable_date(v.get("enable_date"))?.to_be_bytes());
    let mode = v.get("irrigation_mode").and_then(Json::as_str);
    let mode = match (has_flow_meter, mode) {
        (true, m) => MODES.iter().position(|x| Some(*x) == m).unwrap_or(0),
        (false, Some("duration_with_interval")) => 2,
        (false, _) => 0,
    };
    p.push(u8::try_from(mode).ok()?);
    p.extend(start_time(v.get("start_time"))?.to_be_bytes());
    let be16 = |n: u32| [((n >> 8) & 0xff) as u8, (n & 0xff) as u8];
    p.extend(be16(int(v, "irrigation_total_duration", 10.0, 0.0, 719.0)?));
    p.extend(be16(int(v, "irrigation_duration", 2.0, 1.0, 60.0)?));
    p.extend(be16(int(v, "interval_duration", 3.0, 1.0, 60.0)?));
    let device = Some(meta.device);
    let mut unit = if has_flow_meter {
        v.get("irrigation_amount_unit").cloned()
    } else {
        Some(json!("liter"))
    };
    if has_flow_meter && unit.is_none() && unified(device) {
        unit = meta.state.get("water_flow_unit").cloned();
    }
    let unit = unit
        .filter(|u| !u.is_null())
        .unwrap_or_else(|| json!("liter"));
    let Some(code) = amount_unit_code(Some(&unit), device) else {
        tracing::error!(
            "irrigation_plan_settings invalid irrigation_amount_unit, expected one of: us_gallon, liter."
        );
        return None;
    };
    p.push(code);
    p.extend(be16(if has_flow_meter {
        int(v, "irrigation_amount", 30.0, 1.0, 10000.0)?
    } else {
        10
    }));
    p.extend(be16(if has_flow_meter {
        int(v, "fail_safe", 10.0, 0.0, 719.0)?
    } else {
        10
    }));
    const INVALID: &str = "irrigation_plan_settings invalid create_datetime, expected ISO 8601 datetime with timezone offset (Z or ±HH:mm).";
    let Some(created) = v
        .get("create_datetime")
        .and_then(Json::as_str)
        .and_then(parse_iso_with_offset)
    else {
        tracing::error!("{INVALID}");
        return None;
    };
    let Ok(created) = u32::try_from(created) else {
        tracing::error!(
            "irrigation_plan_settings invalid create_datetime, converted unix out of uint32 range."
        );
        return None;
    };
    p.extend(created.to_be_bytes());
    Some(p)
}

/// `sonoffExtend.irrigationPlanSettingsAndReport(hasFlowMeter, endpointNames)`
pub fn irrigation_plan_settings_and_report(
    has_flow_meter: bool,
    endpoint_names: Option<Vec<String>>,
) -> Extend {
    let names = endpoint_names.clone();
    let from_zigbee = fz(
        CLUSTER,
        [MessageType::Raw],
        vec![],
        Arc::new(move |msg, meta| {
            let (id, payload) = parse_raw_command(msg.frame()?)?;
            if !from_endpoints(names.as_deref(), meta, msg) {
                return None;
            }
            match id {
                0x06 => {
                    match payload.first() {
                        None => {
                            tracing::error!("irrigationPlanSettingsReply invalid payload length");
                        }
                        Some(0) => {}
                        Some(status) => {
                            tracing::error!("irrigationPlanSettingsReply failed, status={status}");
                        }
                    }
                    None
                }
                0x09 => {
                    let plan = parse_report(has_flow_meter, payload, meta.device)?;
                    Some(Payload::from_iter([(
                        meta.postfix("irrigation_plan_report", msg),
                        plan,
                    )]))
                }
                _ => None,
            }
        }),
    );
    let set = SetImpl::Native(Arc::new(move |key: &str, value: &Json, set: &SetMeta| {
        let object = assert_object(value, Some(key))?;
        let Some(payload) = encode(has_flow_meter, object, &set.meta) else {
            return Ok(SetResult::default());
        };
        let mut plan = object.clone();
        if unified(Some(set.meta.device)) {
            plan.remove("irrigation_amount_unit");
        }
        Ok(SetResult {
            actions: vec![Action::Zcl(
                ZclAction::command(CLUSTER, 0x06, payload).disable_response(false),
            )],
            state: state(key, Json::Object(plan)),
        })
    }));
    let names = endpoint_names.clone();
    Extend {
        dynamic_exposes: vec![Arc::new(move |device, _| {
            [true, false]
                .into_iter()
                .flat_map(|settings| {
                    composite_endpoints(
                        plan_expose(has_flow_meter, device, settings),
                        names.as_deref(),
                    )
                })
                .collect()
        })],
        from_zigbee: vec![from_zigbee],
        to_zigbee: vec![ToZigbee {
            endpoints: endpoint_names,
            keys: vec!["irrigation_plan_settings".into()],
            options: vec![],
            set: Some(set),
            get: None,
        }],
        ..Default::default()
    }
}
