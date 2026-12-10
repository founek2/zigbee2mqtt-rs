//! Derived actions and the core actions they stand for (step 11.4). Definitions keep the
//! derived variants as data (inspectable, comparable in tests); the executor implements only
//! the core set and runs a derived action as [`Action::lower`] gives it.

use super::Action;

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
            _ => None,
        }
    }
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
