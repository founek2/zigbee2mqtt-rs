//! Covers: `fz.cover_position_tilt`, `tz.cover_state`, `tz.cover_position_tilt`, `tz.cover_mode`
//! and `m.windowCovering()`.

use std::sync::Arc;

use anyhow::Result;
use serde_json::{Value as Json, json};

use super::{ReportingConfig, expose_endpoints, setup_reporting};
use crate::devices::converters::{cluster_command, fz, read};
use crate::devices::exposes::{Expose, presets};
use crate::devices::utils::{assert_number, assert_string, lookup_error};
use crate::devices::{
    Action, EndpointSelector, Extend, FromZigbee, GetImpl, Meta, Payload, REPORT, SetImpl,
    SetResult, ToZigbee, ZclAction,
};
use crate::js;
use crate::protocol::zcl::specific::closures_window_covering;

/// Definition meta of the cover converters.
#[derive(Clone, Copy, Debug, Default)]
pub struct CoverMeta {
    /// `meta.coverInverted`: the device reports 100 for open
    pub inverted: bool,
    /// `meta.coverStateFromTilt`: the state follows the tilt instead of the lift
    pub state_from_tilt: bool,
    /// `meta.coverPositionTiltDisableReport`
    pub disable_report: bool,
}

fn option(meta: &Meta, key: &str) -> bool {
    meta.options.get(key).is_some_and(js::truthy)
}

/// The `invert_cover` option (`presets::invert_cover`).
pub fn invert_cover(meta: &Meta) -> bool {
    option(meta, "invert_cover")
}

/// `invert_cover` XOR `meta.coverInverted`
fn inverted(cm: CoverMeta, meta: &Meta) -> bool {
    cm.inverted != invert_cover(meta)
}

/// `fz.cover_position_tilt`: Zigbee reports 0 for open; zigbee2mqtt publishes 100 for open
/// unless inverted. Values above 100 (unknown, e.g. ubisys J1's 255) are skipped.
pub fn fz_cover_position_tilt(cm: CoverMeta) -> FromZigbee {
    fz(
        "closuresWindowCovering",
        REPORT,
        vec![presets::invert_cover()],
        Arc::new(move |msg, meta| {
            let invert = inverted(cm, meta);
            let d = &msg.data;
            let percent = |k: &str| d.get(k).and_then(Json::as_f64).filter(|v| *v <= 100.0);
            let mut p = Payload::new();
            let state = |closed: bool| json!(if closed { "CLOSE" } else { "OPEN" });
            if let Some(v) = percent("currentPositionLiftPercentage") {
                p.insert(meta.postfix("position", msg), position(v, invert));
                if !cm.state_from_tilt {
                    let closed = if invert { v == 0.0 } else { v == 100.0 };
                    p.insert(meta.postfix("state", msg), state(closed));
                }
            }
            if let Some(v) = percent("currentPositionTiltPercentage") {
                p.insert(meta.postfix("tilt", msg), position(v, invert));
                if cm.state_from_tilt {
                    let open = if invert { v == 100.0 } else { v == 0.0 };
                    p.insert(meta.postfix("state", msg), state(!open));
                }
            }
            if let Some(mode) = d.get("windowCoveringMode").and_then(Json::as_u64) {
                p.insert(
                    meta.postfix("cover_mode", msg),
                    json!({
                        "reversed": mode & 1 != 0,
                        "calibration": mode & 2 != 0,
                        "maintenance": mode & 4 != 0,
                        "led": mode & 8 != 0,
                    }),
                );
            }
            Some(p)
        }),
    )
}

fn position(v: f64, invert: bool) -> Json {
    crate::devices::number_json(if invert { v } else { 100.0 - v })
}

/// `tz.cover_state`: open / close / stop (also on / off).
pub fn tz_cover_state() -> ToZigbee {
    use closures_window_covering::{DownClose, Stop, UpOpen};
    ToZigbee {
        keys: vec!["state".into()],
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            // `getFromLookup(value, {open: "upOpen", close: "downClose", stop: "stop", on:
            // "upOpen", off: "downClose"})`
            let s = assert_string(value, Some(key))?.to_lowercase();
            let command = match s.as_str() {
                "open" | "on" => cluster_command(UpOpen),
                "close" | "off" => cluster_command(DownClose),
                "stop" => cluster_command(Stop),
                _ => return Err(lookup_error(&s, &["open", "close", "stop", "on", "off"])),
            };
            Ok(SetResult {
                actions: vec![command],
                state: Payload::new(),
            })
        }))),
        ..Default::default()
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the uint8 percentage parameter, saturating like the ZCL encoder"
)]
fn position_set(cm: CoverMeta, key: &str, value: &Json, meta: &Meta) -> Result<SetResult> {
    let v = assert_number(value, Some(key))?;
    let is_position = key == "position";
    let position = if inverted(cm, meta) { v } else { 100.0 - v };
    let percentage = position as u8;
    let command = if is_position {
        cluster_command(closures_window_covering::GoToLiftPercentage {
            percentageliftvalue: percentage,
        })
    } else {
        cluster_command(closures_window_covering::GoToTiltPercentage {
            percentagetiltvalue: percentage,
        })
    };
    let disable_report = cm.disable_report != option(meta, "cover_position_tilt_disable_report");
    Ok(SetResult {
        actions: vec![command],
        state: if disable_report {
            Payload::new()
        } else {
            Payload::from_iter([(key.to_string(), value.clone())])
        },
    })
}

