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
