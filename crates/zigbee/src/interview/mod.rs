//! Device lifecycle: interview, configure and polls.

use std::sync::Arc;
use std::time::Duration;

use super::{Changed, ConfigureTrigger, CoreError, CoreEvent, CoreResult, InterviewStatus, Zigbee};
use devices::{Definition, DeviceEvent, Fields, Payload};
use model::database::{Change, DeviceRecord, InterviewState};
use protocol::types::{EntityId, Ieee};

mod procedure;
mod quirks;

fn power_source(v: u64) -> &'static str {
    match v & 0x7f {
        1 => "Mains (single phase)",
        2 => "Mains (3 phase)",
        3 => "Battery",
        4 => "DC Source",
        5 => "Emergency mains constantly powered",
        6 => "Emergency mains and transfer switch",
        _ => "Unknown",
    }
}

/// herdsman `updateGenBasic(result)`: the genBasic attributes the device sent (read by the
/// interview, or any other read response or report) replace the record's; one it didn't send
/// keeps its value (e.g. a Tuya `swBuildId` decoded from `appVersion` by the configure),
/// whatever the endpoint's attribute cache holds.
pub(super) fn apply_gen_basic(d: &mut DeviceRecord, read: &Payload) {
    let text = |slot: &mut Option<String>, a: &str| {
        if let Some(v) = read.get_str(a) {
            *slot = Some(v.to_string());
        }
    };
    let number = |slot: &mut Option<u64>, a: &str| {
        if let Some(v) = read.get_u64(a) {
            *slot = Some(v);
        }
    };
    text(&mut d.model_id, "modelId");
    text(&mut d.manuf_name, "manufacturerName");
    if let Some(v) = read.get_u64("powerSource") {
        d.power_source = Some(power_source(v).to_string());
    }
    number(&mut d.zcl_version, "zclVersion");
    number(&mut d.app_version, "appVersion");
    number(&mut d.stack_version, "stackVersion");
    number(&mut d.hw_version, "hwVersion");
    text(&mut d.date_code, "dateCode");
    text(&mut d.sw_build_id, "swBuildId");
}

impl Zigbee {
    /// herdsman `Device.interview(ignoreCache)` and what zigbee2mqtt does on its events. A
    /// requested interview ignores what is known of the device and asks for everything again.
    pub async fn interview(self: &Arc<Self>, ieee: Ieee, ignore_cache: bool) -> CoreResult<()> {
        self.start_interview(ieee)?;
        let name = self.host().friendly_name(ieee);
        tracing::info!("Starting interview of '{name}'");
        self.emit(CoreEvent::Interview {
            ieee,
            status: InterviewStatus::Started,
        });
        self.run_on_event(ieee, DeviceEvent::Interview);
        self.changed(Changed::Devices);

        let result = self.run_interview(ieee, ignore_cache).await;
        let Some(definition) = self.end_interview(ieee, result.is_ok()) else {
            return Err(CoreError::DeviceNotFound(ieee));
        };
        match result {
            Ok(()) => {
                self.interviewed(ieee, &name, definition);
                Ok(())
            }
            Err(e) => {
                tracing::error!(
                    "Failed to interview '{name}', device has not successfully been paired ({e:#})"
                );
                self.emit(CoreEvent::Interview {
                    ieee,
                    status: InterviewStatus::Failed,
                });
                self.run_on_event(ieee, DeviceEvent::Interview);
                self.changed(Changed::Devices);
                Err(CoreError::Other(e))
            }
        }
    }

    /// herdsman `device.interview(ignoreCache)` called by device code (Sunricher's
    /// `configureReadModelID`, Yandex's re-interview on `deviceAnnounce`): the interview alone,
    /// without zigbee2mqtt's events, its log lines, configure and polls. The definition follows
    /// a changed `modelId` right away; zigbee2mqtt resolves it again on the device's next
    /// message.
    pub(crate) async fn interview_device(
        self: &Arc<Self>,
        ieee: Ieee,
        ignore_cache: bool,
    ) -> anyhow::Result<()> {
        self.start_interview(ieee).map_err(anyhow::Error::from)?;
        let result = self.run_interview(ieee, ignore_cache).await;
        self.end_interview(ieee, result.is_ok());
        self.changed(Changed::Devices);
        result
    }

