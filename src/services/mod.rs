//! zigbee2mqtt extensions built on top of the application: availability, Home Assistant
//! discovery and OTA updates.
//!
//! Each one is started by [`crate::app::Extensions`]: it reacts to [`crate::app::Event`]s and
//! sees the application only through its [`crate::app::ExtensionCx`].

pub mod availability;
pub mod homeassistant;
pub mod ota;
