//! The rules of zigbee2mqtt's settings migration (`transferValue`, `changeValue`, `addValue`,
//! `removeValue`, the special handlers) and what runs a step of them in zigbee2mqtt's order:
//! transfers, changes, additions, removals, then the special handlers.

use std::path::Path;

use serde_yaml::Value;

use super::{KeyPath, get, remove, set};
use crate::config::ConfigResult;

/// When a rule adds its note (zigbee2mqtt's `noteIf`).
#[derive(Clone, Copy)]
pub(super) enum NoteIfWas {
    /// `noteIfWasTrue`
    True,
    /// `noteIfWasDefined` (neither missing nor `null`)
    Defined,
    /// `noteIfWasNonEmptyArray`
    NonEmptyArray,
}

impl NoteIfWas {
    fn holds(self, previous: Option<&Value>) -> bool {
        match self {
            Self::True => previous == Some(&Value::Bool(true)),
            Self::Defined => previous.is_some_and(|v| !v.is_null()),
            Self::NonEmptyArray => previous
                .and_then(Value::as_sequence)
                .is_some_and(|s| !s.is_empty()),
        }
    }
}

/// zigbee2mqtt `transferValue`: moves a value to a new path unless one is there (an array is
/// joined with the one there); the old path is removed either way.
pub(super) struct Transfer {
    pub(super) path: KeyPath,
    pub(super) new_path: KeyPath,
    pub(super) note: &'static str,
}

/// zigbee2mqtt `changeValue`: a new value, when the previous one is one of `previous`.
pub(super) struct Change {
    pub(super) path: KeyPath,
    pub(super) note: String,
    pub(super) previous: Option<Value>,
    pub(super) value: Value,
}

/// zigbee2mqtt `addValue`.
pub(super) struct Addition {
    pub(super) path: KeyPath,
    pub(super) note: String,
    pub(super) value: Value,
}

/// zigbee2mqtt `removeValue`.
pub(super) struct Removal {
    pub(super) path: KeyPath,
    pub(super) note: &'static str,
    pub(super) note_if: NoteIfWas,
}

/// A special handler: whether it changed something (its note is always added then).
pub(super) type Handler = fn(&mut Value, &Path, &mut Vec<String>) -> ConfigResult<bool>;

#[derive(Default)]
pub(super) struct Step {
    pub(super) transfers: Vec<Transfer>,
    pub(super) changes: Vec<Change>,
    pub(super) additions: Vec<Addition>,
    pub(super) removals: Vec<Removal>,
    pub(super) specials: Vec<(String, Handler)>,
}

impl Step {
    /// Runs the step on `raw`; its notes, in zigbee2mqtt's order and without repeats.
    pub(super) fn run(
        self,
        raw: &mut Value,
        data_dir: &Path,
        errors: &mut Vec<String>,
    ) -> ConfigResult<Vec<String>> {
        let mut notes: Vec<String> = vec![];
        let mut note = |text: String| {
            if !notes.contains(&text) {
                notes.push(text);
            }
        };
        for t in self.transfers {
            let previous = get(raw, &t.path).cloned();
            let dest = get(raw, &t.new_path).cloned();
            let Some(previous) = previous else { continue };
            let defined = !previous.is_null();
            let moved = defined && dest.as_ref().is_none_or(|d| d.is_null() || d.is_sequence());
            if defined {
                remove(raw, &t.path);
            }
            if moved {
                let value = match (&previous, dest) {
                    (Value::Sequence(p), Some(Value::Sequence(d))) => {
                        Value::Sequence(p.iter().chain(&d).cloned().collect())
                    }
                    _ => previous.clone(),
                };
                set(raw, &t.new_path, value, true);
            }
            if NoteIfWas::Defined.holds(Some(&previous)) {
                let kind = if moved { "TRANSFER" } else { "REMOVAL" };
                note(format!("[{kind}] {}", t.note));
            }
        }
        for c in self.changes {
            let Some(previous) = get(raw, &c.path).cloned() else {
                continue;
            };
            let allowed = c.previous.as_ref().is_none_or(|p| *p == previous);
            if previous != c.value && allowed {
                set(raw, &c.path, c.value, false);
                note(format!("[CHANGE] {}", c.note));
            }
        }
        for a in self.additions {
            set(raw, &a.path, a.value, true);
            note(format!("[ADDITION] {}", a.note));
        }
        for r in self.removals {
            let Some(previous) = get(raw, &r.path).cloned() else {
                continue;
            };
            if !previous.is_null() {
                remove(raw, &r.path);
            }
            if r.note_if.holds(Some(&previous)) {
                note(format!("[REMOVAL] {}", r.note));
            }
        }
        for (text, handler) in self.specials {
            if handler(raw, data_dir, errors)? {
                note(format!("[SPECIAL] {text}"));
            }
        }
        Ok(notes)
    }
}
