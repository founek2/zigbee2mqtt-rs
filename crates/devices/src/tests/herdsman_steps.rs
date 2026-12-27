//! What goes on over several messages, checked against the `steps` of a fixture
//! (`fixtures/<name>.spec.json`, recorded like those of [`super::herdsman_fixtures`]): `/set`s,
//! messages, events, options and polls one after another on one [`Live`] device, what each gave
//! and sent with herdsman-converters 26.139.0.

use model::database::{BindRecord, BindTarget, ReportingRecord};
use protocol::types::Ieee;
use serde_json::{Value as Json, json};

use super::herdsman_fixtures::{action_json, big_ints, message_of, same};
use super::live::{Answer, Failed, Live};
use super::*;
use crate::utils::{advance_clock, freeze_clock, rewind_clock, seed_random};

/// The time of the first step of a device (`START` of the recorder's lib/steps.js).
const STEPS_START: u64 = 2_000_000_000_000;

/// The device of a fixture's `steps`, with its `endpoints`.
fn device_of_steps(spec: &Json) -> DeviceRecord {
    let mut dev = DeviceRecord {
        ieee_addr: Ieee(0x54ef_4410_0065_4321),
        app_version: spec["app_version"].as_u64(),
        sw_build_id: spec["sw_build_id"].as_str().map(Into::into),
        hw_version: spec["hw_version"].as_u64(),
        manuf_name: spec["manufacturer"].as_str().map(Into::into),
        ..device(spec["model_id"].as_str().expect("model_id"))
    };
    if let Some(t) = spec.get("device_type") {
        dev.device_type = serde_json::from_value(t.clone()).expect("a device type");
    }
    dev.ep_list.clear();
    for (id, endpoint) in spec["endpoints"].as_object().expect("endpoints") {
        let id = id.parse().expect("an endpoint");
        dev.ep_list.push(id);
        let list = |key: &str| -> Vec<u16> {
            serde_json::from_value(endpoint[key].clone()).unwrap_or_default()
        };
        let record = dev.endpoint_mut(id);
        record.in_cluster_list = list("clusters");
        record.out_cluster_list = list("outputs");
        for (cluster, values) in endpoint["attributes"].as_object().into_iter().flatten() {
            record.cache_attributes(cluster, &data(values.clone()));
        }
        record.binds = (list("binds").into_iter())
            .map(|cluster| BindRecord {
                cluster,
                target: BindTarget::Endpoint {
                    ieee: Ieee(0),
                    endpoint: 1,
                },
            })
            .collect();
        record.configured_reportings = (endpoint["reportings"].as_array().into_iter().flatten())
            .map(|r| {
                let int = |key: &str| u16::try_from(r[key].as_u64().expect(key)).expect(key);
                let code = r["code"].as_u64().map(|c| u16::try_from(c).expect("code"));
                ReportingRecord::new(
                    int("cluster"),
                    int("attribute"),
                    int("min"),
                    int("max"),
                    r["change"].clone(),
                )
                .with_manufacturer_code(code)
            })
            .collect();
    }
    dev
}

/// How the device answers the requests of a step.
fn answers_of(step: &Json) -> impl Iterator<Item = Answer> {
    let answers = step["answers"].as_array().into_iter().flatten();
    answers.map(|answer| match answer["error"].as_str() {
        Some(error) => Err(Failed(
            error.to_string().leak(),
            answer["status"]
                .as_u64()
                .map(|s| u8::try_from(s).expect("status")),
        )),
        None => Ok(answer.clone()),
    })
}

