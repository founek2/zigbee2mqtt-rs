//! Changes of the device record and its state.

use anyhow::{Result, anyhow};
use serde_json::Value as Json;

use crate::{Changed, Zigbee};
use devices::{ClusterSide, DeviceField};
use model::database::{BindRecord, BindTarget, Change};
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
                    // `null`: herdsman's `device.meta.key = undefined`
                    if value.is_null() {
                        d.meta.remove(key);
                    } else {
                        d.meta.insert(key.clone(), value.clone());
                    }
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
        let id = self.cluster_id(ieee, cluster)?;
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

    /// [`devices::Action::RemoveEndpoint`]: the record is saved only when the device has the
    /// endpoint (herdsman `if (device.getEndpoint(n))`).
    pub(super) fn remove_endpoint(&self, ieee: Ieee, endpoint: u8) {
        let had = (self.device(ieee)).is_some_and(|d| d.has_endpoint(endpoint));
        if had {
            self.update_device(ieee, Change::Structural, |d| {
                d.remove_endpoint(endpoint);
            });
        }
    }

    /// [`devices::Action::RecordBinding`]: a binding of an endpoint the device has, unless it is
    /// recorded already.
    pub(super) fn record_binding(
        &self,
        ieee: Ieee,
        endpoint: u8,
        cluster: &str,
        target: &BindTarget,
    ) -> Result<()> {
        let record = BindRecord {
            cluster: self.cluster_id(ieee, cluster)?,
            target: target.clone(),
        };
        let known = (self.device(ieee)).is_none_or(|d| {
            !d.ep_list.contains(&endpoint)
                || (d.endpoint(endpoint)).is_some_and(|e| e.binds.contains(&record))
        });
        if !known {
            self.update_device(ieee, Change::Structural, |d| {
                d.endpoint_mut(endpoint).record_bind(record, false);
            });
        }
        Ok(())
    }

    fn cluster_id(&self, ieee: Ieee, cluster: &str) -> Result<u16> {
        let dev = self.device_snapshot(ieee)?;
        self.resolve_cluster_of(&dev, cluster)
            .ok_or_else(|| anyhow!("unknown cluster '{cluster}'"))
    }
}

#[cfg(test)]
mod tests {
    use super::super::Target;
    use super::*;
    use crate::test_support::{Sleepy, test_core_on};
    use devices::{Action, ZclAction};
    use serde_json::json;

    const IEEE: Ieee = Ieee(0x0015_8d00_0123_4567);

    /// A LK FUGA dimmer (545D6102) with its switches' endpoint 21.
    fn core() -> (std::sync::Arc<Zigbee>, std::sync::Arc<impl Sized>) {
        let sleepy = Sleepy::default();
        sleepy.wake(true);
        let record = json!({
            "id": 2, "type": "Router", "ieeeAddr": IEEE, "nwkAddr": 0x1234,
            "modelId": "LK Dimmer", "epList": [3, 21],
            "endpoints": {}, "interviewCompleted": true, "meta": {}
        });
        test_core_on("device-steps", &[record], Some(sleepy.link()))
    }

    /// herdsman `endpoint.addBinding(cluster, target)`: once, for an endpoint the device has.
    #[tokio::test]
    async fn a_factory_binding_is_recorded_once() {
        let (core, _host) = core();
        let target = BindTarget::Endpoint {
            ieee: IEEE,
            endpoint: 3,
        };
        for endpoint in [21, 21, 22] {
            let action = Action::RecordBinding {
                endpoint,
                cluster: "genOnOff".into(),
                target: target.clone(),
            };
            core.execute_on(&Target::Device(IEEE), &action)
                .await
                .expect("recorded");
        }
        let dev = core.device(IEEE).expect("the device");
        let binds = &dev.endpoint(21).expect("endpoint 21").binds;
        assert_eq!(binds, &[BindRecord { cluster: 6, target }]);
        assert!(dev.endpoint(22).is_none(), "the device has no endpoint 22");
    }

    /// herdsman `device.endpoints.splice(..); device.save()`: the endpoint leaves `epList` and
    /// the endpoints; one the device doesn't have changes nothing (and isn't saved).
    #[tokio::test]
    async fn an_endpoint_is_removed_from_the_record() {
        let (core, _host) = core();
        let remove = |endpoint| Action::RemoveEndpoint { endpoint };
        core.execute_on(&Target::Device(IEEE), &remove(3))
            .await
            .expect("removed");
        let dev = core.device(IEEE).expect("the device");
        assert_eq!(dev.ep_list, [21]);
        assert!(dev.endpoint(3).is_none());
        let saved = |c: &Zigbee| !c.take_dirty(Change::Structural).expect("writes").is_empty();
        assert!(saved(&core), "the record is saved");
        core.execute_on(&Target::Device(IEEE), &remove(4))
            .await
            .expect("nothing to remove");
        assert!(!saved(&core), "nothing is saved");
        assert_eq!(core.device(IEEE).expect("the device").ep_list, [21]);
    }

    /// Only a Z-Stack coordinator has the endpoint 11 the Wiser thermostats are bound to.
    #[tokio::test]
    async fn a_bind_to_an_endpoint_the_coordinator_lacks_fails() {
        let (core, _host) = core();
        let bind = ZclAction::Bind {
            endpoint: Some(21),
            cluster: "genOnOff".into(),
            to: Some(BindTarget::Endpoint {
                ieee: core.network.ieee,
                endpoint: 11,
            }),
        };
        let action = Action::Zcl(bind);
        let result = core.execute_on(&Target::Device(IEEE), &action);
        let error = format!("{:#}", result.await.expect_err("no endpoint 11"));
        assert!(
            error.contains("the coordinator has no endpoint 11"),
            "{error}"
        );
    }
}
