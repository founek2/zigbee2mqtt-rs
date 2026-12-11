//! Changes of the device record and its state.

use anyhow::{Result, anyhow};
use serde_json::Value as Json;

use crate::{Changed, Zigbee};
use devices::Definition;
use devices::{ClusterSide, DeviceField};
use model::database::Change;
use protocol::js;
use protocol::types::Ieee;

impl Zigbee {
    /// [`devices::Action::SetDeviceField`]: only when the field currently equals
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
            DeviceField::ModelId => {
                if applies(d.model_id.clone().map_or(Json::Null, Json::String)) {
                    d.model_id = value.as_str().map(String::from);
                }
            }
            DeviceField::Meta(key) => {
                if applies(d.meta.get(key).cloned().unwrap_or(Json::Null)) {
                    d.meta.insert(key.clone(), value.clone());
                }
            }
            DeviceField::CheckinInterval => {
                if applies(d.checkin_interval().map_or(Json::Null, js::number_json)) {
                    d.set_checkin_interval(value.as_f64());
                }
            }
            DeviceField::EntityMeta { endpoint, key } => match d.endpoints.get_mut(endpoint) {
                Some(ep) => {
                    if applies(ep.meta.get(key).cloned().unwrap_or(Json::Null)) {
                        ep.meta.insert(key.clone(), value.clone());
                    }
                }
                None => tracing::debug!("{ieee}: no endpoint {endpoint} for meta '{key}'"),
            },
        })
        .ok_or_else(|| anyhow!("device {ieee} not found"))?;
        // herdsman's `checkinInterval` setter resets `pendingRequestTimeout`
        if *field == DeviceField::CheckinInterval {
            self.reset_pending_timeout(ieee);
        }
        // bridge/devices shows the software build ID
        if *field == DeviceField::SwBuildId {
            self.changed(Changed::Devices);
        }
        Ok(())
    }

    /// [`DeviceField::EntityMeta`] of a group: a key of the group's `meta`.
    pub(super) fn set_group_meta(
        &self,
        id: u16,
        key: &str,
        value: &Json,
        only_if: Option<&Json>,
    ) -> Result<()> {
        let applies = |current: Json| only_if.is_none_or(|o| *o == current);
        self.lock()
            .db
            .update_group(id, |g| {
                if applies(g.meta.get(key).cloned().unwrap_or(Json::Null)) {
                    g.meta.insert(key.to_string(), value.clone());
                }
            })
            .ok_or_else(|| anyhow!("group {id} not found"))
    }

    /// [`devices::Action::AttachCluster`]: records an input or output cluster of an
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