/// Runs a step: what it gives, as the recorder has it.
/// `start`: the device's endpoints and model ID before the first step.
fn run_step(live: &mut Live, step: &Json, start: &(Vec<u8>, Option<String>)) -> Json {
    let (endpoints, model_id) = start;
    advance_clock(step["after"].as_u64().unwrap_or(0));
    live.answers = answers_of(step).collect();
    let mut out = json!({});
    let key = step["key"].as_str().unwrap_or_default();
    let result = match step["do"].as_str().expect("do") {
        "configure" => live.configure().map(|()| json!({})),
        "set" => match step.get("message") {
            Some(message) => live.set_in(key, message.clone()),
            None => live.set(key, step["value"].clone()),
        },
        "get" => live.get(key).map(|()| json!({})),
        "receive" => Ok({
            let tsn = live.next_tsn();
            live.receive(&ZclMessage {
                tsn,
                ..message_of(step, "attributeReport")
            })
        }),
        "event" => {
            live.event(match step["event"].as_str().expect("event") {
                "start" => DeviceEvent::Start,
                "announce" => DeviceEvent::Announce,
                "joined" => DeviceEvent::Joined,
                "network_address" => DeviceEvent::NetworkAddressChanged,
                "interviewed" => DeviceEvent::InterviewSuccessful,
                other => panic!("event {other}"),
            });
            Ok(json!({}))
        }
        "options" => {
            live.options_changed(step["options"].clone());
            Ok(json!({}))
        }
        "poll" => {
            let index = step["index"].as_u64().unwrap_or(0);
            live.poll(usize::try_from(index).expect("index"));
            Ok(json!({}))
        }
        "timer" => {
            let index = usize::try_from(step["index"].as_u64().unwrap_or(0)).expect("index");
            match live.timers().get(index).map(|t| t.0.to_string()) {
                Some(key) => {
                    live.fire(&key);
                    Ok(json!({}))
                }
                None => Err(anyhow::anyhow!("no pending timer number {index}")),
            }
        }
        "exposes" => {
            out["exposes"] = json!(live.def.exposes_for_with(Some(&live.dev), &live.options));
            Ok(json!({}))
        }
        other => panic!("step {other}"),
    };
    match result {
        _ if out.get("exposes").is_some() => {}
        Ok(state) => out["state"] = state,
        Err(e) => out["error"] = json!(format!("{e:#}")),
    }
    out["actions"] = sent_by(live);
    let published = live.published();
    if !published.is_empty() {
        out["published"] = json!(published);
    }
    let saved = live.saved();
    if !saved.is_empty() {
        out["saved"] = json!(saved);
    }
    let changed = std::mem::take(&mut live.exposes_changed);
    if changed > 0 {
        out["exposes_changed"] = json!(changed);
    }
    out["meta"] = Json::Object(live.dev.meta.clone());
    if live.dev.ep_list != *endpoints {
        out["endpoints"] = json!(live.dev.ep_list);
    }
    if let Some(id) = &live.dev.sw_build_id {
        out["sw_build_id"] = json!(id);
    }
    // a converter that sets the model ID (Livolo's)
    if live.dev.model_id != *model_id {
        out["model_id"] = json!(live.dev.model_id);
    }
    out
}

/// The requests of a step with their endpoints.
fn sent_by(live: &mut Live) -> Json {
    (live.requests().iter())
        .map(|request| {
            let target = match request {
                Action::Zcl(request) => Some(request.target()),
                Action::WithOptions { action, .. } => Some(action.target()),
                _ => None,
            };
            // a request without one goes to the first endpoint with its cluster, as in the core
            let endpoint = match (request, target) {
                (Action::RecordBinding { endpoint, .. }, _) => Some(*endpoint),
                (_, Some((_, Some(endpoint)))) => Some(endpoint),
                (_, Some((cluster, None))) => (live.def.clusters().resolve_cluster(cluster))
                    .and_then(|id| live.dev.endpoint_with_input_cluster(id)),
                _ => None,
            };
            let mut json = action_json(&live.def, request, false);
            // an attribute herdsman reads by ID (`[0x8803]`) is a number in its recording
            let is_read = json.get("read").is_some();
            if let Some(attributes) = json.get_mut("attributes").and_then(Json::as_array_mut)
                && is_read
            {
                for a in attributes {
                    if let Some(id) = a.as_str().and_then(|a| a.parse::<u16>().ok()) {
                        *a = json!(id);
                    }
                }
            }
            // the interview is of the device
            if !matches!(request, Action::Interview { .. }) {
                json["endpoint"] = json!(endpoint.unwrap_or(live.dev.ep_list[0]));
            }
            json
        })
        .collect()
}

