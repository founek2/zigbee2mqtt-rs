//! Light converters that await a read or a pause (step 11.3): `onLevel` when turning on with a
//! transition, the state after `brightness_move: stop`, the reads after color moves and steps.
//! Expected values from zigbee2mqtt's `test/extensions/publish.test.ts` and herdsman-converters'
//! `test/toZigbee.test.ts`, where their mocked `read` answers nothing (a failed read here).

use serde_json::{Value as Json, json};

use super::*;
use crate::{ConvertTarget, GroupMeta, GroupRead, ReadFailure};

/// zigbee2mqtt's `bulb_color` (Hue Go LLC020), with its own address: the light's memory
/// (herdsman `globalStore`) is per device and the registry shared.
fn bulb(ieee: u64) -> (Registry, Arc<Definition>, DeviceRecord) {
    let reg = registry();
    let dev = DeviceRecord {
        ieee_addr: protocol::types::Ieee(ieee),
        manuf_name: Some("Philips".into()),
        ..with_endpoints(device("LLC020"), &[(11, &[0, 6, 8, 768], &[])])
    };
    let def = reg.find_device(&dev).expect("LLC020");
    (reg, def, dev)
}

/// genLevelCtrl `moveToLevelWithOnOff` (`level`, `transtime`) with zigbee2mqtt's options.
fn move_with_on_off(level: u8, transtime: u16) -> (String, u8, Vec<u8>) {
    let [t0, t1] = transtime.to_le_bytes();
    ("genLevelCtrl".into(), 0x04, vec![level, t0, t1, 0, 0])
}

fn command(a: &Action) -> (String, u8, Vec<u8>) {
    let (cluster, id, payload) = command_of(a);
    (cluster.into(), id, payload.to_vec())
}

/// The `onLevel` read of a turn on, and its continuation's result for `values`.
fn on_level_read(
    (reg, def, dev): &(Registry, Arc<Definition>, DeviceRecord),
    state: Json,
    message: Json,
    values: Json,
) -> SetResult {
    let r = set_with(reg, def, dev, state.clone(), message, "state").unwrap();
    assert_eq!(r.actions.len(), 1, "{:?}", r.actions);
    let Action::ReadThen(read) = &r.actions[0] else {
        panic!("onLevel read expected: {:?}", r.actions);
    };
    assert_eq!(
        read.read,
        Some(ZclAction::read("genLevelCtrl", ["onLevel"])),
        "on the endpoint the /set goes to"
    );
    assert_eq!(read.on_failure, ReadFailure::Continue);
    assert!(r.state.is_empty(), "the state comes after the read");
    continue_with(reg, def, dev, state, &r.actions[0], values).unwrap()
}

fn unsupported(endpoint: u8) -> Action {
    Action::set_device_field(
        DeviceField::EntityMeta {
            endpoint,
            key: "onLevelSupported".into(),
        },
        false,
    )
}

/// "Should turn bulb on with full brightness when transition is used and no brightness is
/// known", "Should turn device on with on/off when transition is provided": no `onLevel`, so
/// the entity is marked and the light turns on at 254.
#[test]
fn turning_on_with_a_transition_reads_on_level() {
    let light = bulb(0x0017_8801_0000_0001);
    let r = on_level_read(
        &light,
        json!({}),
        json!({"state": "ON", "transition": 3}),
        json!({}),
    );
    assert_eq!(r.actions[0], unsupported(11));
    assert_eq!(command(&r.actions[1]), move_with_on_off(254, 30));
    assert_eq!(
        Json::Object(r.state),
        json!({"state": "ON", "brightness": 254})
    );

    // herdsman: OnLevel 255 (or `previous`) restores the brightness, another level is used
    let light = bulb(0x0017_8801_0000_0009);
    let r = on_level_read(
        &light,
        json!({"brightness": 77}),
        json!({"state": "ON", "transition": 1}),
        json!({"onLevel": 255}),
    );
    assert_eq!(r.actions.len(), 1, "supported: not marked");
    assert_eq!(command(&r.actions[0]), move_with_on_off(77, 10));
    let r = on_level_read(
        &light,
        json!({"brightness": 77}),
        json!({"state": "ON", "transition": 1}),
        json!({"onLevel": 100}),
    );
    assert_eq!(command(&r.actions[0]), move_with_on_off(100, 10));
    assert_eq!(r.state["brightness"], json!(100));
}

