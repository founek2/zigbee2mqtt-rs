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
    let report = |change: Json| ZclAction::ConfigureReporting {
        endpoint: Some(1),
        cluster: "haElectricalMeasurement".into(),
        attribute: "activePower".into(),
        min: 5,
        max: 3600,
        change,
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
