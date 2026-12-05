//! Scene actions: the stored scenes of herdsman-converters' `scene_*` converters
//! (`saveSceneState` / `deleteSceneState` on the endpoint, or on every member of a group).

use crate::database::SceneKey;
use crate::devices::Payload;

/// A change of the scenes stored with an endpoint ([`super::Action::Scene`]).
#[derive(Debug, Clone, PartialEq)]
pub enum SceneChange {
    /// `saveSceneState(entity, sceneID, groupID, state, name)`
    Save {
        key: SceneKey,
        name: Option<String>,
        state: SceneState,
    },
    /// `deleteSceneState(entity, sceneID, groupID)`; `None`: every scene
    Delete(Option<SceneKey>),
    /// `scene_rename`: a new name for the scene where it is stored (its state is kept)
    Rename { key: SceneKey, name: Option<String> },
}

/// The state a saved scene restores.
#[derive(Debug, Clone, PartialEq)]
pub enum SceneState {
    /// this state (`scene_add`)
    Given(Payload),
    /// the current state of the device, or of each member of a group (`scene_store` with
    /// `meta.state` / `meta.membersState`)
    Current,
}