/// "When device is turned off and on with transition with report enabled it should restore
/// correct brightness", "... turned on WITHOUT transition it should restore the brightness".
#[test]
fn turning_on_after_a_transition_to_off_restores_the_brightness() {
    let light = bulb(0x0017_8801_0000_0002);
    let (reg, def, dev) = &light;
    let r = set_with(
        reg,
        def,
        dev,
        json!({"state": "ON", "brightness": 200}),
        json!({"state": "OFF", "transition": 3}),
        "state",
    )
    .unwrap();
    assert_eq!(command(&r.actions[0]), move_with_on_off(0, 30));
    assert_eq!(Json::Object(r.state), json!({"state": "OFF"}));
    // the bulb reported brightness 1 while dimming; on again, with a transition ...
    let r = on_level_read(
        &light,
        json!({"state": "OFF", "brightness": 1}),
        json!({"state": "ON", "transition": 3}),
        json!({}),
    );
    assert_eq!(command(&r.actions[1]), move_with_on_off(200, 30));
    assert_eq!(
        Json::Object(r.state),
        json!({"state": "ON", "brightness": 200})
    );

    // ... or without one: the read still comes, as the light was turned off with a transition
    set_with(
        reg,
        def,
        dev,
        json!({"state": "ON", "brightness": 200}),
        json!({"state": "OFF", "transition": 3}),
        "state",
    )
    .unwrap();
    let r = on_level_read(
        &light,
        json!({"state": "OFF", "brightness": 200}),
        json!({"state": "ON"}),
        json!({}),
    );
    assert_eq!(command(&r.actions[1]), move_with_on_off(200, 0));
}

/// "Should restore brightness when its turned off without transition and is turned on with";
/// "... Z2M is restarted and turned on again" (no memory: the state's brightness).
#[test]
fn the_brightness_comes_from_memory_else_from_the_state() {
    let light = bulb(0x0017_8801_0000_0003);
    let (reg, def, dev) = &light;
    set_with(
        reg,
        def,
        dev,
        json!({"state": "ON", "brightness": 123}),
        json!({"state": "OFF"}),
        "state",
    )
    .unwrap();
    let r = on_level_read(
        &light,
        json!({"state": "OFF", "brightness": 123}),
        json!({"state": "ON", "transition": 1.0}),
        json!({}),
    );
    assert_eq!(command(&r.actions[1]), move_with_on_off(123, 10));

    let light = bulb(0x0017_8801_0000_0004);
    let r = on_level_read(
        &light,
        json!({"state": "ON", "brightness": 20}),
        json!({"state": "ON", "transition": 1.0}),
        json!({}),
    );
    assert_eq!(command(&r.actions[1]), move_with_on_off(20, 10));
}

/// No read when `level_config.on_level` gives the level, or the endpoint's meta says
/// `onLevelSupported: false` (herdsman-converters' toZigbee test "Flow with device having
/// moveToLevelWithOnOffDisable=true and noOffTransitionWhenOff=true").
#[test]
fn no_read_when_the_level_is_known_or_unsupported() {
    let (reg, def, dev) = bulb(0x0017_8801_0000_0005);
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({"level_config": {"on_level": 50}}),
        json!({"state": "ON", "transition": 1}),
        "state",
    )
    .unwrap();
    assert_eq!(r.actions.len(), 1);
    assert_eq!(command(&r.actions[0]), move_with_on_off(50, 10));

    let mut dev = tuya_device("CK-BL702-AL-01(7009_Z102LG03-1)", "eWeLink");
    dev.endpoint_mut(1).meta = data(json!({"onLevelSupported": false}));
    let def = reg.find_device(&dev).expect("CK-BL702-AL-01");
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({"state": "OFF"}),
        json!({"state": "ON", "transition": 1.0}),
        "state",
    )
    .unwrap();
    assert_eq!(r.actions.len(), 2, "{:?}", r.actions);
    assert_eq!(
        command(&r.actions[0]),
        ("genLevelCtrl".into(), 0x00, vec![254, 10, 0, 0, 0]),
        "moveToLevel"
    );
    assert_eq!(command(&r.actions[1]), ("genOnOff".into(), 0x01, vec![]));
}

