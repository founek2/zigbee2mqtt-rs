//! Derived actions lowered to the core set (`Action::lower`, step 11.4): what each stands for,
//! run through its continuation where it decides when it runs.

use serde_json::json;

use super::*;

/// Any definition: the lowered actions only read the device record.
fn definition(reg: &Registry) -> Arc<Definition> {
    reg.find(Some("LLC020"), None).expect("LLC020")
}

fn publish(key: &str) -> Action {
    Action::PublishState(data(json!({ key: true })))
}

/// The actions `action` lowers to and computes for `dev`.
fn lowered_for(reg: &Registry, dev: &DeviceRecord, action: &Action) -> Vec<Action> {
    let core = action.lower().expect("a derived action");
    device_actions(reg, &definition(reg), dev, &Payload::new(), &core)
}

#[test]
fn if_device_chooses_from_the_record() {
    let reg = registry();
    let action = Action::IfDevice {
        condition: DeviceCondition {
            manufacturer_names: vec!["Shelly".into()],
            ..Default::default()
        },
        actions: vec![publish("shelly")],
        otherwise: vec![publish("other")],
    };
    let shelly = DeviceRecord {
        manuf_name: Some("Shelly".into()),
        ..device("LLC020")
    };
    assert_eq!(lowered_for(&reg, &shelly, &action), [publish("shelly")]);
    assert_eq!(
        lowered_for(&reg, &device("LLC020"), &action),
        [publish("other")]
    );
}

/// stuckatprototype `whenClusterPresent`: a configure step runs as it is, endpoints and all,
/// for a device with the cluster on any endpoint, and not at all for one without it.
#[test]
fn when_cluster_present_runs_the_step_as_it_is() {
    let reg = registry();
    let step = Action::Zcl(ZclAction::read("msCO2", ["measuredValue"]));
    let ext = crate::extends::when_cluster_present(
        Extend {
            configure: vec![step.clone()],
            ..Extend::default()
        },
        0x040d,
    );
    let [action] = ext.configure.as_slice() else {
        panic!("one step: {:?}", ext.configure);
    };
    // the cluster on endpoint 2, not the first one
    let mut co2 = device("LLC020");
    co2.ep_list = vec![1, 2];
    co2.endpoint_mut(1).in_cluster_list = vec![0x0000];
    co2.endpoint_mut(2).in_cluster_list = vec![0x040d];
    assert_eq!(lowered_for(&reg, &co2, action), [step]);
    co2.endpoint_mut(2).in_cluster_list.clear();
    assert_eq!(lowered_for(&reg, &co2, action), []);
}

/// herdsman `firmwareSupportFeaturesVersion`: an unknown firmware or another model gets
/// `otherwise`.
#[test]
fn if_firmware_compares_the_build_id() {
    let reg = registry();
    let action = Action::IfFirmware {
        version: "2.0.0".into(),
        higher: true,
        model_id: Some("LLC020".into()),
        actions: vec![publish("new")],
        otherwise: vec![publish("old")],
    };
    let with = |sw: Option<&str>, model: &str| DeviceRecord {
        sw_build_id: sw.map(String::from),
        ..device(model)
    };
    let cases = [
        (Some("2.1.0"), "LLC020", "new"),
        (Some("2.0"), "LLC020", "new"),
        (Some("1.9.9"), "LLC020", "old"),
        (None, "LLC020", "old"),
        (Some("2.1.0"), "LCT015", "old"),
    ];
    for (sw, model, expected) in cases {
        let actions = lowered_for(&reg, &with(sw, model), &action);
        assert_eq!(actions, [publish(expected)], "{sw:?} {model}");
    }
}

