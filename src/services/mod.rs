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

use crate::config::{DeviceSettings, Settings};
use crate::database::{Change, DeviceRecord, SceneInfo};
use crate::devices::{Action, Definition, Payload};
use crate::herdsman::{Controller, GroupInfo};
use crate::types::Ieee;

/// What the services need from the controller.
pub trait DeviceIo: Clone + Send + Sync + 'static {
    /// The settings now: read them where they are used, so a change applies right away.
    fn settings(&self) -> Arc<Settings>;
    fn device(&self, ieee: Ieee) -> Option<Arc<DeviceRecord>>;
    fn devices(&self) -> Vec<Arc<DeviceRecord>>;
    fn friendly_name(&self, ieee: Ieee) -> String;
    fn device_settings(&self, ieee: Ieee) -> Arc<DeviceSettings>;
    fn definition_for(&self, dev: &DeviceRecord) -> Option<Arc<Definition>>;
    /// Configured groups with their members.
    fn groups(&self) -> Vec<GroupInfo>;
    /// The scenes of a group stored with its member endpoints.
    fn group_scenes(&self, id: u16) -> Vec<SceneInfo>;
    /// Cached state of a group.
    fn group_state(&self, id: u16) -> Arc<Payload>;
    /// Merges `update` into the group state and publishes it.
    fn publish_group_state(&self, id: u16, update: Payload);
    /// Cached state of a device.
    fn state(&self, ieee: Ieee) -> Arc<Payload>;
    /// Merges `update` into the device state and publishes it.
    fn publish_state(&self, ieee: Ieee, update: Payload);
    /// Changes the state of every device in place, without publishing it.
    fn edit_states(&self, f: impl FnMut(&mut Payload));
    /// Changes the state of one device in place, without publishing it.
    fn edit_state(&self, ieee: Ieee, f: impl FnOnce(&mut Payload));
    /// Changes a device in the database, written as soon as `change` asks for.
    fn update_device<R>(
        &self,
        ieee: Ieee,
        change: Change,
        f: impl FnOnce(&mut DeviceRecord) -> R,
    ) -> Option<R>;
    /// `convertGet` of the converter handling `key`.
    fn get_actions(&self, ieee: Ieee, key: &str) -> Result<Vec<Action>>;
    fn execute(&self, ieee: Ieee, action: &Action) -> impl Future<Output = Result<()>> + Send;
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
    /// zigbee2mqtt `eventBus.emitReconfigure`, see [`Controller::reconfigure`].
    fn reconfigure(&self, ieee: Ieee);
}

impl DeviceIo for Arc<Controller> {
    fn settings(&self) -> Arc<Settings> {
        Controller::settings(self).borrow().clone()
    }

    fn device(&self, ieee: Ieee) -> Option<Arc<DeviceRecord>> {
        Controller::device(self, ieee)
    }

    fn devices(&self) -> Vec<Arc<DeviceRecord>> {
        Controller::devices(self)
    }

    fn friendly_name(&self, ieee: Ieee) -> String {
        Controller::friendly_name(self, ieee)
    }

    fn device_settings(&self, ieee: Ieee) -> Arc<DeviceSettings> {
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

    fn group_state(&self, id: u16) -> Arc<Payload> {
        Controller::group_state(self, id)
    }

    fn publish_group_state(&self, id: u16, update: Payload) {
        Controller::publish_group_state(self, id, update);
    }

    fn state(&self, ieee: Ieee) -> Arc<Payload> {
        Controller::state(self, ieee)
    }

    fn publish_state(&self, ieee: Ieee, update: Payload) {
        Controller::publish_state(self, ieee, update);
    }

    fn edit_states(&self, f: impl FnMut(&mut Payload)) {
        Controller::edit_states(self, f);
    }

    fn edit_state(&self, ieee: Ieee, f: impl FnOnce(&mut Payload)) {
        Controller::edit_state(self, ieee, f);
    }

    fn update_device<R>(
        &self,
        ieee: Ieee,
        change: Change,
        f: impl FnOnce(&mut DeviceRecord) -> R,
    ) -> Option<R> {
        Controller::update_device(self, ieee, change, f)
    }

    fn get_actions(&self, ieee: Ieee, key: &str) -> Result<Vec<Action>> {
        Ok(Controller::get_actions(self, ieee, key)?)
    }

    async fn execute(&self, ieee: Ieee, action: &Action) -> Result<()> {
        Ok(Controller::execute(self, ieee, action).await?)
    }

    async fn send_zcl_response(
        &self,
        nwk: u16,
        endpoint: u8,
        cluster: u16,
        command: u8,
        tsn: Option<u8>,
        payload: Vec<u8>,
    ) -> Result<()> {
        Controller::send_zcl_response(self, nwk, endpoint, cluster, command, tsn, payload).await?;
        Ok(())
    }

    async fn send_default_response(
        &self,
        nwk: u16,
        endpoint: u8,
        cluster: u16,
        command: u8,
        tsn: u8,
    ) -> Result<()> {
        Controller::send_default_response(self, nwk, endpoint, cluster, command, tsn).await?;
        Ok(())
    }

    fn reconfigure(&self, ieee: Ieee) {
        Controller::reconfigure(self, ieee);
    }
}
