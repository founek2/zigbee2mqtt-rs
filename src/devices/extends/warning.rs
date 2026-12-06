//! Sirens (ssIasWd `startWarning`): the modern `m.iasWarning()` and the legacy `tz.warning`.

use std::sync::Arc;

use anyhow::{Result, anyhow, bail};
use serde_json::{Value as Json, json};

use crate::devices::converters::{cluster_command, fz, read, write};
use crate::devices::exposes::{Expose, access};
use crate::devices::utils::get_from_lookup;
use crate::devices::{
    ConvertTarget, Extend, GetImpl, Payload, REPORT, SetImpl, SetMeta, SetResult, ToZigbee,
};
use crate::js;
use crate::protocol::zcl::specific::ss_ias_wd::StartWarning;

const MODES: [(&str, u8); 7] = [
    ("stop", 0),
    ("burglar", 1),
    ("fire", 2),
    ("emergency", 3),
    ("police_panic", 4),
    ("fire_panic", 5),
    ("emergency_panic", 6),
];
/// Levels of the siren, the strobe and the squawk
const LEVELS: [(&str, u8); 4] = [("low", 0), ("medium", 1), ("high", 2), ("very_high", 3)];

/// The values of a `warning` request after herdsman's defaults.
struct Warning<'a> {
    mode: &'a Json,
    level: &'a Json,
    strobe: bool,
    duration: f64,
    strobe_duty_cycle: f64,
    strobe_level: u8,
}

impl Warning<'_> {
    /// `startWarning` with the info byte in the usual order (mode, strobe, level from the high
    /// bits) or `reversed` (zigbee2mqtt issue 8310).
    fn command(&self, reversed: bool) -> Result<crate::devices::Action> {
        let mode = *get_from_lookup(self.mode, &MODES)?;
        let level = *get_from_lookup(self.level, &LEVELS)?;
        let strobe = u8::from(self.strobe);
        let info = if reversed {
            mode + (strobe << 4) + (level << 6)
        } else {
            (mode << 4) + (strobe << 2) + level
        };
        let int = |v: f64, what: &str| {
            js_int(v).ok_or_else(|| anyhow!("Invalid {what} '{}'", js::number_to_string(v)))
        };
        Ok(cluster_command(StartWarning {
            startwarninginfo: info,
            warningduration: u16::try_from(int(self.duration, "duration")?)?,
            strobedutycycle: u8::try_from(int(self.strobe_duty_cycle, "strobe_duty_cycle")?)?,
            strobelevel: self.strobe_level,
        }))
    }
}

/// An integral JavaScript number (what herdsman's buffer writes accept).
#[expect(
    clippy::cast_possible_truncation,
    reason = "checked to be integral and within i64 first"
)]
fn js_int(v: f64) -> Option<i64> {
    (v.fract() == 0.0 && v.abs() < 9.0e15).then_some(v as i64)
}

fn field<'a>(value: &'a Json, key: &str) -> Option<&'a Json> {
    value.get(key).filter(|v| !v.is_null())
}

/// `value.x != null ? f(value.x) : default` for the duty cycle and the strobe level.
fn strobe_settings(value: &Json) -> Result<(f64, u8)> {
    let duty = field(value, "strobe_duty_cycle").map_or(0.0, |v| js::number(v) * 10.0);
    let level =
        field(value, "strobe_level").map_or(Ok(1), |v| get_from_lookup(v, &LEVELS).copied())?;
    Ok((duty, level))
}

/// `value.mode || "emergency"` (and the like for the level).
fn or<'a>(value: &'a Json, key: &str, default: &'a Json) -> &'a Json {
    value.get(key).filter(|v| js::truthy(v)).unwrap_or(default)
}

/// The `warning` composite.
fn warning_expose() -> Expose {
    let levels = || LEVELS.iter().map(|(k, _)| json!(k)).collect();
    Expose::composite("warning", "warning", access::SET)
        .with_feature(
            Expose::enumeration(
                "mode",
                access::SET,
                MODES.iter().map(|(k, _)| json!(k)).collect(),
            )
            .with_description("Mode of the warning (sound effect)"),
        )
        .with_feature(
            Expose::enumeration("level", access::SET, levels()).with_description("Sound level"),
        )
        .with_feature(
            Expose::enumeration("strobe_level", access::SET, levels())
                .with_description("Intensity of the strobe"),
        )
        .with_feature(
            Expose::binary("strobe", access::SET, json!(true), json!(false))
                .with_description("Turn on/off the strobe (light) during warning"),
        )
        .with_feature(
            Expose::numeric("strobe_duty_cycle", access::SET)
                .with_value_max(json!(10))
                .with_value_min(json!(0))
                .with_description("Length of the flash cycle"),
        )
        .with_feature(
            Expose::numeric("duration", access::SET)
                .with_unit("s")
                .with_description("Duration in seconds of the alarm"),
        )
}

