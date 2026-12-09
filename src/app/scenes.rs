//! zigbee2mqtt `result.membersState` of a group scene command.

use super::App;
use crate::devices::Payload;
use protocol::types::Ieee;

impl App {
    /// zigbee2mqtt `result.membersState`: the members' optimistic states, when the group is
    /// optimistic.
    pub(super) fn publish_members_state(&self, id: u16, states: &[(Ieee, Payload)]) {
        if !self.group_settings(id).optimistic() {
            return;
        }
        for (ieee, state) in states.iter().filter(|(_, s)| !s.is_empty()) {
            self.publish_state(*ieee, state.clone());
        }
    }
}