/// A `report` of several attributes as one of each, other actions as they are.
fn one_record_each(action: &Json) -> Vec<Json> {
    let Some(items) = action["items"].as_array() else {
        return vec![action.clone()];
    };
    let one = |item: &Json| {
        let mut action = action.clone();
        action["items"] = json!([item]);
        action
    };
    items.iter().map(one).collect()
}

/// What differs between two runs: the random bytes of a W100's frame, the local time it
/// publishes, and the milliseconds of the time a CCTFR6400's boost ends. Reportings configured in
/// one frame are as one frame each (the meters' are sent like that).
fn settled(step: &Json) -> Json {
    let mut step = step.clone();
    if let Some(end) = step.pointer_mut("/meta/cctfr6400BoostEndTime") {
        *end = json!(end.as_u64().map(|ms| ms / 1000));
    }
    for action in step["actions"].as_array_mut().into_iter().flatten() {
        let frame = action.pointer_mut("/attributes/65522/value");
        if let Some(frame) = frame.and_then(Json::as_array_mut)
            && frame.get(9..11) == Some(&[json!(0x68), json!(0x91)])
        {
            frame[11..13].fill(json!(0));
        }
    }
    if let Some(actions) = step["actions"].as_array_mut() {
        *actions = (actions.iter()).flat_map(one_record_each).collect();
    }
    if let Some(Json::String(text)) = step.pointer_mut("/state/PMTSD_from_W100_Data") {
        text.replace_range(..19, "");
    }
    step
}

