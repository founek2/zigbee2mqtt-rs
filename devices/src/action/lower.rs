//! Derived actions and the core actions they stand for (step 11.4). Definitions keep the
//! derived variants as data (inspectable, comparable in tests); the executor implements only
//! the core set and runs a derived action as [`Action::lower`] gives it.

use super::then::computed;
use super::{Action, ContinuationCx};

impl Action {
    /// The core actions a derived action stands for; `None` for an action of the core set.
    #[must_use]
    pub fn lower(&self) -> Option<Action> {
        match self {
            // herdsman `try { .. } catch { }`
            Action::Optional(action) => Some(Action::Try {
                actions: vec![(**action).clone()],
                fallback: vec![],
            }),
            Action::IfDevice {
                condition,
                actions,
                otherwise,
            } => {
                let condition = condition.clone();
                Some(choose(actions, otherwise, move |cx| {
                    condition.matches(cx.meta.device)
                }))
            }
            Action::IfFirmware {
                version,
                higher,
                model_id,
                actions,
                otherwise,
            } => {
                let (version, higher, model_id) = (version.clone(), *higher, model_id.clone());
                Some(choose(actions, otherwise, move |cx| {
                    let device = cx.meta.device;
                    device.firmware_supports(&version, higher, model_id.as_deref())
                }))
            }
            _ => None,
        }
    }
}

/// `actions` when `test` holds for the device (a group's member) when they run, else
/// `otherwise`.
fn choose(
    actions: &[Action],
    otherwise: &[Action],
    test: impl Fn(&ContinuationCx) -> bool + Send + Sync + 'static,
) -> Action {
    let (actions, otherwise) = (actions.to_vec(), otherwise.to_vec());
    computed(move |cx| {
        if test(cx) {
            actions.clone()
        } else {
            otherwise.clone()
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ZclAction;

    #[test]
    fn optional_is_a_try_without_fallback() {
        let read = Action::Zcl(ZclAction::read("genBasic", ["swBuildId"]));
        assert_eq!(
            Action::Optional(Box::new(read.clone())).lower(),
            Some(Action::Try {
                actions: vec![read.clone()],
                fallback: vec![],
            })
        );
        assert_eq!(read.lower(), None, "core");
    }
}
