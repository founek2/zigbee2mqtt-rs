//! `zcl::read_then`: herdsman's `const values = await entity.read(..)` inside a converter, and
//! the rest of the converter as a closure; `zcl::computed`: steps built when they run.

use rhai::{FnPtr, FuncRegistration, Map, Module};

use crate::script::RhaiResult;
use crate::script::call::closure_of;
use crate::script::convert::err;
use crate::{Action, Payload, ReadThen, SetResult, ZclAction, ZclOptions};

/// `zcl::read_then(zcl::read(..), |values, meta| .., #{ on_failure, group })`: the closure gets
/// the values read and returns like a `/set` converter (`#{ actions, state }`, actions or
/// `()`). `on_failure: "continue"` runs it without values when the read fails (herdsman
/// `try { await read } catch { }`), the error in `meta.error`; `group: "member"` reads a group's member (herdsman
/// `getEntityOrFirstGroupMember`) instead of the group, which answers nothing.
fn read_then(read: Action, then: FnPtr, opts: &Map) -> RhaiResult<Action> {
    let (read, options) = match read {
        Action::Zcl(read @ ZclAction::Read { .. }) => (read, ZclOptions::default()),
        Action::WithOptions { options, action } if matches!(*action, ZclAction::Read { .. }) => {
            (*action, options)
        }
        _ => return err("read_then: the first argument must be zcl::read(..)"),
    };
    let closure = closure_of(then)?;
    let mut r = ReadThen::with_cx(Some(read), move |cx| {
        closure.call_then(cx.values, cx.meta, cx.error)
    })
    .options(options);
    match opts.get("on_failure").map(ToString::to_string).as_deref() {
        None | Some("fail") => {}
        Some("continue") => r = r.optional(),
        Some(other) => {
            return err(format!(
                "read_then: on_failure '{other}', use fail or continue"
            ));
        }
    }
    match opts.get("group").map(ToString::to_string).as_deref() {
        None | Some("multicast") => {}
        Some("member") => r = r.from_member(),
        Some(other) => {
            return err(format!(
                "read_then: group '{other}', use multicast or member"
            ));
        }
    }
    Ok(r.into())
}

/// `zcl::computed(|meta| [..])`: the closure runs when the step does (a configure step that
/// writes `Date.now()`, a value of the state at that moment) and returns the steps to run. Its
/// `meta.coordinator` is the coordinator's IEEE address (herdsman
/// `coordinatorEndpoint.deviceIeeeAddress`).
fn computed(f: FnPtr) -> RhaiResult<Action> {
    let closure = closure_of(f)?;
    Ok(ReadThen::with_cx(None, move |cx| {
        Ok(SetResult {
            actions: closure.call_computed(cx.meta, cx.coordinator)?,
            state: Payload::new(),
        })
    })
    .into())
}

pub(super) fn register(m: &mut Module) {
    FuncRegistration::new("computed").set_into_module(m, computed);
    FuncRegistration::new("read_then").set_into_module(m, |read: Action, then: FnPtr| {
        read_then(read, then, &Map::new())
    });
    FuncRegistration::new("read_then").set_into_module(m, |read: Action, then: FnPtr, o: Map| {
        read_then(read, then, &o)
    });
}
