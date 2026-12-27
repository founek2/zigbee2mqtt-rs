//! [`devices::Action::ReadThen`]: a read, then the rest of the converter with the values read.

use std::sync::Arc;

use anyhow::{Result, anyhow};

use super::Target;
use crate::Zigbee;
use devices::{ContinuationCx, GroupRead, Payload, ReadFailure, ReadThen};
use protocol::types::Ieee;
use protocol::zcl::ZclStatusError;

impl Zigbee {
    /// [`devices::Action::ReadThen`]: the continuation is called with the values read and the device's
    /// converter meta as they are after the read (no lock held), and its actions run for the
    /// same target. The state it returns, and that of its own continuations, is the result.
    pub(super) async fn read_then(
        self: &Arc<Self>,
        target: &Target,
        r: &ReadThen,
    ) -> Result<Payload> {
        let mut status = None;
        let (values, error) = match self.continuation_read(target, r).await {
            Ok(values) => (values, None),
            Err(e) if r.on_failure == ReadFailure::Continue => {
                tracing::debug!("{target}: read failed, continuing without its values: {e:#}");
                status = e.downcast_ref::<ZclStatusError>().map(|e| e.status);
                (Payload::new(), Some(format!("{e:#}")))
            }
            Err(e) => return Err(e),
        };
        let dev = self.target_device(target)?;
        let def = match target {
            Target::Device(_) | Target::Received(_) => self.definition_for(&dev),
            Target::Group { member, .. } => Some(member.definition.clone()),
        };
        let def = def.ok_or_else(|| anyhow!("{target}: no definition to continue with"))?;
        let result = {
            let cx = self.host().converter_context(target.entity());
            let group = match target {
                Target::Device(_) | Target::Received(_) => None,
                Target::Group { id, .. } => Some(*id),
            };
            (r.then.0)(&ContinuationCx {
                values: &values,
                meta: &cx.meta(&def, &dev),
                clusters: def.clusters(),
                group,
                endpoint: r.read_endpoint(),
                error: error.as_deref(),
                status,
                coordinator: self.network.ieee,
            })?
        };
        let mut state = result.state;
        for action in result.actions {
            let action = match r.endpoint {
                Some(endpoint) => action.with_default_endpoint(endpoint),
                None => action,
            };
            state.extend(self.execute_boxed(target, &action).await?);
        }
        Ok(state)
    }

    /// The values the continuation gets: read from the device (with [`GroupRead::Member`], from
    /// the group's first member endpoint); none from a group, whose read answers nothing.
    async fn continuation_read(self: &Arc<Self>, target: &Target, r: &ReadThen) -> Result<Payload> {
        let Some(read) = &r.read else {
            return Ok(Payload::new());
        };
        match (target, r.group) {
            (Target::Device(ieee) | Target::Received(ieee), _) => {
                self.execute_zcl(*ieee, read, &r.options).await
            }
            (Target::Group { id, .. }, GroupRead::Member) => {
                // herdsman reads `null` when the group has no member
                let (ieee, endpoint) = self
                    .first_group_member(*id)
                    .ok_or_else(|| anyhow!("Cannot read properties of null (reading 'read')"))?;
                let read = read.clone().endpoint(endpoint);
                self.execute_zcl(ieee, &read, &r.options).await
            }
            (Target::Group { .. }, GroupRead::Multicast) => {
                self.zcl_for(target, read, &r.options).await?;
                Ok(Payload::new())
            }
        }
    }

