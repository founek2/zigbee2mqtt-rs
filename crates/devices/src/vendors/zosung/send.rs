//! `tzZosung`: sending an IR code and learning one.

use std::sync::Arc;

use anyhow::Result;
use serde_json::{Value as Json, json};

use super::{Message, MessageData, PendingSend, Turn, message, study, transfer, with_endpoint};
use crate::{Action, ConvertTarget, SetImpl, SetMeta, SetResult, ToZigbee};

/// How often a `/set` looks whether its turn has come or its code was sent.
const POLL_MS: u64 = 50;
/// The time the device has to fetch a code.
const TIMEOUT_MS: u64 = 8000;
/// The longest wait for the requests before it; herdsman waits without end.
const QUEUE_MS: u64 = 3_600_000;
/// What a group's `/set` keeps its state under, next to the endpoints of the member device it is
/// converted for: the devices answer from their endpoints, never from 0, so it isn't completed,
/// as in herdsman.
const GROUP: u8 = 0;

fn converter(keys: &[&str], set: fn(&Json, &SetMeta) -> Result<SetResult>) -> ToZigbee {
    ToZigbee {
        keys: keys.iter().map(|k| (*k).into()).collect(),
        set: Some(SetImpl::Native(Arc::new(move |_, value, meta| {
            set(value, meta)
        }))),
        ..Default::default()
    }
}

/// `tzZosung.zosung_ir_code_to_send`
pub fn tz_ir_code_to_send() -> ToZigbee {
    converter(&["ir_code_to_send", "ir_emitter"], ir_code_to_send)
}

/// `tzZosung.zosung_learn_ir_code`
pub fn tz_learn_ir_code() -> ToZigbee {
    converter(&["learn_ir_code"], learn_ir_code)
}

/// The endpoint the request goes to, `None` for a group.
fn endpoint(set: &SetMeta) -> Option<u8> {
    match set.target {
        ConvertTarget::Endpoint(_) => Some(set.endpoint_id()),
        ConvertTarget::Group(_) => None,
    }
}

/// `actions` when the IR queue is free.
fn queued(set: &SetMeta, actions: impl IntoIterator<Item = Action>) -> SetResult {
    let turn = Turn::take(set.meta.store);
    let next = turn.clone();
    let wait = Action::for_device(move |_, store, _| {
        fail_unless(next.is_next(store), "The IR queue is busy")
    });
    // kept until the actions before it are done, or one failed
    let done = Action::for_device(move |_, store, _| {
        turn.give_up(store);
        vec![]
    });
    let mut all = vec![poll(QUEUE_MS, wait)];
    all.extend(actions);
    all.push(done);
    SetResult {
        actions: all,
        ..Default::default()
    }
}

/// `condition` again until it doesn't fail, for at most `ms`.
fn poll(ms: u64, condition: Action) -> Action {
    Action::retry(
        u32::try_from(ms / POLL_MS + 1).unwrap_or(u32::MAX),
        POLL_MS,
        vec![condition],
    )
}

fn fail_unless(done: bool, error: &str) -> Vec<Action> {
    if done {
        vec![]
    } else {
        vec![Action::Fail(error.into())]
    }
}

fn learn_ir_code(value: &Json, set: &SetMeta) -> Result<SetResult> {
    let stop = value == "OFF" || *value == false;
    Ok(queued(set, [study(endpoint(set), stop).into()]))
}

/// Announces the code and waits until the device has fetched it (Code04, see [`transfer`]), so the
/// next one can't replace it.
fn ir_code_to_send(value: &Json, set: &SetMeta) -> Result<SetResult> {
    let message: Vec<u16> = message::normalize(value)?.encode_utf16().collect();
    let endpoint = endpoint(set);
    let pending = Arc::new(PendingSend::default());
    Ok(queued(
        set,
        [
            Action::Try {
                actions: vec![
                    start(endpoint, message, pending.clone()),
                    wait_for_end(pending.clone()),
                    result(pending.clone()),
                ],
                fallback: vec![finish(endpoint, pending.clone()), Action::rethrow()],
            },
            finish(endpoint, pending),
        ],
    ))
}

/// The announcement of `message` under the next sequence number; its failure ends the wait.
fn start(endpoint: Option<u8>, message: Vec<u16>, pending: Arc<PendingSend>) -> Action {
    Action::for_device(move |dev, store, _| {
        // ZG-IR01 asks for all chunks with sequence number 0
        let zero_seq = endpoint.is_some() && dev.model_id.as_deref() == Some("ZG-IR01");
        let seq = with_endpoint(store, dev.ieee_addr, endpoint.unwrap_or(GROUP), |s| {
            let seq = match s.seq {
                Some(last) if !zero_seq => last.wrapping_add(1),
                _ => 0,
            };
            s.seq = Some(seq);
            s.message = Some(Message {
                seq,
                data: MessageData::Sending(message.clone()),
            });
            s.pending = Some(pending.clone());
            seq
        });
        pending.announce(json!({
            "seq": seq,
            "length": message.len(),
            "unk1": 0,
            "unk2": 0xe004,
            "unk3": 1,
            "cmd": 2,
            "unk4": 0,
        }));
        // the timeout runs while it is sent
        vec![Action::Delayed {
            ms: 0,
            action: Box::new(transfer::announce(endpoint, pending.clone())),
        }]
    })
}

/// Waits for the end of the transfer, for at most 8 s.
fn wait_for_end(pending: Arc<PendingSend>) -> Action {
    poll(
        TIMEOUT_MS,
        Action::for_device(move |_, _, _| {
            fail_unless(pending.result().is_some(), "IR transmission timed out")
        }),
    )
}

/// Fails with the transfer's error, if it ended with one.
fn result(pending: Arc<PendingSend>) -> Action {
    Action::for_device(move |_, _, _| match pending.result() {
        Some(Err(e)) => vec![Action::Fail(e)],
        _ => vec![],
    })
}

/// herdsman's `finally`: the code isn't announced again.
fn finish(endpoint: Option<u8>, pending: Arc<PendingSend>) -> Action {
    Action::for_device(move |dev, store, _| {
        pending.settle(Err("The IR transmission has ended".into()));
        with_endpoint(store, dev.ieee_addr, endpoint.unwrap_or(GROUP), |s| {
            s.pending = None;
        });
        vec![]
    })
}