/// herdsman `for (const ep of getEndpointsWithCluster(device, cluster, "input"))`: the
/// endpoints in order, requests without an endpoint sent to each; custom clusters by name.
#[test]
fn for_each_endpoint_runs_on_the_selected_endpoints() {
    let reg = registry();
    let def = reg
        .find(Some("GWA1201_TWO_WAY_SWITCH"), None)
        .expect("GWA1201");
    let dev = with_endpoints(
        device("GWA1201_TWO_WAY_SWITCH"),
        &[
            (1, &[0x0006], &[]),
            (2, &[0xfd79], &[0x0006]),
            (3, &[0x0006, 0xfd79], &[]),
        ],
    );
    let read = |cluster: &str| Action::Zcl(ZclAction::read(cluster, ["a"]));
    let lowered = |selector: EndpointSelector, actions: Vec<Action>| {
        let core = Action::ForEachEndpoint {
            endpoints: selector,
            actions,
        }
        .lower()
        .expect("derived");
        device_actions(&reg, &def, &dev, &Payload::new(), &core)
    };
    let on = |cluster: &str, ep: u8| read(cluster).with_default_endpoint(ep);
    assert_eq!(
        lowered(
            EndpointSelector::InputCluster("genOnOff".into()),
            vec![read("genOnOff"), read("genBasic").with_default_endpoint(9)]
        ),
        [
            on("genOnOff", 1),
            on("genBasic", 9),
            on("genOnOff", 3),
            on("genBasic", 9)
        ],
        "an endpoint given stays"
    );
    assert_eq!(
        lowered(
            EndpointSelector::InputCluster("gewissLed".into()),
            vec![read("gewissLed")]
        ),
        [on("gewissLed", 2), on("gewissLed", 3)]
    );
    assert_eq!(
        lowered(
            EndpointSelector::OutputCluster("genOnOff".into()),
            vec![read("genOnOff")]
        ),
        [on("genOnOff", 2)]
    );
    assert_eq!(
        lowered(
            EndpointSelector::FirstInputCluster("gewissLed".into()),
            vec![read("gewissLed")]
        ),
        [on("gewissLed", 2)]
    );
    assert_eq!(
        lowered(EndpointSelector::Ids(vec![3, 1, 7]), vec![read("genOnOff")]),
        [on("genOnOff", 1), on("genOnOff", 3)],
        "the device's endpoints, in its order"
    );
    // none: herdsman `getEndpointsWithCluster` throws; the first-endpoint loop runs nothing
    assert_eq!(
        lowered(
            EndpointSelector::InputCluster("seMetering".into()),
            vec![read("seMetering")]
        ),
        [Action::Fail(
            "Device 0x00158d0001234567 has no input cluster seMetering".into()
        )]
    );
    assert_eq!(
        lowered(
            EndpointSelector::FirstInputCluster("seMetering".into()),
            vec![read("seMetering")]
        ),
        []
    );
}

/// A group has no endpoints: it gets the actions once, as they are.
#[test]
fn for_each_endpoint_of_a_group_runs_once() {
    let reg = registry();
    let action = Action::ForEachEndpoint {
        endpoints: EndpointSelector::InputCluster("genOnOff".into()),
        actions: vec![publish("once")],
    };
    let core = action.lower().expect("derived");
    let situation = Situation {
        group: Some(5),
        ..Situation::default()
    };
    let def = definition(&reg);
    let result = resume_in(
        &reg,
        &def,
        &device("LLC020"),
        &Payload::new(),
        &core,
        &Payload::new(),
        situation,
    );
    assert_eq!(result.expect("group step").actions, [publish("once")]);
}

/// Runs `core` (a lowered action) for a group with `dev` as its member.
fn for_group(reg: &Registry, dev: &DeviceRecord, core: &Action, values: &Payload) -> SetResult {
    let situation = Situation {
        group: Some(5),
        ..Situation::default()
    };
    let def = definition(reg);
    resume_in(reg, &def, dev, &Payload::new(), core, values, situation).expect("group step")
}

