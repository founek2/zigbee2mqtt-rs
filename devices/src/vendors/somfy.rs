//! Somfy (devices/somfy.ts): `glydeaWindowCovering`, the Glydea curtain motor's
//! `m.windowCovering({controls: ["lift"]})` with converters that drop its spurious position 0.
//!
//! When a movement stops, the motor may report `currentPositionLiftPercentage` 0 although it
//! isn't there. The converters remember per endpoint what the last `/set` asked for (herdsman's
//! `globalStore` `glydea_position_state`) and whether the movement stopped
//! (`windowCoveringType`): a raw 0 after `stop`, or one that isn't the requested position, is
//! dropped.

use std::collections::HashMap;

use anyhow::Result;
use protocol::types::Ieee;
use serde_json::Value as Json;

use crate::extends::{
    CoverMeta, WindowCoveringArgs, cover_position_set, cover_position_tilt, cover_state_set,
    fz_cover_position_tilt, tz_cover_position_tilt, tz_cover_state, window_covering,
};
use crate::utils::{assert_number, assert_string};
use crate::{
    Action, ConvertTarget, DeviceStore, Extend, Fields, FromZigbee, MessageType, Meta, Payload,
    SetMeta, SetResult, ToZigbee, ZclMessage,
};

const KEY: &str = "glydea_position_state";

/// What the last `/set` asked for, in zigbee2mqtt's coordinates (`invert_cover` applied).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Target {
    Stop,
    Position(f64),
}

#[derive(Debug, Default)]
struct GlydeaState {
    stopped: bool,
    target: Option<Target>,
}

/// The state of each endpoint of a device.
type States = HashMap<u8, GlydeaState>;

fn with_state<R>(
    store: &DeviceStore,
    ieee: Ieee,
    endpoint: u8,
    f: impl FnOnce(&mut GlydeaState) -> R,
) -> R {
    store.with(ieee, KEY, |states: &mut States| {
        f(states.entry(endpoint).or_default())
    })
}

/// `glydeaWindowCovering`
pub fn glydea_window_covering() -> Extend {
    let cm = CoverMeta::default();
    Extend {
        from_zigbee: vec![fz_glydea_position(cm)],
        to_zigbee: vec![tz_glydea_cover_state(), tz_glydea_cover_position_tilt(cm)],
        ..window_covering(&WindowCoveringArgs {
            controls: vec!["lift".into()],
            ..Default::default()
        })
    }
}

/// `fzLocal.glydeaPosition`: `fz.cover_position_tilt`, without the spurious raw 0.
fn fz_glydea_position(cm: CoverMeta) -> FromZigbee {
    fz_cover_position_tilt(cm).with_convert(move |msg, meta| glydea_position(cm, msg, meta))
}

fn glydea_position(cm: CoverMeta, msg: &ZclMessage, meta: &Meta) -> Option<Payload> {
    let converted = cover_position_tilt(cm, msg, meta);
    // an explicit read is authoritative
    if msg.msg_type == MessageType::ReadResponse {
        return converted;
    }
    let position = converted.as_ref().and_then(|p| p.get_f64("position"));
    let spurious = with_state(meta.store, meta.device.ieee_addr, msg.endpoint, |state| {
        if let Some(covering_type) = msg.data.get("windowCoveringType") {
            if covering_type.as_f64() == Some(0.0) {
                state.stopped = true;
            } else {
                // a movement after a stop that no `/set` asked for: started on the device
                if state.stopped {
                    state.target = None;
                }
                state.stopped = false;
            }
        }
        if msg.data.get_f64("currentPositionLiftPercentage") != Some(0.0) {
            return false;
        }
        // without a request, a raw 0 can't be told from a real one
        match state.target.take() {
            None => false,
            Some(Target::Stop) => true,
            Some(Target::Position(t)) => position != Some(t),
        }
    });
    if spurious {
        Some(Payload::new())
    } else {
        converted
    }
}

/// The endpoints a request goes to (herdsman `getGlydeaEndpoints`: the endpoint, or a group's
/// members).
fn endpoints(set: &SetMeta) -> Vec<(Ieee, u8)> {
    match set.target {
        ConvertTarget::Group(group) => group
            .members
            .iter()
            .map(|m| (m.device.ieee_addr, m.endpoint))
            .collect(),
        ConvertTarget::Endpoint(_) => vec![(set.meta.device.ieee_addr, set.endpoint_id())],
    }
}

/// `setGlydeaTarget`
fn set_target(set: &SetMeta, target: Target) {
    for (ieee, endpoint) in endpoints(set) {
        with_state(set.meta.store, ieee, endpoint, |state| {
            state.target = Some(target);
            state.stopped = false;
        });
    }
}

/// `clearGlydeaTarget`
fn clear_target(store: &DeviceStore, endpoints: &[(Ieee, u8)]) {
    for &(ieee, endpoint) in endpoints {
        with_state(store, ieee, endpoint, |state| state.target = None);
    }
}

/// herdsman's `try { return await convertSet(..) } catch (error) { clearGlydeaTarget(entity);
/// throw error; }`: the target is forgotten when the converter or its request fails.
fn tracked(set: &SetMeta, result: Result<SetResult>) -> Result<SetResult> {
    let endpoints = endpoints(set);
    let mut result = result.inspect_err(|_| clear_target(set.meta.store, &endpoints))?;
    let clear = Action::for_device(move |_, store, _| {
        clear_target(store, &endpoints);
        vec![]
    });
    result.actions = vec![Action::Try {
        actions: result.actions,
        fallback: vec![clear, Action::rethrow()],
    }];
    Ok(result)
}

/// `tzLocal.glydeaCoverState`: `tz.cover_state`, remembering open (100), close (0) or stop.
fn tz_glydea_cover_state() -> ToZigbee {
    tz_cover_state().on_set(|key, value, set| {
        let target = match assert_string(value, Some(key))?.to_lowercase().as_str() {
            "open" | "on" => Target::Position(100.0),
            "close" | "off" => Target::Position(0.0),
            "stop" => Target::Stop,
            _ => return cover_state_set(key, value),
        };
        set_target(set, target);
        tracked(set, cover_state_set(key, value))
    })
}

/// `tzLocal.glydeaCoverPositionTilt`: `tz.cover_position_tilt`, remembering the position.
fn tz_glydea_cover_position_tilt(cm: CoverMeta) -> ToZigbee {
    tz_cover_position_tilt(cm).on_set(move |key, value: &Json, set| {
        if key != "position" {
            return cover_position_set(cm, key, value, &set.meta);
        }
        set_target(set, Target::Position(assert_number(value, Some(key))?));
        tracked(set, cover_position_set(cm, key, value, &set.meta))
    })
}