    /// herdsman-converters `getEntityOrFirstGroupMember` of a group: its first member endpoint
    /// whose device is known.
    fn first_group_member(&self, id: u16) -> Option<(Ieee, u8)> {
        let inner = self.lock();
        let group = inner.db.group(id)?;
        let first = group
            .members
            .iter()
            .find(|m| inner.db.by_ieee(m.device_ieee_addr).is_some());
        first.map(|m| (m.device_ieee_addr, m.endpoint_id))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    use adapter::Destination;
    use serde_json::{Value as Json, json};

    use super::super::{GroupMember, Target};
    use crate::request::ZclReply;
    use crate::test_support::{Sleepy, TestHost, test_core, test_core_on};
    use crate::{Host, Zigbee};
    use devices::{
        Action, ContinuationCx, DeviceField, Meta, Payload, ReadThen, SetResult, ZclAction,
    };
    use protocol::types::{EntityId, Ieee};
    use protocol::zcl::{self, Frame, cmd};

    const IEEE: Ieee = Ieee(0x0015_8d00_0123_4567);
    const NWK: u16 = 0x1234;
    const GROUP: u16 = 5;

    /// A Shelly BLU Remote Control ZB with genOnOff on endpoints 1 and 2.
    fn record() -> Json {
        let ep = |id: u8| json!({"epId": id, "inClusterList": [0, 6], "outClusterList": []});
        json!({
            "id": 2, "type": "Router", "ieeeAddr": IEEE, "nwkAddr": NWK,
            "manufName": "Shelly", "modelId": "BLU Remote Control ZB", "epList": [1, 2],
            "endpoints": {"1": ep(1), "2": ep(2)}, "interviewCompleted": true, "meta": {}
        })
    }

    /// Group 5, whose first member is the device's endpoint 2.
    fn group() -> Json {
        json!({
            "id": 1, "type": "Group", "groupID": GROUP, "meta": {},
            "members": [{"deviceIeeeAddr": IEEE, "endpointID": 2}]
        })
    }

    fn core() -> (Arc<Zigbee>, Arc<TestHost>, Sleepy) {
        let sleepy = Sleepy::default();
        let (c, host) = test_core_on("read-then", &[record(), group()], Some(sleepy.link()));
        sleepy.wake(true);
        (c, host, sleepy)
    }

    fn group_of(c: &Zigbee) -> Target {
        let device = c.device(IEEE).unwrap();
        let definition = c.definition_for(&device).unwrap();
        Target::Group {
            id: GROUP,
            member: Arc::new(GroupMember { device, definition }),
        }
    }

    /// `genOnOff` `on`, without waiting for a default response.
    fn on() -> Action {
        Action::Zcl(ZclAction::command("genOnOff", 1, vec![]).disable_response(true))
    }

    /// A read of `onOff`; the continuation (calls counted) publishes the value read as `was`
    /// and sends `on`.
    fn read_then(calls: &Arc<AtomicUsize>) -> ReadThen {
        let calls = calls.clone();
        let read = ZclAction::read("genOnOff", ["onOff"]);
        ReadThen::new(read, move |values: &Payload, _: &Meta| {
            calls.fetch_add(1, Ordering::SeqCst);
            let was = values.get("onOff").cloned().unwrap_or(Json::Null);
            Ok(SetResult {
                actions: vec![on()],
                state: Payload::from_iter([("was".to_string(), was)]),
            })
        })
    }

    async fn settle() {
        for _ in 0..20 {
            tokio::task::yield_now().await;
        }
    }

    /// The device answers the read `request` on `endpoint`: `onOff` = `value` (uint8).
    fn answer(c: &Zigbee, request: &[u8], endpoint: u8, value: u8) {
        assert_eq!(request[2..], [cmd::READ, 0x00, 0x00]);
        let header = zcl::Header {
            cluster_specific: false,
            reserved_frame_type: false,
            reserved_bits: 0,
            manufacturer_code: None,
            server_to_client: true,
            disable_default_response: true,
            seq: request[1],
            command: cmd::READ_RSP,
        };
        let payload = vec![0x00, 0x00, 0x00, 0x20, value];
        let frame = Frame { header, payload };
        let reply = ZclReply {
            frame,
            nwk: NWK,
            cluster: 0x0006,
            endpoint,
            lqi: 100,
            group: 0,
        };
        assert!(c.requests.resolve_zcl(&reply));
    }

    /// The read, the continuation with its values, its action to the same endpoint (the
    /// definition's default reached both), its state as the result.
    #[tokio::test(start_paused = true)]
    async fn the_continuation_gets_the_values_and_its_actions_follow() {
        let (c, _host, sleepy) = core();
        let calls = Arc::new(AtomicUsize::new(0));
        let action = Action::from(read_then(&calls)).with_default_endpoint(2);
        let task = tokio::spawn({
            let c = c.clone();
            async move { c.execute(IEEE, &action).await }
        });
        settle().await;
        let delivered = sleepy.take_delivered_to();
        assert_eq!(delivered.len(), 1, "{delivered:x?}");
        assert_eq!(delivered[0].0, 2);
        assert_eq!(calls.load(Ordering::SeqCst), 0, "not before the answer");
        answer(&c, &delivered[0].1, 2, 0);
        let state = task.await.unwrap().unwrap();
        assert_eq!(Json::Object(state), json!({"was": 0}));
        let delivered = sleepy.take_delivered_to();
        assert_eq!(delivered.len(), 1, "{delivered:x?}");
        assert_eq!(
            (delivered[0].0, delivered[0].1[2]),
            (2, 1),
            "on, to endpoint 2"
        );
    }

    /// A failed read fails the action unless it continues without values.
    #[tokio::test(start_paused = true)]
    async fn a_failed_read_fails_or_continues_without_values() {
        let (c, _host) = test_core("read-then-fail", &[record()]);
        let calls = Arc::new(AtomicUsize::new(0));
        let failing = Action::from(read_then(&calls));
        assert!(c.execute(IEEE, &failing).await.is_err());
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        // the continuation runs, its action fails like the read did
        let optional = Action::from(read_then(&calls).optional());
        assert!(c.execute(IEEE, &optional).await.is_err());
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    /// For a group, the read goes to the group (no values) or to its first member endpoint
    /// (endpoint 2, where the device's own default would be 1); the continuation's actions go
    /// to the group either way.
    #[tokio::test(start_paused = true)]
    async fn a_group_reads_by_multicast_or_from_its_member() {
        let (c, _host, sleepy) = core();
        let calls = Arc::new(AtomicUsize::new(0));
        let group = group_of(&c);

        let multicast = Action::from(read_then(&calls));
        let state = c.execute_on(&group, &multicast).await.unwrap();
        assert_eq!(Json::Object(state), json!({"was": null}));
        let sent = sleepy.take_multicast();
        assert_eq!(sent.len(), 2, "{sent:x?}");
        assert_eq!(
            (sent[0].0, sent[0].1[2]),
            (Destination::Group(GROUP), cmd::READ)
        );
        assert_eq!((sent[1].0, sent[1].1[2]), (Destination::Group(GROUP), 1));
        assert!(sleepy.take_delivered().is_empty());

        let member = Action::from(read_then(&calls).from_member());
        let task = tokio::spawn({
            let (c, group) = (c.clone(), group.clone());
            async move { c.execute_on(&group, &member).await }
        });
        settle().await;
        let delivered = sleepy.take_delivered_to();
        assert_eq!(delivered.len(), 1, "{delivered:x?}");
        assert_eq!(delivered[0].0, 2);
        answer(&c, &delivered[0].1, 2, 1);
        let state = task.await.unwrap().unwrap();
        assert_eq!(Json::Object(state), json!({"was": 1}));
        let sent = sleepy.take_multicast();
        assert_eq!(sent.len(), 1, "{sent:x?}");
        assert_eq!((sent[0].0, sent[0].1[2]), (Destination::Group(GROUP), 1));
        assert_eq!(calls.load(Ordering::SeqCst), 2);
    }

    /// A group's continuation sees the group's state (zigbee2mqtt `meta.state` of a group
    /// `/set`), not its member's.
    #[tokio::test(start_paused = true)]
    async fn a_group_continuation_sees_the_group_state() {
        let (c, host, _sleepy) = core();
        let key = |v: &str| Payload::from_iter([("brightness".to_string(), json!(v))]);
        host.publish_state(EntityId::Device(IEEE), key("member"));
        host.publish_state(EntityId::Group(GROUP), key("group"));
        let read = ZclAction::read("genOnOff", ["onOff"]);
        let then = ReadThen::new(read, |_: &Payload, meta: &Meta| {
            Ok(SetResult {
                actions: vec![],
                state: Payload::from_iter([("seen".to_string(), meta.state["brightness"].clone())]),
            })
        });
        let state = c.execute_on(&group_of(&c), &then.into()).await.unwrap();
        assert_eq!(state["seen"], json!("group"));
    }

    /// `Wait` holds the next action back; `EntityMeta` is the endpoint's meta of a device, the
    /// group's meta of a group.
    #[tokio::test(start_paused = true)]
    async fn wait_and_entity_meta() {
        let (c, _host, sleepy) = core();
        let wait_then_on = Action::Try {
            actions: vec![Action::Wait { ms: 500 }, on().with_default_endpoint(1)],
            fallback: vec![],
        };
        let task = tokio::spawn({
            let c = c.clone();
            async move { c.execute(IEEE, &wait_then_on).await }
        });
        tokio::time::sleep(Duration::from_millis(499)).await;
        settle().await;
        assert!(sleepy.take_delivered().is_empty());
        tokio::time::sleep(Duration::from_millis(1)).await;
        task.await.unwrap().unwrap();
        assert_eq!(sleepy.take_delivered().len(), 1);

        let unsupported = Action::set_device_field(
            DeviceField::EntityMeta {
                endpoint: 2,
                key: "onLevelSupported".into(),
            },
            false,
        );
        c.execute(IEEE, &unsupported).await.unwrap();
        let dev = c.device(IEEE).unwrap();
        assert_eq!(
            dev.endpoints[&2].meta.get("onLevelSupported"),
            Some(&json!(false))
        );
        assert_eq!(dev.endpoints[&1].meta.get("onLevelSupported"), None);
        assert_eq!(dev.meta.get("onLevelSupported"), None);
        c.execute_on(&group_of(&c), &unsupported).await.unwrap();
        let meta = c
            .read(|v| v.db.group(GROUP).map(|g| g.meta.clone()))
            .unwrap();
        assert_eq!(meta.get("onLevelSupported"), Some(&json!(false)));
    }

    /// The context names the group, the error of a failed read that continues, and the
    /// coordinator; a step without a read runs right away.
    #[tokio::test(start_paused = true)]
    async fn the_context_names_group_error_and_coordinator() {
        let seen = Arc::new(parking_lot::Mutex::new(vec![]));
        let keep = |seen: &Arc<parking_lot::Mutex<Vec<String>>>| {
            let seen = seen.clone();
            move |cx: &ContinuationCx| {
                seen.lock().push(format!(
                    "{:?} {} {}",
                    cx.group,
                    cx.error.is_some(),
                    cx.coordinator
                ));
                Ok(SetResult::default())
            }
        };
        let (c, _host) = test_core("read-then-cx", &[record()]);
        let read = ZclAction::read("genOnOff", ["onOff"]);
        let failing = ReadThen::with_cx(Some(read), keep(&seen)).optional();
        c.execute(IEEE, &failing.into()).await.unwrap();
        let (c, _host, _sleepy) = core();
        let no_read = ReadThen::with_cx(None, keep(&seen));
        c.execute_on(&group_of(&c), &no_read.into()).await.unwrap();
        assert_eq!(
            *seen.lock(),
            [
                "None true 0x00124b0011223344",
                "Some(5) false 0x00124b0011223344"
            ]
        );
    }
}
