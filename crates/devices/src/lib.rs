//! Device support of zigbee2mqtt-rs: zigbee-herdsman-converters ported to Rust building blocks
//! and Rhai scripts.
//!
//! <div class="warning">
//!
//! This crate is internal to [zigbee2mqtt-rs](https://github.com/founek2/zigbee2mqtt-rs) and
//! is published only as a part of it. Its API can have breaking changes in any release, and its
//! versions don't follow semantic versioning. Don't depend on it directly.
//!
//! </div>
//!
//! # Role in zigbee2mqtt-rs
//!
//! zigbee2mqtt-rs is built in layers, each a crate that depends only on the ones before it:
//! `protocol` → `model` → `adapter` → `devices` → `zigbee` → `app` → `api` → `transport`.
//!
//! A device definition says which devices it supports (model IDs, fingerprints), what they
//! expose and how their messages convert to and from zigbee2mqtt's payloads. The building blocks
//! (exposes, converters, extends, vendor code) are native Rust. The definitions are Rhai scripts
//! in `definitions/<brand>/`, bundled into the binary, which compose those blocks and can add
//! converters of their own as Rhai closures. A script is evaluated once into a native
//! [`Definition`]; only its own closures are interpreted afterwards.
//!
//! * [`Registry`]: finds the definition of a device. At startup it builds only an index (model
//!   IDs, fingerprints, white labels), and compiles a script the first time a paired device
//!   needs it. It also holds the user's own definitions (`external_converters`), which can be
//!   saved and removed while the program runs.
//! * Converters are functions from a message to a payload and [`Action`]s: data that describes
//!   Zigbee work (requests, reads, timers, retries). The Zigbee core (the `zigbee` crate)
//!   executes them; this crate does no I/O.
//! * [`generate`]: a definition generated from a device's clusters, for devices nothing supports
//!   (zigbee-herdsman-converters' `generateDefinition`).
//! * [`validate`]: checks definition scripts without starting the server
//!   (`zigbee2mqtt-rs validate`).
//!
//! How to write a definition: <https://founek2.github.io/zigbee2mqtt-rs/device-support/support-new-devices>.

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
mod reporting;
mod script;
pub(crate) mod semver;
mod store;
pub(crate) mod utils;
pub mod validate;
mod vendors;

pub use action::{
    Action, Answer, BrightnessMove, ClusterSide, CommandKey, CommandPayload, Continuation,
    ContinuationCx, ContinuationFn, DeviceCondition, DeviceField, EndpointSelector, GroupRead,
    LogLevel, ReadFailure, ReadThen, ReportingItem, Restore, RetryOptions, SceneChange, SceneState,
    StructuredRecord, ZclAction, ZclCommand, ZclOptions, encode_response, ias_enrolled,
};
pub use definition::{
    Definition, DefinitionBody, DefinitionPayload, Fingerprint, FingerprintEndpoint, IeeePattern,
    OtaExtraMetas, Source, WhiteLabel,
};
pub use payload::{Fields, PayloadExt};
pub use protocol::zcl::{CustomAttribute, CustomCluster};

pub use converter_model::{
    CachedRead, CachedReads, ConvertTarget, CustomReadResponse, DefinitionFlag, DefinitionFlags,
    DeviceEvent, DynamicExposes, EndpointNames, EndpointsFn, EventHook, Extend, FixedRead,
    FixedReads, FixedValue, FromZigbee, FzImpl, GetImpl, GroupMemberMeta, GroupMeta, MessageType,
    Meta, NativeEndpoints, NativeExposes, NativeFz, NativeGet, NativeSet, OptionsChange, Payload,
    Poll, REPORT, RespondImpl, Responder, Routed, ScriptClosure, ScriptEnv, ScriptFn, SetImpl,
    SetMeta, SetResult, ToZigbee, ZclMessage, command_types,
};
pub use number::{number_json, precision_round};
pub use registry::{ConvertError, ExternalError, ExternalFile, Location, Registry, Verb};
#[cfg(test)]
pub use registry::{bundled, rhai_files};
pub use store::{DeviceStore, PanelStatus, StoreScope, TransactionKey};
pub use vendors::tuya;

/// The crate's definitions folder (`<brand>/<device>.rhai`), which the build script bundles.
#[cfg(any(test, feature = "test-support"))]
pub const DEFINITIONS_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/definitions");

#[cfg(test)]
mod tests;

zigbee2mqtt_rs_derive::log_modules!();