/// The only action of `actions`, a [`ReadThen`] with a read.
fn the_read(actions: &[Action]) -> &Action {
    match actions {
        [read @ Action::ReadThen(r)] if r.read.is_some() => read,
        other => panic!("not one read: {other:?}"),
    }
}

/// herdsman-converters checking `(await entity.read(...)).attribute`: the read, then the
/// error unless the device answered the value. A group skips it.
#[test]
fn expect_read_fails_unless_the_value_was_read() {
    let reg = registry();
    let def = definition(&reg);
    let dev = device("LLC020");
    let action = Action::ExpectRead {
        action: Box::new(ZclAction::read("genBasic", ["powerSource"]).endpoint(Some(1))),
        attribute: "powerSource".into(),
        value: json!(1),
        error: "not mains powered".into(),
    };
    let actions = lowered_for(&reg, &dev, &action);
    let read = the_read(&actions);
    let check = |values: Json| continue_with(&reg, &def, &dev, json!({}), read, values);
    assert!(check(json!({"powerSource": 1})).is_ok());
    let e = check(json!({"powerSource": 3})).expect_err("another value");
    assert_eq!(e.to_string(), "not mains powered");
    assert!(check(json!({})).is_err(), "not answered");

    let core = action.lower().expect("derived");
    assert!(
        for_group(&reg, &dev, &core, &Payload::new())
            .actions
            .is_empty()
    );
}

/// The values read published as `state_property`; a group's read answers nothing to publish.
#[test]
fn read_result_publishes_the_values_read() {
    let reg = registry();
    let def = definition(&reg);
    let dev = device("LLC020");
    let action = |property: Option<&str>| Action::ReadResult {
        action: Box::new(ZclAction::read("genBasic", ["swBuildId"])),
        state_property: property.map(String::from),
    };
    let core = action(Some("build")).lower().expect("derived");
    let Action::ReadThen(r) = &core else {
        panic!("not a read: {core:?}");
    };
    assert_eq!(r.read, Some(ZclAction::read("genBasic", ["swBuildId"])));
    let values = json!({"swBuildId": "1.2"});
    let result = continue_with(&reg, &def, &dev, json!({}), &core, values.clone()).unwrap();
    let expected = Action::PublishState(data(json!({ "build": values })));
    assert_eq!(result.actions, [expected]);

    let without = action(None).lower().expect("derived");
    let result = continue_with(&reg, &def, &dev, json!({}), &without, values).unwrap();
    assert!(result.actions.is_empty(), "only logged");

    let grouped = for_group(&reg, &dev, &core, &Payload::new());
    assert!(grouped.actions.is_empty());
}

/// The reportable change in units scaled by the divisor / multiplier cached for the cluster;
/// unknown ones fail the step. A group skips it.
#[test]
fn scaled_reporting_uses_the_cached_divisor() {
    let reg = registry();
    let report = |change: Json| {
        ZclAction::configure_reporting(
            "haElectricalMeasurement",
            ReportingItem::new("activePower", 5, 3600, change),
        )
        .endpoint(Some(1))
    };
    let action = Action::ScaledReporting {
        divisor: "acPowerDivisor".into(),
        multiplier: "acPowerMultiplier".into(),
        action: Box::new(report(json!(5))),
    };
    let mut dev = with_endpoints(device("LLC020"), &[(1, &[0x0b04], &[])]);
    assert_eq!(
        lowered_for(&reg, &dev, &action),
        [Action::Fail(
            "haElectricalMeasurement/acPowerDivisor unknown, read it first".into()
        )]
    );
    dev.endpoint_mut(1).cache_attributes(
        "haElectricalMeasurement",
        &data(json!({"acPowerDivisor": 10, "acPowerMultiplier": 1})),
    );
    assert_eq!(
        lowered_for(&reg, &dev, &action),
        [Action::Zcl(report(json!(50)))]
    );

    let core = action.lower().expect("derived");
    assert!(
        for_group(&reg, &dev, &core, &Payload::new())
            .actions
            .is_empty()
    );
}

