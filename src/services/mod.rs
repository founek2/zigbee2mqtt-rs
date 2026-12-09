//! zigbee2mqtt extensions built on top of the application: Home Assistant discovery
//! (availability and OTA updates are in [`crate::app`]).
//!
//! Each one is started by [`crate::app::Extensions`]: it reacts to [`crate::app::Event`]s and
//! sees the application only through its [`crate::app::ExtensionCx`].

pub mod homeassistant;
