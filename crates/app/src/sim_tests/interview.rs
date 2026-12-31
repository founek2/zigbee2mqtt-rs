//! Interviews that go wrong: what zigbee-herdsman's `Device.interviewInternal` asks again, what
//! ends an interview, and that a failed one can be repeated. On a paused clock: herdsman's
//! timeouts and pauses take minutes.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use zigbee_sim::{FaultRule, Outgoing, Simulator};

use super::*;
use crate::{App, Event, Events};
use model::database::{DeviceRecord, InterviewState};
use protocol::types::DeviceType;
use zigbee::{CoreEvent, InterviewStatus};

const NODE_DESCRIPTOR: u16 = 0x0002;
const SIMPLE_DESCRIPTOR: u16 = 0x0004;
const ACTIVE_ENDPOINTS: u16 = 0x0005;
const BASIC: u16 = 0x0000;
const IAS_ZONE: u16 = 0x0500;
/// The global command that reads attributes.
const READ: u8 = 0x00;

const DEVICE: Ieee = Ieee(PLUG);

struct Joining {
    dir: PathBuf,
    sim: Simulator,
    app: Arc<App>,
    events: Events,
}

/// `device` (with the address [`PLUG`]) joins, and `faults` meet its interview.
async fn join(name: &str, device: SimDevice, faults: Vec<FaultRule>) -> Joining {
    let dir = temp_dir(name);
    let sim = simulator(vec![device]);
    for fault in faults {
        sim.inject(fault);
    }
    let (adapter, received) = start(&sim, network(), &dir.join("coordinator_backup.json")).await;
    let app = on_adapter(Box::new(adapter), received, &dir);
    let events = app.subscribe("test");
    app.zigbee().permit_join(60, None).await.unwrap();
    Joining {
        dir,
        sim,
        app,
        events,
    }
}

impl Joining {
    /// The interview statuses (zigbee2mqtt's `device_interview` events) up to its end, which
    /// comes within the hour.
    async fn interview_events(&mut self) -> Vec<InterviewStatus> {
        let hour = Duration::from_secs(3600);
        let events = tokio::time::timeout(hour, self.next_interview_events()).await;
        events.expect("the interview ends")
    }

    async fn next_interview_events(&mut self) -> Vec<InterviewStatus> {
        let mut seen = vec![];
        loop {
            match self.events.recv().await.expect("the application runs") {
                Event::Core(CoreEvent::Interview { ieee, status }) if ieee == DEVICE => {
                    seen.push(status);
                    if status != InterviewStatus::Started {
                        return seen;
                    }
                }
                _ => {}
            }
        }
    }

    fn record(&self) -> Arc<DeviceRecord> {
        self.app.zigbee().device(DEVICE).expect("the device joined")
    }

    /// The error of an interview asked for by the user.
    async fn interview_error(&self) -> String {
        let interview = self.app.zigbee().interview(DEVICE, true).await;
        interview.expect_err("the interview fails").to_string()
    }

    fn end(self) {
        let _ = std::fs::remove_dir_all(self.dir);
    }
}

const FAILED: [InterviewStatus; 2] = [InterviewStatus::Started, InterviewStatus::Failed];
const SUCCEEDED: [InterviewStatus; 2] = [InterviewStatus::Started, InterviewStatus::Successful];

fn to_device(fault: Fault) -> FaultRule {
    fault.to(SimIeee(PLUG))
}

/// A device that says nothing: 6 attempts, then the interview failed, is stored as failed, and
/// starts over when the device joins again.
#[tokio::test(start_paused = true)]
async fn silent_device_fails_its_interview_and_repeats_it_when_it_rejoins() {
    let silent = to_device(Fault::NoAnswer)
        .cluster(NODE_DESCRIPTOR)
        .times(12);
    let mut j = join(
        "interview-silent",
        SimDevice::plug(SimIeee(PLUG)),
        vec![silent],
    )
    .await;
    assert_eq!(j.interview_events().await, FAILED);
    let record = j.record();
    assert_eq!(record.interview_state(), InterviewState::Failed);
    assert!(!record.interview_completed);
    assert_eq!(record.device_type, DeviceType::Unknown);
    let stored = serde_json::to_value(&*record).unwrap();
    assert_eq!(stored["interviewState"], "FAILED");

    // on request it is tried again, with another 6 attempts; a second request meanwhile isn't
    let (first, second) = tokio::join!(j.interview_error(), j.interview_error());
    assert_eq!(
        first,
        "Interview failed because can not get node descriptor ('0x00124b0000000001')"
    );
    assert_eq!(
        second,
        "Interview - interview already in progress for '0x00124b0000000001'"
    );
    assert_eq!(j.interview_events().await, FAILED);

    // the device answers again (the 12 faults are spent)
    j.sim.rejoin(SimIeee(PLUG));
    assert_eq!(j.interview_events().await, SUCCEEDED);
    let record = j.record();
    assert_eq!(record.interview_state(), InterviewState::Successful);
    assert_eq!(record.model_id.as_deref(), Some("SIM-PLUG1"));
    j.end();
}