/// herdsman `readAttributesInBatches`: four at a time, a batch that doesn't answer them all
/// read again attribute by attribute, whose failures are only logged. A group skips it.
#[test]
fn read_in_batches_falls_back_to_single_reads() {
    let reg = registry();
    let def = definition(&reg);
    let dev = device("LLC020");
    let names = ["a", "b", "c", "d", "e"];
    let action = Action::ReadInBatches {
        endpoint: Some(1),
        cluster: "customClusterEwelink".into(),
        attributes: names.iter().map(ToString::to_string).collect(),
    };
    let read = |attrs: &[&str]| {
        Some(ZclAction::read("customClusterEwelink", attrs.iter().copied()).endpoint(Some(1)))
    };
    let actions = lowered_for(&reg, &dev, &action);
    let batches: Vec<(&Action, &[Action])> = (actions.iter())
        .map(|a| match a {
            Action::Try { actions, fallback } => (the_read(actions), &fallback[..]),
            other => panic!("not a batch: {other:?}"),
        })
        .collect();
    let [(first, singles), (second, rest)] = batches[..] else {
        panic!("not two batches: {actions:?}");
    };
    let Action::ReadThen(r) = first else {
        unreachable!()
    };
    assert_eq!(r.read, read(&names[..4]));
    let Action::ReadThen(r) = second else {
        unreachable!()
    };
    assert_eq!(r.read, read(&names[4..]));
    let run = |a: &Action, values: Json| continue_with(&reg, &def, &dev, json!({}), a, values);
    assert!(run(first, json!({"a": 1, "b": 2, "c": 3, "d": 4})).is_ok());
    assert!(
        run(first, json!({"a": 1, "b": 2, "c": 3})).is_err(),
        "one missing"
    );

    let singles: Vec<_> = (singles.iter().chain(rest))
        .map(|a| match a {
            Action::ReadThen(r) => {
                assert_eq!(r.on_failure, ReadFailure::Continue, "only logged");
                r.read.clone()
            }
            other => panic!("not a read: {other:?}"),
        })
        .collect();
    let expected: Vec<_> = names.iter().map(|n| read(&[n])).collect();
    assert_eq!(singles, expected);
    let single = &rest[0];
    assert!(
        run(single, json!({})).is_ok(),
        "a failure doesn't fail the step"
    );

    let core = action.lower().expect("derived");
    assert!(
        for_group(&reg, &dev, &core, &Payload::new())
            .actions
            .is_empty()
    );
}