    /// The start of herdsman's `Device.interview`: fails while one runs.
    fn start_interview(&self, ieee: Ieee) -> CoreResult<()> {
        let mut inner = self.lock();
        if !inner.session.start_interview(ieee) {
            return Err(CoreError::InterviewInProgress(ieee));
        }
        inner.db.update(ieee, Change::Structural, |d| {
            d.interview_state = Some(InterviewState::InProgress);
        });
        Ok(())
    }

    /// The interview's steps; a device whose quirks make it work without them passes.
    async fn run_interview(self: &Arc<Self>, ieee: Ieee, ignore_cache: bool) -> anyhow::Result<()> {
        match self.interview_steps(ieee, ignore_cache).await {
            Err(e) if self.interview_quirks(ieee) => {
                tracing::debug!(
                    "Interview - completed for device '{ieee}' because of quirks ('{e:#}')"
                );
                Ok(())
            }
            other => other,
        }
    }

    /// Records the outcome (herdsman's `save()` in `finally`); returns the definition the
    /// device has now, `None` when it was removed meanwhile.
    fn end_interview(&self, ieee: Ieee, ok: bool) -> Option<Option<Arc<Definition>>> {
        let mut inner = self.lock();
        inner.session.end_interview(ieee);
        inner.db.update(ieee, Change::Structural, |d| {
            d.interview_completed = ok;
            d.interview_state = Some(if ok {
                InterviewState::Successful
            } else {
                InterviewState::Failed
            });
            let def = self.definition_for(d);
            if let Some(t) = def.as_ref().and_then(|def| def.device_type) {
                d.device_type = t;
            }
            def
        })
    }

    /// herdsman's `deviceInterview` event with status `successful` (a Green Power device has it
    /// when it is created) and what zigbee2mqtt does on it: configure, polls.
    pub(super) fn interviewed(
        self: &Arc<Self>,
        ieee: Ieee,
        name: &str,
        definition: Option<Arc<Definition>>,
    ) {
        tracing::info!(
            "Successfully interviewed '{name}', device has {}",
            match definition.as_ref() {
                Some(d) if d.is_supported() => format!("model '{}'", d.model),
                Some(_) => "no definition (not supported), using a generated one".into(),
                None => "no definition (not supported)".into(),
            }
        );
        self.emit(CoreEvent::Interview {
            ieee,
            status: InterviewStatus::Successful,
        });
        self.run_on_event(ieee, DeviceEvent::InterviewSuccessful);
        self.changed(Changed::Devices);
        if let Some(def) = definition {
            // zigbee2mqtt configures on `deviceInterview` without waiting for it
            self.spawn_configure(ieee, ConfigureTrigger::ZigbeeEvent);
            self.start_polls(ieee, &def);
        }
    }

    /// zigbee-herdsman `interviewQuirks` on the device's record (see [`quirks`]).
    fn interview_quirks(&self, ieee: Ieee) -> bool {
        self.update_device(ieee, Change::Structural, quirks::apply)
            .unwrap_or(false)
    }