/// Lost answers that herdsman asks for again: 5 node descriptors, the first active endpoints,
/// and the first read of the model (which the Z-Stack adapter sends twice), after 10 seconds.
#[tokio::test(start_paused = true)]
async fn interview_survives_lost_answers() {
    let faults = vec![
        to_device(Fault::NoAnswer).cluster(NODE_DESCRIPTOR).times(5),
        to_device(Fault::NoAnswer).cluster(ACTIVE_ENDPOINTS),
        to_device(Fault::NoAnswer)
            .cluster(BASIC)
            .global_command(READ)
            .times(2),
    ];
    let mut j = join("interview-lossy", SimDevice::plug(SimIeee(PLUG)), faults).await;
    assert_eq!(j.interview_events().await, SUCCEEDED);
    let record = j.record();
    assert_eq!(record.model_id.as_deref(), Some("SIM-PLUG1"));
    assert_eq!(record.device_type, DeviceType::Router);
    j.end();
}

/// A Tuya sensor that falls asleep after a moment: its model is read first, and herdsman's
/// `interviewQuirks` take it as interviewed although it answers nothing else.
#[tokio::test(start_paused = true)]
async fn tuya_device_that_falls_asleep_is_interviewed_by_its_model() {
    let mut sensor = SimDevice::contact_sensor(SimIeee(PLUG));
    sensor.manufacturer_code = 4098;
    let basic = sensor.endpoints[0].servers.get_mut(&BASIC).unwrap();
    basic.insert(0x0004, Value::string("_TZ3000_mcxw5ehu"));
    basic.insert(0x0005, Value::string("TS0202"));
    let asleep = to_device(Fault::NoAnswer)
        .cluster(ACTIVE_ENDPOINTS)
        .always();
    let mut j = join("interview-tuya", sensor, vec![asleep]).await;
    assert_eq!(j.interview_events().await, SUCCEEDED);
    let record = j.record();
    assert_eq!(record.model_id.as_deref(), Some("TS0202"));
    assert_eq!(record.manuf_name.as_deref(), Some("_TZ3000_mcxw5ehu"));
    assert_eq!(record.power_source.as_deref(), Some("Battery"));
    j.end();
}

/// The second failure of the active endpoints ends the interview. What the device said before
/// is kept.
#[tokio::test(start_paused = true)]
async fn interview_without_active_endpoints_fails() {
    let silent = to_device(Fault::NoAnswer)
        .cluster(ACTIVE_ENDPOINTS)
        .times(4);
    let plug = SimDevice::plug(SimIeee(PLUG));
    let manufacturer = plug.manufacturer_code;
    let mut j = join("interview-endpoints", plug, vec![silent]).await;
    assert_eq!(j.interview_events().await, FAILED);
    let record = j.record();
    assert_eq!(record.device_type, DeviceType::Router);
    assert_eq!(record.manuf_id, Some(manufacturer));
    assert!(record.ep_list.is_empty());
    assert_eq!(
        j.interview_error().await,
        "Interview failed because can not get active endpoints ('0x00124b0000000001')"
    );
    j.app.zigbee().interview(DEVICE, true).await.unwrap();
    assert!(j.record().is_interviewed());
    j.end();
}

/// An endpoint that refuses its simple descriptor (NOT_ACTIVE) ends the interview: herdsman's
/// `Zdo.StatusError`.
#[tokio::test(start_paused = true)]
async fn interview_fails_when_a_simple_descriptor_is_refused() {
    let refused = to_device(Fault::Status(0x83))
        .cluster(SIMPLE_DESCRIPTOR)
        .always();
    let mut j = join(
        "interview-descriptor",
        SimDevice::plug(SimIeee(PLUG)),
        vec![refused],
    )
    .await;
    assert_eq!(j.interview_events().await, FAILED);
    assert_eq!(j.record().ep_list, [1]);
    // the device's announce, right after its join, starts no interview (herdsman interviews in
    // `onDeviceJoined` alone)
    assert_eq!(j.interview_error().await, "Status 'NOT_ACTIVE'");
    j.sim.clear_faults();
    j.app.zigbee().interview(DEVICE, true).await.unwrap();
    j.end();
}

