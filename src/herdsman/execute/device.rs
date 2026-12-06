//! Changes of the device record and its state.

use anyhow::{Result, anyhow};
use serde_json::Value as Json;

use crate::devices::ClusterSide;
use crate::devices::Definition;
use crate::herdsman::{Controller, ControllerEvent};

impl Controller {
    /// [`crate::devices::Action::SetDeviceField`]: `swBuildId`, `hwVersion`, `meta.<key>`, `powerSource` or
    /// an extra field of the database record, only when it currently equals `only_if`.
    pub(super) fn set_device_field(
        &self,
        ieee: &str,
        field: &str,
        value: &Json,
        only_if: Option<&Json>,
    ) -> Result<()> {
        self.update_device(ieee, |d| {
            if field == "swBuildId" {
                if only_if
                    .is_none_or(|o| *o == d.sw_build_id.clone().map_or(Json::Null, Json::String))
                {
                    d.sw_build_id = value.as_str().map(String::from);
                }
            } else if let Some(key) = field.strip_prefix("meta.") {
                let current = d.meta.get(key).cloned().unwrap_or(Json::Null);
                if only_if.is_none_or(|o| *o == current) {
                    d.meta.insert(key.to_string(), value.clone());
                }
            } else if field == "hwVersion" {
                let current = d.hw_version.map_or(Json::Null, Json::from);
                if only_if.is_none_or(|o| *o == current) {
                    d.hw_version = value.as_u64();
                }
            } else if field == "powerSource" {
                let current = d.power_source.clone().unwrap_or_else(|| "Unknown".into());
                if only_if.is_none_or(|o| o.as_str() == Some(current.as_str())) {
                    d.power_source = value.as_str().map(String::from);
                }
            } else {
                let current = d.extra.get(field).cloned().unwrap_or(Json::Null);
                if only_if.is_none_or(|o| *o == current) {
                    d.extra.insert(field.to_string(), value.clone());
                }
            }
        })
        .ok_or_else(|| anyhow!("device {ieee} not found"))?;
        // bridge/devices shows the software build ID
        if field == "swBuildId" {
            self.emit(ControllerEvent::DevicesChanged);
        }
        Ok(())
    }

    /// [`crate::devices::Action::AttachCluster`]: records an input or output cluster of an
    /// endpoint.
    pub(super) fn attach_cluster(
        &self,
        ieee: &str,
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
        self.update_device(ieee, |d| {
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
