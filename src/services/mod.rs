//! zigbee2mqtt extensions built on top of the controller: availability, Home Assistant
//! discovery and OTA updates.
//!
//! Services react to [`crate::herdsman::ControllerEvent`]s and talk back to the devices through
//! the narrow [`DeviceIo`] trait instead of the concrete controller.

pub mod availability;
pub mod homeassistant;
pub mod ota;

use std::future::Future;
use std::sync::Arc;

use anyhow::Result;

use crate::config::DeviceSettings;
use crate::database::{DeviceRecord, SceneInfo};
use crate::devices::{Action, Definition, Payload};
use crate::herdsman::{Controller, GroupInfo};

/// What the services need from the controller.
pub trait DeviceIo: Clone + Send + Sync + 'static {
    fn device(&self, ieee: &str) -> Option<DeviceRecord>;
    fn devices(&self) -> Vec<DeviceRecord>;
    fn friendly_name(&self, ieee: &str) -> String;
    fn device_settings(&self, ieee: &str) -> DeviceSettings;
    fn definition_for(&self, dev: &DeviceRecord) -> Option<Arc<Definition>>;
    /// Configured groups with their members.
    fn groups(&self) -> Vec<GroupInfo>;
    /// The scenes of a group stored with its member endpoints.
    fn group_scenes(&self, id: u16) -> Vec<SceneInfo>;
    /// Cached state of a group.
    fn group_state(&self, id: u16) -> Payload;
    /// Merges `update` into the group state and publishes it.
    fn publish_group_state(&self, id: u16, update: Payload);
    /// Cached state of a device.
    fn state(&self, ieee: &str) -> Payload;
    /// Merges `update` into the device state and publishes it.
    fn publish_state(&self, ieee: &str, update: Payload);
    /// Changes the state of every device in place, without publishing it.
    fn edit_states(&self, f: impl FnMut(&mut Payload));
    /// Changes the state of one device in place, without publishing it.
    fn edit_state(&self, ieee: &str, f: impl FnOnce(&mut Payload));
    fn update_device<R>(&self, ieee: &str, f: impl FnOnce(&mut DeviceRecord) -> R) -> Option<R>;
    /// `convertGet` of the converter handling `key`.
    fn get_actions(&self, ieee: &str, key: &str) -> Result<Vec<Action>>;
    fn execute(&self, ieee: &str, action: &Action) -> impl Future<Output = Result<()>> + Send;
    /// A cluster specific server -> client command, see [`Controller::send_zcl_response`].
    fn send_zcl_response(
        &self,
        nwk: u16,
        endpoint: u8,
        cluster: u16,
        command: u8,
        tsn: Option<u8>,
        payload: Vec<u8>,
    ) -> impl Future<Output = Result<()>> + Send;
    fn send_default_response(
        &self,
        nwk: u16,
        endpoint: u8,
        cluster: u16,
        command: u8,
        tsn: u8,
    ) -> impl Future<Output = Result<()>> + Send;
    /// Runs the definition's configure steps again in the background (zigbee2mqtt
    /// `eventBus.emitReconfigure`).
    fn reconfigure(&self, ieee: &str);
}

impl DeviceIo for Arc<Controller> {
    fn device(&self, ieee: &str) -> Option<DeviceRecord> {
        Controller::device(self, ieee)
    }

    fn devices(&self) -> Vec<DeviceRecord> {
        Controller::devices(self)
    }

    fn friendly_name(&self, ieee: &str) -> String {
        Controller::friendly_name(self, ieee)
    }

    fn device_settings(&self, ieee: &str) -> DeviceSettings {
        Controller::device_settings(self, ieee)
    }

    fn definition_for(&self, dev: &DeviceRecord) -> Option<Arc<Definition>> {
        Controller::definition_for(self, dev)
    }

    fn groups(&self) -> Vec<GroupInfo> {
        Controller::groups(self)
    }

    fn group_scenes(&self, id: u16) -> Vec<SceneInfo> {
        Controller::group_scenes(self, id)
    }

    fn group_state(&self, id: u16) -> Payload {
        Controller::group_state(self, id)
    }

    fn publish_group_state(&self, id: u16, update: Payload) {
        Controller::publish_group_state(self, id, update);
    }

    fn state(&self, ieee: &str) -> Payload {
        Controller::state(self, ieee)
    }

    fn publish_state(&self, ieee: &str, update: Payload) {
        Controller::publish_state(self, ieee, update);
    }

    fn edit_states(&self, f: impl FnMut(&mut Payload)) {
        Controller::edit_states(self, f);
    }

    fn edit_state(&self, ieee: &str, f: impl FnOnce(&mut Payload)) {
        Controller::edit_state(self, ieee, f);
    }

    fn update_device<R>(&self, ieee: &str, f: impl FnOnce(&mut DeviceRecord) -> R) -> Option<R> {
        Controller::update_device(self, ieee, f)
    }

    fn get_actions(&self, ieee: &str, key: &str) -> Result<Vec<Action>> {
        Controller::get_actions(self, ieee, key)
    }

    fn execute(&self, ieee: &str, action: &Action) -> impl Future<Output = Result<()>> + Send {
        Controller::execute(self, ieee, action)
    }

    fn send_zcl_response(
        &self,
        nwk: u16,
        endpoint: u8,
        cluster: u16,
        command: u8,
        tsn: Option<u8>,
        payload: Vec<u8>,
    ) -> impl Future<Output = Result<()>> + Send {
        Controller::send_zcl_response(self, nwk, endpoint, cluster, command, tsn, payload)
    }

    fn send_default_response(
        &self,
        nwk: u16,
        endpoint: u8,
        cluster: u16,
        command: u8,
        tsn: u8,
    ) -> impl Future<Output = Result<()>> + Send {
        Controller::send_default_response(self, nwk, endpoint, cluster, command, tsn)
    }

    fn reconfigure(&self, ieee: &str) {
        let (this, ieee) = (self.clone(), ieee.to_string());
        tokio::spawn(async move {
            let def = this.device(&ieee).and_then(|d| this.definition_for(&d));
            if let Some(def) = def {
                this.configure(&ieee, &def).await;
            }
        });
    }
}