    /// herdsman-converters `m.poll()`: (re)starts the device's polls with the interval of its
    /// options now (on `start`, an interview and `deviceOptionsChanged`); a poll already running
    /// is stopped first. A disabled device isn't polled; a poll ends at its first failed step
    /// (herdsman's `poll` function throws).
    pub fn start_polls(self: &Arc<Self>, ieee: Ieee, def: &Definition) {
        let settings = self.host().device_options(ieee);
        let options = settings.options();
        for (i, poll) in def.poll.iter().enumerate() {
            let key = format!("#poll{i}");
            self.timers.cancel(EntityId::Device(ieee), &key);
            let interval = match poll.interval(options) {
                Ok(interval) => interval.filter(|_| !settings.disabled()),
                Err(e) => {
                    tracing::error!("Not polling {ieee}: {e:#}");
                    continue;
                }
            };
            let Some(secs) = interval else {
                tracing::debug!("Not polling {ieee}, poll interval is <= 0 or disabled");
                continue;
            };
            let this = self.clone();
            let poll = poll.clone();
            let task = self.tasks.spawn(async move {
                loop {
                    // from the end of a poll (herdsman-converters sets the next timer there), so one
                    // that takes longer than the interval isn't followed by those it missed
                    tokio::time::sleep(Duration::from_secs(secs)).await;
                    if this.device(ieee).is_none() {
                        break;
                    }
                    for a in &poll.actions {
                        if let Err(e) = this.execute(ieee, a).await {
                            tracing::debug!("Poll of {ieee} failed: {e}");
                            break;
                        }
                    }
                }
            });
            self.timers
                .add(EntityId::Device(ieee), &key, task.abort_handle());
        }
    }