/// `tz.cover_position_tilt`
pub fn tz_cover_position_tilt(cm: CoverMeta) -> ToZigbee {
    ToZigbee {
        keys: vec!["position".into(), "tilt".into()],
        options: vec![
            presets::invert_cover(),
            presets::cover_position_tilt_disable_report(),
        ],
        set: Some(SetImpl::Native(Arc::new(move |key, value, set| {
            position_set(cm, key, value, &set.meta)
        }))),
        get: Some(GetImpl::Native(Arc::new(|key, _| {
            let attribute = if key == "position" {
                "currentPositionLiftPercentage"
            } else {
                "currentPositionTiltPercentage"
            };
            Ok(vec![read("closuresWindowCovering", &[attribute])])
        }))),
        ..Default::default()
    }
}

/// `tz.cover_mode`: the `windowCoveringMode` bits.
pub fn tz_cover_mode() -> ToZigbee {
    ToZigbee {
        keys: vec!["cover_mode".into()],
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            if !value.is_object() {
                anyhow::bail!("'{key}' is not an object, got {value}");
            }
            let bit = |k: &str, n: u8| u8::from(value.get(k).is_some_and(js::truthy)) << n;
            let mode =
                bit("reversed", 0) | bit("calibration", 1) | bit("maintenance", 2) | bit("led", 3);
            Ok(SetResult {
                actions: vec![Action::Zcl(ZclAction::write(
                    "closuresWindowCovering",
                    vec![("windowCoveringMode".into(), None, json!(mode))],
                ))],
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![read(
                "closuresWindowCovering",
                &["windowCoveringMode"],
            )])
        }))),
        ..Default::default()
    }
}

/// `m.windowCovering()` arguments.
#[derive(Clone, Debug, Default)]
pub struct WindowCoveringArgs {
    /// "lift" / "tilt"
    pub controls: Vec<String>,
    /// `stateSource: "tilt"`
    pub state_from_tilt: bool,
    pub configure_reporting: bool,
    pub cover_inverted: bool,
    pub cover_mode: bool,
    pub endpoint_names: Option<Vec<String>>,
}

/// `m.windowCovering()`
pub fn window_covering(args: &WindowCoveringArgs) -> Extend {
    let lift = args.controls.iter().any(|c| c == "lift");
    let tilt = args.controls.iter().any(|c| c == "tilt");
    let cm = CoverMeta {
        inverted: args.cover_inverted,
        state_from_tilt: args.state_from_tilt,
        disable_report: false,
    };
    let mut cover = Expose::cover();
    if lift {
        cover = cover.with_cover_feature("position");
    }
    if tilt {
        cover = cover.with_cover_feature("tilt");
    }
    let mut exposes = vec![cover];
    let mut state = tz_cover_state();
    state.endpoints.clone_from(&args.endpoint_names);
    let mut to_zigbee = vec![state, tz_cover_position_tilt(cm)];
    let mut configure = vec![];
    if args.configure_reporting {
        let reporting = ReportingConfig {
            min: 1,
            max: 65000,
            change: 1.0,
        };
        for (on, attribute) in [
            (lift, "currentPositionLiftPercentage"),
            (tilt, "currentPositionTiltPercentage"),
        ] {
            if on {
                configure.push(Action::ForEachEndpoint {
                    endpoints: EndpointSelector::InputCluster("closuresWindowCovering".into()),
                    actions: setup_reporting("closuresWindowCovering", attribute, reporting, true),
                });
            }
        }
    }
    if args.cover_mode {
        to_zigbee.push(tz_cover_mode());
        exposes.push(presets::cover_mode());
    }
    if let Some(names) = &args.endpoint_names {
        exposes = exposes
            .into_iter()
            .flat_map(|e| expose_endpoints(e, Some(names)))
            .collect();
    }
    Extend {
        exposes,
        from_zigbee: vec![fz_cover_position_tilt(cm)],
        to_zigbee,
        configure,
        flags: crate::devices::DefinitionFlags {
            supports_enhanced_hue: false,
            cover_inverted: args.cover_inverted,
        },
        ..Default::default()
    }
}