fn warning_converter(
    set: impl Fn(&Json, &SetMeta) -> Result<crate::devices::Action> + Send + Sync + 'static,
) -> ToZigbee {
    ToZigbee {
        keys: vec!["warning".into()],
        set: Some(SetImpl::Native(Arc::new(move |_, value, meta| {
            Ok(SetResult {
                actions: vec![set(value, meta)?],
                state: Payload::new(),
            })
        }))),
        ..Default::default()
    }
}

/// `m.iasWarning({reversePayload, maxDuration})`: a stop request defaults to no strobe, no
/// duration and a low level. `max_duration`: `Some((min, max))` adds the `max_duration`
/// setting (herdsman's defaults 0 and 65534).
pub fn ias_warning(reverse_payload: bool, max_duration: Option<(f64, f64)>) -> Extend {
    let mut exposes = vec![warning_expose()];
    let mut to_zigbee = vec![warning_converter(move |value, _| {
        let mode = or(value, "mode", &json!("emergency")).clone();
        let stop = mode == json!("stop");
        let level = or(value, "level", &json!(if stop { "low" } else { "medium" })).clone();
        let (strobe_duty_cycle, strobe_level) = strobe_settings(value)?;
        Warning {
            mode: &mode,
            level: &level,
            strobe: field(value, "strobe").map_or(!stop, js::truthy),
            duration: field(value, "duration").map_or(if stop { 0.0 } else { 10.0 }, js::number),
            strobe_duty_cycle,
            strobe_level,
        }
        .command(reverse_payload)
    })];
    let mut from_zigbee = vec![];
    if let Some((min, max)) = max_duration {
        exposes.push(
            Expose::numeric("max_duration", access::ALL)
                .with_unit("s")
                .with_value_min(crate::devices::number_json(min))
                .with_value_max(crate::devices::number_json(max))
                .with_description("Max duration in seconds of the alarm"),
        );
        from_zigbee.push(fz(
            "ssIasWd",
            REPORT,
            vec![],
            Arc::new(|msg, _| {
                let mut p = Payload::new();
                if let Some(v) = msg.data.get("maxDuration") {
                    p.insert("max_duration".into(), v.clone());
                }
                Some(p)
            }),
        ));
        to_zigbee.push(ToZigbee {
            keys: vec!["max_duration".into()],
            set: Some(SetImpl::Native(Arc::new(|key, value, _| {
                Ok(SetResult {
                    actions: vec![write("ssIasWd", "maxDuration", value.clone())],
                    state: Payload::from_iter([(key.to_string(), value.clone())]),
                })
            }))),
            get: Some(GetImpl::Native(Arc::new(|_, _| {
                Ok(vec![read("ssIasWd", &["maxDuration"])])
            }))),
            ..Default::default()
        });
    }
    Extend {
        exposes,
        from_zigbee,
        to_zigbee,
        ..Default::default()
    }
}

/// `tz.warning`: the legacy converter (strobe on and 10 s unless given, also for a stop; some
/// models take the info byte reversed or need an all-zero one to stop).
pub fn tz_warning() -> ToZigbee {
    warning_converter(|value, meta| {
        if matches!(meta.target, ConvertTarget::Group(_)) {
            bail!("Not supported for groups");
        }
        let model = meta.meta.model;
        let mode = or(value, "mode", &json!("emergency")).clone();
        let mut level = or(value, "level", &json!("medium")).clone();
        let mut strobe = field(value, "strobe").is_none_or(js::truthy);
        // SIRZB-110/111 require an all-zero info byte to reliably stop the siren
        if mode == json!("stop") && ["SIRZB-110", "SIRZB-111"].contains(&model) {
            if field(value, "level").is_none() {
                level = json!("low");
            }
            if field(value, "strobe").is_none() {
                strobe = false;
            }
        }
        let (strobe_duty_cycle, strobe_level) = strobe_settings(value)?;
        let reversed = ["SIRZB-110", "SRAC-23B-ZBSR", "AV2010/29A", "AV2010/24A"].contains(&model);
        Warning {
            mode: &mode,
            level: &level,
            strobe,
            duration: field(value, "duration").map_or(10.0, js::number),
            strobe_duty_cycle,
            strobe_level,
        }
        .command(reversed)
    })
}
