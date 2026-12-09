//! zigbee2mqtt extensions built on top of the application: Home Assistant discovery and OTA
//! updates (availability is in [`crate::app::availability`]).
//!
//! Each one is started by [`crate::app::Extensions`]: it reacts to [`crate::app::Event`]s and
//! sees the application only through its [`crate::app::ExtensionCx`].

pub mod homeassistant;
pub mod ota;