    /// Starts polls, the `start` event hooks and pending configures (routers only) for devices loaded from the
    /// database.
    pub fn start_devices(self: &Arc<Self>) {
        let devices = self.devices();
        for d in devices {
            let Some(def) = self.definition_for(&d) else {
                continue;
            };
            self.start_polls(d.ieee_addr, &def);
            self.run_on_event(d.ieee_addr, DeviceEvent::Start);
        }
        self.configure_on_start();
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use devices::{Action, DefinitionBody, PayloadExt, Poll};

    /// The record of a Nous DZ plug (TS011F `_TZ3000_2iiimqs9`), polled every 60 s by default.
    fn plug(ieee: Ieee) -> serde_json::Value {
        json!({
            "id": 2, "type": "Router", "ieeeAddr": ieee, "nwkAddr": 0x1234,
            "manufName": "_TZ3000_2iiimqs9", "modelId": "TS011F", "epList": [1],
            "endpoints": {}, "interviewCompleted": true, "meta": {}
        })
    }

    /// herdsman-converters `poll`: a restart takes the device's current
    /// `measurement_poll_interval`, `-1` stops it, and so does disabling the device; a second
    /// start replaces the running poll.
    #[tokio::test]
    async fn poll_follows_the_poll_interval_option() {
        let ieee = Ieee(0xa4c1_3800_0000_0001);
        let (z, host) = crate::test_support::test_core("polls", &[plug(ieee)]);
        let polls = || z.timers.pending(EntityId::Device(ieee));
        z.start_devices();
        assert_eq!(polls(), 1);
        z.start_devices();
        assert_eq!(polls(), 1, "the running poll was replaced");
        let def = z.device(ieee).and_then(|d| z.definition_for(&d)).unwrap();
        let options = |v: serde_json::Value| {
            json!({"measurement_poll_interval": v})
                .as_object()
                .unwrap()
                .clone()
        };
        host.set_options(ieee, options(json!(-1)), false);
        z.start_polls(ieee, &def);
        assert_eq!(polls(), 0, "-1 disables the poll");
        host.set_options(ieee, options(json!(10)), false);
        z.start_polls(ieee, &def);
        assert_eq!(polls(), 1);
        // herdsman: "Not polling .. since poll interval is <= 0 .. or disabled"
        host.set_options(ieee, options(json!(10)), true);
        z.start_polls(ieee, &def);
        assert_eq!(polls(), 0, "a disabled device isn't polled");
    }

    /// herdsman-converters `poll` sets the next timer after `await args.poll(..)`: the interval
    /// counts from the end of a poll, so one that takes longer isn't followed by those it missed.
    #[tokio::test(start_paused = true)]
    async fn the_poll_interval_counts_from_the_end_of_a_poll() {
        let ieee = Ieee(0xa4c1_3800_0000_0001);
        let (z, host) = crate::test_support::test_core("slow-poll", &[plug(ieee)]);
        let publish = |at: &str| {
            let mut state = Payload::new();
            state.set("poll", json!(at));
            Action::PublishState(state)
        };
        // every 10 s, and a poll takes 35 s
        let poll = Poll {
            interval_secs: 10,
            option: None,
            actions: vec![
                publish("start"),
                Action::Wait { ms: 35_000 },
                publish("end"),
            ],
        };
        let def = z.device(ieee).and_then(|d| z.definition_for(&d)).unwrap();
        let body = DefinitionBody {
            poll: vec![poll],
            ..DefinitionBody::default()
        };
        let def = Definition {
            body: Arc::new(body),
            ..Definition::clone(&def)
        };
        z.start_polls(ieee, &def);
        // looks between the seconds
        tokio::time::sleep(Duration::from_millis(500)).await;
        let mut seen = vec![];
        for second in 0..105 {
            for (_, state) in host.take_published() {
                seen.push((second, state["poll"].clone()));
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
        let expected = [
            (10, "start"),
            (45, "end"),
            (55, "start"),
            (90, "end"),
            (100, "start"),
        ];
        assert_eq!(seen, expected.map(|(second, at)| (second, json!(at))));
    }

    /// herdsman `device.interview()` from device code (Sunricher's `configureReadModelID`) is
    /// the interview alone: zigbee2mqtt sees no interview events, and it fails while another
    /// interview of the device runs.
    #[tokio::test]
    async fn an_interview_action_runs_only_the_interview() {
        // an Aqara sensor: herdsman's quirks complete its interview, which no adapter answers
        let ieee = Ieee(0x0015_8d00_0000_0001);
        let record = json!({
            "id": 2, "type": "EndDevice", "ieeeAddr": ieee, "nwkAddr": 0x1234,
            "modelId": "lumi.sensor_magnet.aq2", "epList": [1], "endpoints": {},
            "interviewCompleted": false, "meta": {}
        });
        let (z, host) = crate::test_support::test_core("interview-action", &[record]);
        let interview = Action::Interview {
            ignore_cache: false,
        };
        let target = crate::Target::Device(ieee);
        z.execute_on(&target, &interview).await.unwrap();
        let d = z.device(ieee).unwrap();
        assert!(d.interview_completed);
        assert_eq!(d.interview_state, Some(InterviewState::Successful));
        assert!(host.take_events().is_empty(), "no zigbee2mqtt events");

        z.start_interview(ieee).unwrap();
        let e = z.execute_on(&target, &interview).await.unwrap_err();
        assert_eq!(
            e.to_string(),
            "Interview - interview already in progress for '0x00158d0000000001'"
        );
    }

    /// herdsman `updateGenBasic` sets only what the read returned: a Tuya TS0001 fingerbot has no
    /// `swBuildId` (its "1.3.3" is decoded from `appVersion` 115 by `tuyaFirmwareId`), so an
    /// interview keeps it.
    #[test]
    fn interview_keeps_gen_basic_values_not_read() {
        let mut d = DeviceRecord {
            sw_build_id: Some("1.3.3".into()),
            date_code: Some("old".into()),
            ..Default::default()
        };
        let mut read = Payload::new();
        read.set("modelId", json!("TS0001"));
        read.set("manufacturerName", json!("_TZ3210_7vgttna6"));
        read.set("powerSource", json!(3));
        read.set("appVersion", json!(115));
        read.set("dateCode", json!(""));
        // an older value in the attribute cache isn't used
        let mut cached = Payload::new();
        cached.set("swBuildId", json!("0122052017"));
        d.endpoint_mut(1).cache_attributes("genBasic", &cached);
        apply_gen_basic(&mut d, &read);
        assert_eq!(d.sw_build_id.as_deref(), Some("1.3.3"));
        assert_eq!(d.date_code.as_deref(), Some(""));
        assert_eq!(d.model_id.as_deref(), Some("TS0001"));
        assert_eq!(d.power_source.as_deref(), Some("Battery"));
        assert_eq!(d.app_version, Some(115));
    }
}
