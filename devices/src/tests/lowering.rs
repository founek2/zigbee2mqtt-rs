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
