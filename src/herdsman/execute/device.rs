//! Changes of the device record and its state.

use anyhow::{Result, anyhow};
use serde_json::Value as Json;

use crate::database::Change;
use crate::devices::Definition;
use crate::devices::{ClusterSide, DeviceField};
use crate::herdsman::{Controller, ControllerEvent};
use crate::types::Ieee;

impl Controller {
    /// [`crate::devices::Action::SetDeviceField`]: only when the field currently equals
    /// `only_if`.
    pub(super) fn set_device_field(
        &self,
        ieee: Ieee,
        field: &DeviceField,
        value: &Json,
        only_if: Option<&Json>,
    ) -> Result<()> {
        let applies = |current: Json| only_if.is_none_or(|o| *o == current);
        self.update_device(ieee, Change::Structural, |d| match field {
            DeviceField::SwBuildId => {
                if applies(d.sw_build_id.clone().map_or(Json::Null, Json::String)) {
                    d.sw_build_id = value.as_str().map(String::from);
                }
            }
            DeviceField::HwVersion => {
                if applies(d.hw_version.map_or(Json::Null, Json::from)) {
                    d.hw_version = value.as_u64();
                }
            }
            DeviceField::PowerSource => {
                let current = d.power_source.clone().unwrap_or_else(|| "Unknown".into());
                if applies(Json::String(current)) {
                    d.power_source = value.as_str().map(String::from);
                }
            }
            DeviceField::Meta(key) => {
                if applies(d.meta.get(key).cloned().unwrap_or(Json::Null)) {
                    d.meta.insert(key.clone(), value.clone());
                }
            }
            DeviceField::Extra(name) => {
                if applies(d.extra.get(name).cloned().unwrap_or(Json::Null)) {
                    d.extra.insert(name.clone(), value.clone());
                }
            }
        })
        .ok_or_else(|| anyhow!("device {ieee} not found"))?;
        // bridge/devices shows the software build ID
        if *field == DeviceField::SwBuildId {
            self.emit(ControllerEvent::DevicesChanged);
        }
        Ok(())
    }

    /// [`crate::devices::Action::AttachCluster`]: records an input or output cluster of an
    /// endpoint.
    pub(super) fn attach_cluster(
        &self,
        ieee: Ieee,
        endpoint: u8,
        cluster: &str,
        side: ClusterSide,
    ) -> Result<()> {
        let dev = self.device_snapshot(ieee)?;
        let def = self.definition_for(&dev);
        let clusters = def.as_deref().map(Definition::clusters).unwrap_or_default();
        let id = clusters
            .resolve_cluster(cluster)
            .ok_or_else(|| anyhow!("unknown cluster '{cluster}'"))?;
        self.update_device(ieee, Change::Structural, |d| {
            if d.ep_list.contains(&endpoint) {
                let ep = d.endpoint_mut(endpoint);
                let list = match side {
                    ClusterSide::Input => &mut ep.in_cluster_list,
                    ClusterSide::Output => &mut ep.out_cluster_list,
                };
                if !list.contains(&id) {
                    list.push(id);
                }
            }
        });
        Ok(())
    }
}