/// herdsman-converters `ensureLumiIasEnrollment`: nothing when enrolled with the coordinator;
/// else the coordinator written as CIE address, the enroll response (success, zone 23), and
/// after 500 ms the zone must be enrolled. A group skips it.
#[test]
fn ias_enrollment_enrolls_and_checks() {
    let reg = registry();
    let def = definition(&reg);
    let dev = device("LLC020");
    let action = Action::EnsureIasEnrollment { endpoint: 1 };
    let immediate = ZclOptions::send_policy(protocol::zcl::SendPolicy::Immediate);
    let actions = lowered_for(&reg, &dev, &action);
    let first = the_read(&actions);
    let Action::ReadThen(r) = first else {
        unreachable!()
    };
    let state_read = ZclAction::read("ssIasZone", ["zoneState", "iasCieAddr"]).endpoint(Some(1));
    assert_eq!(r.read.as_ref(), Some(&state_read));
    assert_eq!(r.options, immediate);
    let run = |a: &Action, values: Json| continue_with(&reg, &def, &dev, json!({}), a, values);

    let coordinator = "0x00124b0011223344";
    let enrolled = json!({"zoneState": 1, "iasCieAddr": coordinator});
    assert!(run(first, enrolled.clone()).unwrap().actions.is_empty());

    let other = json!({"zoneState": 0, "iasCieAddr": "0x0000000000000000"});
    let steps = run(first, other.clone()).unwrap().actions;
    let [write, response, wait, check] = &steps[..] else {
        panic!("not an enrollment: {steps:?}");
    };
    let write_cie = ZclAction::write(
        "ssIasZone",
        vec![("iasCieAddr".into(), None, json!(coordinator))],
    );
    assert_eq!(
        write,
        &Action::WithOptions {
            options: immediate,
            action: Box::new(write_cie.endpoint(Some(1))),
        }
    );
    let Action::WithOptions {
        options,
        action: command,
    } = response
    else {
        panic!("not a command: {response:?}");
    };
    assert_eq!(options, &immediate);
    let ZclAction::Command(c) = &**command else {
        panic!("not a command: {command:?}");
    };
    assert_eq!(
        (
            c.endpoint,
            c.cluster.as_str(),
            c.id(),
            c.bytes(),
            c.disable_response
        ),
        (Some(1), "ssIasZone", Some(0), Some(&[0, 23][..]), true)
    );
    assert_eq!(wait, &Action::Wait { ms: 500 });
    assert!(run(check, enrolled).is_ok());
    let e = run(check, other).expect_err("not enrolled");
    assert_eq!(
        e.to_string(),
        "IAS enrollment failed; expected zoneState=1 and iasCieAddr=0x00124b0011223344, \
         got {\"zoneState\":0,\"iasCieAddr\":\"0x0000000000000000\"}"
    );

    let core = action.lower().expect("derived");
    assert!(
        for_group(&reg, &dev, &core, &Payload::new())
            .actions
            .is_empty()
    );
}

/// herdsman-converters `lumiOutageCountRestoreBindReporting` / `ikeaLight`'s `bulbOnEvent`:
/// the binds (unless only reporting) and reportings the database records, requested again
/// each on its own. A group skips it.
#[test]
fn restore_requests_the_recorded_binds_and_reportings() {
    use model::database::{BindRecord, BindTarget, ReportingRecord};
    let reg = registry();
    let coordinator = BindTarget::Endpoint {
        ieee: protocol::types::Ieee(0x0012_4b00_1122_3344),
        endpoint: 1,
    };
    let group = BindTarget::Group { id: 7 };
    let mut dev = with_endpoints(
        device("LLC020"),
        &[(1, &[0x0006, 0x0b04], &[]), (2, &[], &[])],
    );
    let ep = dev.endpoint_mut(1);
    for (cluster, target) in [(0x0006, &coordinator), (0x0005, &group)] {
        let target = target.clone();
        ep.record_bind(BindRecord { cluster, target }, false);
    }
    ep.record_reporting(ReportingRecord::new(0x0b04, 0x0505, 5, 300, json!(10)));
    let bind = |cluster: &str, to: &BindTarget| {
        Action::Optional(Box::new(Action::Zcl(ZclAction::Bind {
            endpoint: Some(1),
            cluster: cluster.into(),
            to: Some(to.clone()),
        })))
    };
    let report = Action::Optional(Box::new(Action::Zcl(
        ZclAction::configure_reporting(
            "haElectricalMeasurement",
            ReportingItem::new("rmsVoltage", 5, 300, json!(10)),
        )
        .endpoint(Some(1)),
    )));
    let all = Action::Restore(Restore::BindingsAndReporting);
    assert_eq!(
        lowered_for(&reg, &dev, &all),
        [
            bind("genOnOff", &coordinator),
            bind("genScenes", &group),
            report.clone()
        ]
    );
    // without Lumi's `try`: a failure ends it
    let reporting = Action::Restore(Restore::Reporting(None));
    let Action::Optional(request) = report else {
        unreachable!("an optional request");
    };
    assert_eq!(lowered_for(&reg, &dev, &reporting), [*request]);

    let core = all.lower().expect("derived");
    assert!(
        for_group(&reg, &dev, &core, &Payload::new())
            .actions
            .is_empty()
    );
}
