//! Device definitions.
//!
//! Building blocks (exposes, converters, extends, ZCL actions) are native Rust. Device
//! definitions are Rhai scripts in the `devices/` directory which compose those blocks and
//! can add their own converters as Rhai closures. A script is evaluated once at load time
//! into a native [`Definition`]; only script converters are interpreted afterwards.

mod action;
mod converter_model;
mod converters;
mod definition;
mod docs;
pub mod exposes;
mod extends;
pub mod generate;
mod light;
mod number;
mod payload;
pub mod print;
mod registry;
mod script;
pub(crate) mod semver;
mod store;
pub(crate) mod utils;
pub mod validate;
mod vendors;

pub use action::{
    Action, Answer, BrightnessMove, ClusterSide, CommandKey, CommandPayload, Continuation,
    ContinuationCx, ContinuationFn, DeviceCondition, DeviceField, EndpointSelector, GroupRead,
    ReadFailure, ReadThen, Restore, SceneChange, SceneState, ZclAction, ZclCommand, ZclOptions,
};
pub use definition::{
    Definition, DefinitionBody, DefinitionPayload, Fingerprint, FingerprintEndpoint, IeeePattern,
    OtaExtraMetas, Source, WhiteLabel,
};
pub use payload::{Fields, PayloadExt};
pub use protocol::zcl::{CustomAttribute, CustomCluster};

pub use converter_model::{
    ConvertTarget, DefinitionFlag, DefinitionFlags, DeviceEvent, DynamicExposes, EndpointNames,
    EndpointsFn, EventHook, Extend, FromZigbee, FzImpl, GetImpl, GroupMemberMeta, GroupMeta,
    MessageType, Meta, NativeEndpoints, NativeExposes, NativeFz, NativeGet, NativeSet, Payload,
    Poll, REPORT, RespondImpl, Responder, Routed, ScriptClosure, ScriptEnv, ScriptFn, SetImpl,
    SetMeta, SetResult, TimeResponse, ToZigbee, ZclMessage, command_types,
};
pub use number::{number_json, precision_round};
pub use registry::{ConvertError, Location, Registry, Verb};
#[cfg(test)]
pub use registry::{bundled, rhai_files};
pub use store::{DeviceStore, PanelStatus, TransactionKey};
pub use vendors::tuya;

#[cfg(test)]
mod tests;