/// A group's `onLevelSupported` is the group's meta.
#[test]
fn a_group_reads_its_own_meta() {
    let (reg, def, dev) = bulb(0x0017_8801_0000_0006);
    let dev = Arc::new(dev);
    let state = data(json!({"state": "OFF"}));
    let message = data(json!({"state": "ON", "transition": 1}));
    let run = |group: &GroupMeta| {
        let set = Meta::new(&def, &dev, reg.store(), &EMPTY, &state)
            .for_set(&message)
            .with_target(ConvertTarget::Group(group));
        let index = reg.find_converter(&def, "state").expect("converter");
        reg.run_set(&def, index, "state", &json!("ON"), &set)
            .unwrap()
    };
    let unmarked = GroupMeta {
        id: 3,
        ..Default::default()
    };
    let r = run(&unmarked);
    let Action::ReadThen(read) = &r.actions[0] else {
        panic!("onLevel read expected: {:?}", r.actions);
    };
    assert_eq!(
        read.group,
        GroupRead::Multicast,
        "group.read answers nothing"
    );
    let marked = GroupMeta {
        meta: data(json!({"onLevelSupported": false})),
        ..unmarked
    };
    let r = run(&marked);
    assert_eq!(command(&r.actions[0]), move_with_on_off(254, 10));
}

/// `light_brightness_move` stop: Stop, `await utils.sleep(500)`, then `onOff` and
/// `currentLevel` read from the light (a group's first member) give the state.
#[test]
fn brightness_move_stop_reads_the_state() {
    let (reg, def, dev) = bulb(0x0017_8801_0000_0007);
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"brightness_move": "stop"}),
        "brightness_move",
    )
    .unwrap();
    assert_eq!(command(&r.actions[0]).1, 0x03, "stop");
    assert_eq!(r.actions[1], Action::Wait { ms: 500 });
    let Action::ReadThen(on_off) = &r.actions[2] else {
        panic!("{:?}", r.actions);
    };
    assert_eq!(on_off.read, Some(ZclAction::read("genOnOff", ["onOff"])));
    assert_eq!(
        (on_off.group, on_off.on_failure),
        (GroupRead::Member, ReadFailure::Fail)
    );
    let r2 = continue_with(
        &reg,
        &def,
        &dev,
        json!({}),
        &r.actions[2],
        json!({"onOff": 0}),
    )
    .unwrap();
    let Action::ReadThen(level) = &r2.actions[0] else {
        panic!("{:?}", r2.actions);
    };
    assert_eq!(
        level.read,
        Some(ZclAction::read("genLevelCtrl", ["currentLevel"]))
    );
    assert_eq!(level.group, GroupRead::Member);
    let r3 = continue_with(
        &reg,
        &def,
        &dev,
        json!({}),
        &r2.actions[0],
        json!({"currentLevel": 100}),
    )
    .unwrap();
    assert_eq!(
        Json::Object(r3.state),
        json!({"brightness": 100, "state": "OFF"})
    );
}

/// The color moves' stop and the steps: the command, `await utils.sleep(..)`, a read of the
/// light (a group's first member) whose answer is published like a report.
#[test]
fn color_moves_and_steps_wait_and_read() {
    let (reg, def, dev) = bulb(0x0017_8801_0000_0008);
    let cases = [
        (
            json!({"color_temp_move": "stop"}),
            "color_temp_move",
            100,
            vec!["colorTemperature", "colorMode"],
        ),
        (
            json!({"color_temp_step": 20, "transition": 1}),
            "color_temp_step",
            1100,
            vec!["colorTemperature"],
        ),
        (
            json!({"hue_move": "stop"}),
            "hue_move",
            100,
            vec!["currentHue", "colorMode"],
        ),
        (
            json!({"saturation_step": 5}),
            "saturation_step",
            100,
            vec!["currentSaturation", "colorMode"],
        ),
    ];
    for (message, key, ms, attributes) in cases {
        let r = set_with(&reg, &def, &dev, json!({}), message, key).unwrap();
        assert_eq!(r.actions.len(), 3, "{key}: {:?}", r.actions);
        assert_eq!(r.actions[1], Action::Wait { ms }, "{key}");
        let Action::ReadThen(read) = &r.actions[2] else {
            panic!("{key}: {:?}", r.actions);
        };
        assert_eq!(
            read.read,
            Some(ZclAction::read("lightingColorCtrl", attributes)),
            "{key}"
        );
        assert_eq!(
            (read.group, read.on_failure),
            (GroupRead::Member, ReadFailure::Fail)
        );
    }
}