/// Every step of the fixture's devices gives what it gave with herdsman. The fixtures are
/// recorded with `TZ=UTC`, so the local time is UTC's here too.
fn replay_steps(fixture: &str) {
    let failures = model::util::with_utc_offset(0, || replay_devices(fixture));
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// What differs from the fixture, step by step.
fn replay_devices(fixture: &str) -> Vec<String> {
    let fixture: Vec<Json> = serde_json::from_str(fixture).expect("fixture");
    let mut failures = vec![];
    for device in fixture.into_iter().map(big_ints) {
        let mut live = Live::new(device_of_steps(&device));
        let start = (live.dev.ep_list.clone(), live.dev.model_id.clone());
        assert_eq!(live.def.model, device["model"]);
        freeze_clock(STEPS_START);
        seed_random();
        for (i, step) in (device["steps"].as_array().expect("steps").iter()).enumerate() {
            let got = settled(&run_step(&mut live, step, &start));
            // what failed without failing the step (a responder, a hook), to tell why
            let warnings = live.warnings();
            let mut expected = settled(&step["expected"]);
            // a deliberate difference the spec gives, field by field (`{"exposes_changed": 1}`)
            for (k, v) in step["differs"].as_object().into_iter().flatten() {
                expected[k] = v.clone();
            }
            if !same(&live.def, &got, &expected) {
                let model = &live.def.model;
                failures.push(format!(
                    "{model} step {i} {step}\n  got {got}\n  logged {warnings:?}"
                ));
            }
        }
        rewind_clock();
    }
    failures
}

#[test]
fn aqara_goes_on_as_with_herdsman() {
    replay_steps(include_str!("fixtures/aqara_steps.json"));
}

#[test]
fn schneider_goes_on_as_with_herdsman() {
    replay_steps(include_str!("fixtures/schneider_steps.json"));
}

#[test]
fn d2g_vendors_go_on_as_with_herdsman() {
    replay_steps(include_str!("fixtures/d2g_steps.json"));
}

/// Ubisys: the structured writes of the device setup (templates in chunks), the LD6's outputs
/// and lights, the J1's calibration, the default bindings and the firmware check.
#[test]
fn ubisys_goes_on_as_with_herdsman() {
    replay_steps(include_str!("fixtures/ubisys_steps.json"));
}

/// D3: Candeo's switch type and minimum brightness, the rotary dimmer pro's knob and its endpoint
/// 3 removed, the fused spur's child lock; Yandex's re-interview on `deviceAnnounce` (to group 1
/// until a configure) and its set commands per endpoint; Third Reality's scale, soil moisture
/// and filter sensors.
#[test]
fn d3_vendors_go_on_as_with_herdsman() {
    replay_steps(include_str!("fixtures/d3_steps.json"));
}

/// D4: SmartThings' accelerometer axes, Centralite's restored brightness, ShinaSystem's people
/// counter, smoke alarm and CT direction, the DIYRuZ keypads and settings, the Zemismart switch
/// that times its cover position, and the Aurora rotary dimmers that reconfigure their
/// reporting on `deviceAnnounce`.
#[test]
fn d4_vendors_go_on_as_with_herdsman() {
    replay_steps(include_str!("fixtures/d4_steps.json"));
}

/// D4, the rest: PushOk's player and valve, the RAMSES bridge, Imhotep's thermostats (BRI4P per
/// endpoint), NodOn's wired input self-bind that follows an option, its IR blaster, 3-phase meter
/// and valve, Niko's connectable switches, the MakeDIY gate controller and the ACW02 air
/// conditioner controller.
#[test]
fn d4b_vendors_go_on_as_with_herdsman() {
    replay_steps(include_str!("fixtures/d4b_steps.json"));
}

/// D4, chunk 2: the ptvo.switch firmware, whose endpoints and exposes follow its endpoints and
/// the configuration text configure reads; the AirWick dispenser's retries and clock sync; the
/// EasyIoT text-to-speech converter's GB2312 frames.
#[test]
fn d4c_vendors_go_on_as_with_herdsman() {
    replay_steps(include_str!("fixtures/d4c_steps.json"));
}

/// D4, Sber: the wall switches' cover mode chosen at configure from endpoint 3's
/// `deviceEnabled` (and the exposes following `device.meta`), their LED, relay and cover
/// converters, the socket's emergency bits and meter, and the thermostat's weekly schedule.
#[test]
fn d4d_vendors_go_on_as_with_herdsman() {
    replay_steps(include_str!("fixtures/d4d_steps.json"));
}

/// B4, Intelbras IFR 7001: the encrypted session (base and session keys, AES-128-ECB with
/// `node:crypto`'s random values seeded alike), lock and volume, and the credential enrollment
/// and deletion with their replies, cancel, timeout and the renegotiation that interrupts them.
#[test]
fn d4e_vendors_go_on_as_with_herdsman() {
    replay_steps(include_str!("fixtures/d4e_steps.json"));
}

/// D4, Livolo's TI0001 definitions: the reports of frame type 2 and the old switches' malformed
/// reads (`raw` messages), the writes and read responses with reserved bits, sequence number
/// 0xe9 and Livolo's data types, the model ID a frame after the interview names, the poll.
#[test]
fn d4f_vendors_go_on_as_with_herdsman() {
    replay_steps(include_str!("fixtures/d4f_steps.json"));
}

/// D5: the long tail. The LEDVANCE meters' divisor reporting, the Control4 SR260's text frames
/// and controller identity, MiBoxer's zone-aware actions and their zone setup, the NYCE IAS
/// enrollment, the NodOn pilot wire of ADEO and VAV, Ariston's ignored `runningMode`, ...
#[test]
fn d5_vendors_go_on_as_with_herdsman() {
    replay_steps(include_str!("fixtures/d5_steps.json"));
}