/// The basic attributes are "nice to have but not required": a device that answers none is
/// interviewed but unsupported, until it reports its model by itself (herdsman's
/// `updateGenBasic` on every read response and report of genBasic).
#[tokio::test(start_paused = true)]
async fn device_without_a_model_is_supported_once_it_reports_it() {
    let silent = to_device(Fault::NoAnswer)
        .cluster(BASIC)
        .global_command(READ)
        .always();
    let mut j = join("interview-model", power_strip(PLUG), vec![silent]).await;
    assert_eq!(j.interview_events().await, SUCCEEDED);
    let record = j.record();
    assert_eq!((&record.model_id, &record.manuf_name), (&None, &None));
    assert_eq!(record.ep_list, [1, 2, 3]);
    let definition = |d: &DeviceRecord| j.app.zigbee().definition_for(d).expect("generated");
    assert!(!definition(&record).is_supported());

    // ZCL report attributes: manufacturer name and model, as character strings
    let mut report = vec![0x18, 0x01, 0x0a];
    for (attribute, text) in [(4u8, "Shelly"), (5, "Power Strip")] {
        report.extend([attribute, 0x00, 0x42, u8::try_from(text.len()).unwrap()]);
        report.extend(text.as_bytes());
    }
    j.sim.send_from(
        SimIeee(PLUG),
        Outgoing {
            profile: 0x0104,
            cluster: BASIC,
            source_endpoint: 1,
            destination_endpoint: 1,
            payload: report,
        },
    );
    let record = wait_for(5, || Some(j.record()).filter(|d| d.model_id.is_some()))
        .await
        .expect("the reported model is stored");
    assert_eq!(record.manuf_name.as_deref(), Some("Shelly"));
    assert_eq!(definition(&record).model, "S4PL-00416EU");
    j.end();
}

/// A zone that doesn't take the enroll response: its state is read 20 times, then the
/// interview failed. Repeated, it enrolls.
#[tokio::test(start_paused = true)]
async fn interview_fails_when_the_ias_zone_does_not_enroll() {
    const ENROLL_RESPONSE: u8 = 0x00;
    let refused = to_device(Fault::Status(0x01))
        .cluster(IAS_ZONE)
        .command(ENROLL_RESPONSE)
        .always();
    let sensor = SimDevice::contact_sensor(SimIeee(PLUG));
    let mut j = join("interview-ias", sensor, vec![refused]).await;
    assert_eq!(j.interview_events().await, FAILED);
    assert!(j.sim.snapshot().ias_enrolled.is_empty());
    assert_eq!(
        j.interview_error().await,
        "Interview failed because of failed IAS enroll (zoneState didn't change \
         ('0x00124b0000000001')"
    );
    j.sim.clear_faults();
    j.app.zigbee().interview(DEVICE, true).await.unwrap();
    assert_eq!(j.sim.snapshot().ias_enrolled, [SimIeee(PLUG)]);
    j.end();
}

/// A model ID padded with NUL bytes is stored as the device sent it, as herdsman does, and
/// finds the definition that lists it so (herdsman-converters' ALCANTARA2).
#[tokio::test(start_paused = true)]
async fn a_padded_model_id_finds_its_definition() {
    const MODEL: &str = "ALCANTARA2 D1.00P1.01Z1.00\0\0\0\0\0\0";
    let mut radiator = SimDevice::plug(SimIeee(PLUG));
    let basic = radiator.endpoints[0].servers.get_mut(&BASIC).unwrap();
    basic.insert(0x0005, Value::string(MODEL));
    let mut j = join("interview-padded-model", radiator, vec![]).await;
    assert_eq!(j.interview_events().await, SUCCEEDED);
    let record = j.record();
    assert_eq!(record.model_id.as_deref(), Some(MODEL));
    let definition = (j.app.zigbee().definition_for(&record)).expect("a definition");
    assert_eq!(definition.model, "ALCANTARA2");
    j.end();
}
