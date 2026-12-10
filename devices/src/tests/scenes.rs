//! herdsman-converters' scene converters. The expected frames, states and errors are the ones
//! herdsman-converters 26.125 produces for the same values (its `tz.scene_*` run on a mock
//! endpoint, the commands encoded by zigbee-herdsman).

use serde_json::json;

use super::*;
use crate::{
    Action, ConvertTarget, DefinitionFlags, GroupMemberMeta, GroupMeta, SceneChange, SceneState,
    ZclAction,
};
use model::database::{EndpointRecord, SceneKey};

/// `convertSet` of `key` for `dev` addressed to `target`.
fn convert(
    dev: &DeviceRecord,
    target: ConvertTarget,
    state: Json,
    key: &str,
    value: Json,
) -> anyhow::Result<SetResult> {
    let reg = registry();
    let def = reg.find_device(dev).expect("definition");
    let (state, message) = (data(state), data(json!({ key: value.clone() })));
    let options = Payload::new();
    let dev = &Arc::new(dev.test_copy());
    let meta = Meta::new(&def, dev, reg.store(), &options, &state)
        .for_set(&message)
        .with_target(target);
    let index = reg.find_converter(&def, key).expect("converter");
    Ok(reg.run_set(&def, index, key, &value, &meta)?)
}

fn set(model: &str, key: &str, value: Json) -> anyhow::Result<Vec<Action>> {
    let dev = with_endpoint(device(model), json!({}));
    convert(
        &dev,
        ConvertTarget::Endpoint(Some(1)),
        json!({}),
        key,
        value,
    )
    .map(|r| r.actions)
}

/// The device with endpoint 1 having `meta`.
fn with_endpoint(mut dev: DeviceRecord, meta: Json) -> DeviceRecord {
    let ep: EndpointRecord =
        serde_json::from_value(json!({"epId": 1, "meta": meta})).expect("endpoint");
    dev.endpoints.insert(1, ep);
    dev.ep_list = vec![1];
    dev
}

/// The command name's ID, the payload and the accepted statuses of a (checked) command.
fn frame(a: &Action) -> (u8, Vec<u8>, Vec<u8>) {
    let (c, accept) = match a {
        Action::ExpectStatus {
            command, accept, ..
        } => (command.as_ref(), accept.clone()),
        Action::Zcl(ZclAction::Command(c)) => (c, vec![]),
        other => panic!("not a command: {other:?}"),
    };
    assert_eq!(c.cluster, "genScenes");
    let id = c.id().expect("by ID");
    (id, c.bytes().expect("encoded").to_vec(), accept)
}

fn saved(a: &Action) -> (Option<u8>, SceneKey, Option<String>, Json) {
    let Action::Scene {
        endpoint,
        change: SceneChange::Save { key, name, state },
    } = a
    else {
        panic!("not a saved scene: {a:?}");
    };
    let state = match state {
        SceneState::Given(s) => Json::Object(s.clone()),
        SceneState::Current => json!("current"),
    };
    (*endpoint, *key, name.clone(), state)
}

const REMOVE: u8 = 0x02;
const ADD: u8 = 0x00;
const ENHANCED_ADD: u8 = 0x40;

#[test]
fn scene_add_removes_then_adds_with_the_extension_fields() {
    let actions = set(
        "ZBEK-37",
        "scene_add",
        json!({"ID": 3, "name": "Evening", "state": "on", "brightness": 200, "color_temp": 300,
               "transition": 1}),
    )
    .unwrap();
    assert_eq!(
        frame(&actions[0]),
        (REMOVE, vec![0, 0, 3], vec![0, 133, 139])
    );
    assert_eq!(
        frame(&actions[1]),
        (
            ADD,
            vec![
                0, 0, 3, 1, 0, 0, 6, 0, 1, 1, 8, 0, 1, 200, 0, 3, 4, 75, 106, 59, 101
            ],
            vec![0]
        )
    );
    assert_eq!(
        saved(&actions[2]),
        (
            Some(1),
            SceneKey {
                scene_id: 3,
                group_id: 0
            },
            Some("Evening".into()),
            json!({"state": "ON", "brightness": 200, "color_mode": "color_temp", "color_temp": 300})
        )
    );
}

#[test]
fn scene_add_colors() {
    // supportsEnhancedHue: the enhanced hue field set; a fractional transition: enhancedAdd
    let actions = set(
        "ZBEK-37",
        "scene_add",
        json!({"ID": 4, "color": {"hue": 120, "saturation": 50}, "transition": 0.5}),
    )
    .unwrap();
    assert_eq!(
        frame(&actions[1]).1,
        [
            0, 0, 4, 5, 0, 0, 0, 3, 13, 0, 0, 0, 0, 85, 85, 127, 0, 0, 0, 0, 0, 0
        ]
    );
    assert_eq!(frame(&actions[1]).0, ENHANCED_ADD);
    assert_eq!(
        saved(&actions[2]).3,
        json!({"color_mode": "hs", "color": {"hue": 120, "saturation": 50}})
    );
    // without enhanced hue: hsv as xy; color given as JSON text
    let actions = set(
        "IM-Z3.0-RGBW",
        "scene_add",
        json!({"ID": 6, "color": {"h": 240, "s": 100}}),
    );
    let actions = actions.unwrap();
    assert_eq!(
        frame(&actions[1]).1,
        [0, 0, 6, 0, 0, 0, 0, 3, 4, 176, 34, 53, 10]
    );
    assert_eq!(
        saved(&actions[2]).3,
        json!({"color_mode": "hs", "color": {"hue": 240, "saturation": 100}})
    );
    let actions = set(
        "IM-Z3.0-RGBW",
        "scene_add",
        json!({"ID": 5, "color": "{\"x\":0.3,\"y\":0.4}"}),
    )
    .unwrap();
    assert_eq!(
        frame(&actions[1]).1,
        [0, 0, 5, 0, 0, 0, 0, 3, 4, 205, 76, 102, 102]
    );
    assert_eq!(
        saved(&actions[2]).3,
        json!({"color_mode": "xy", "color": {"x": 0.3, "y": 0.4}})
    );
}

#[test]
fn scene_add_inverted_cover_and_clamped_color_temp() {
    // coverInverted
    let actions = set("ZB-ERSM-01", "scene_add", json!({"ID": 7, "position": 30})).unwrap();
    assert_eq!(frame(&actions[1]).1, [0, 0, 7, 0, 0, 0, 2, 1, 1, 70]);
    // the color temperature range of the endpoint
    let mut dev = with_endpoint(device("ZBEK-37"), json!({}));
    if let Some(ep) = dev.endpoints.get_mut(&1) {
        ep.clusters = serde_json::from_value(json!({"lightingColorCtrl": {"attributes":
            {"colorTempPhysicalMin": 153, "colorTempPhysicalMax": 370}}}))
        .unwrap();
    }
    let actions = convert(
        &dev,
        ConvertTarget::Endpoint(Some(1)),
        json!({}),
        "scene_add",
        json!({"ID": 8, "color_temp": 600}),
    )
    .unwrap()
    .actions;
    assert_eq!(
        frame(&actions[1]).1,
        [0, 0, 8, 0, 0, 0, 0, 3, 4, 185, 117, 29, 105]
    );
    assert_eq!(
        saved(&actions[2]).3,
        json!({"color_mode": "color_temp", "color_temp": 370})
    );
}

#[test]
fn scene_errors_are_herdsman_converters_ones() {
    let err = |key: &str, value: Json| set("ZBEK-37", key, value).unwrap_err().to_string();
    assert_eq!(
        err("scene_add", json!({"ID": 0, "state": "ON"})),
        "Scene ID 0 cannot be used with group ID 0 (reserved)."
    );
    assert_eq!(
        err("scene_store", json!(0)),
        "Scene ID 0 cannot be used with group ID 0 (reserved)."
    );
    assert_eq!(
        err(
            "scene_add",
            json!({"ID": 1, "color": {"x": 0.1, "y": 0.2}, "color_temp": 200})
        ),
        "Don't specify both 'color_temp' and 'color'"
    );
    assert_eq!(
        err("scene_rename", json!({"ID": 1, "name": "x"})),
        "No such scene in device meta data"
    );
    // the status checks of the device's answers
    let actions = set("ZBEK-37", "scene_remove", json!(2)).unwrap();
    let Action::ExpectStatus { error, accept, .. } = &actions[0] else {
        panic!("{actions:?}");
    };
    assert_eq!(
        (error.as_str(), accept.as_slice()),
        ("Scene remove not successful", &[0][..])
    );
}

#[test]
fn scene_store_recall_remove() {
    let actions = set(
        "ZBEK-37",
        "scene_store",
        json!({"ID": 2, "name": "A", "group_id": 5}),
    )
    .unwrap();
    assert_eq!(frame(&actions[0]), (0x04, vec![5, 0, 2], vec![0]));
    assert_eq!(
        saved(&actions[1]),
        (
            Some(1),
            SceneKey {
                scene_id: 2,
                group_id: 5
            },
            Some("A".into()),
            json!("current")
        )
    );
    // recall waits for nothing, an unknown scene restores nothing
    let actions = set("ZBEK-37", "scene_recall", json!(2)).unwrap();
    assert_eq!(frame(&actions[0]), (0x05, vec![0, 0, 2, 255, 255], vec![]));
    assert_eq!(actions.len(), 1);
    let actions = set("ZBEK-37", "scene_remove_all", json!("x")).unwrap();
    assert_eq!(frame(&actions[0]), (0x03, vec![0, 0], vec![0]));
    assert_eq!(
        actions[1],
        Action::Scene {
            endpoint: Some(1),
            change: SceneChange::Delete(None)
        }
    );
}

#[test]
fn recalled_state_gets_color_mode_and_synced_colors() {
    let recall = |scene: Json, state: Json| {
        let dev = with_endpoint(
            device("ZBEK-37"),
            json!({"scenes": {"2_0": {"state": scene}}}),
        );
        let r = convert(
            &dev,
            ConvertTarget::Endpoint(Some(1)),
            state,
            "scene_recall",
            json!(2),
        );
        Json::Object(r.unwrap().state)
    };
    assert_eq!(
        recall(
            json!({"state": "ON", "color_temp": 300}),
            json!({"color": {"x": 0.1, "y": 0.2}})
        ),
        json!({"state": "ON", "color_temp": 300, "color_mode": "color_temp",
               "color": {"x": 0.4152, "y": 0.3954}})
    );
    assert_eq!(
        recall(
            json!({"color": {"hue": 120, "saturation": 50}}),
            json!({"color_temp": 250})
        ),
        json!({"color": {"hue": 120, "saturation": 50}, "color_mode": "hs", "color_temp": 145})
    );
}

#[test]
fn group_scenes_go_to_the_group_and_its_members() {
    let member = |ieee: &str, scenes: Json, enhanced: bool| GroupMemberMeta {
        device: Arc::new(DeviceRecord {
            ieee_addr: ieee.parse().unwrap(),
            ..with_endpoint(device("ZBEK-37"), json!({"scenes": scenes}))
        }),
        endpoint: 1,
        flags: DefinitionFlags {
            supports_enhanced_hue: enhanced,
            ..Default::default()
        },
    };
    let group = GroupMeta {
        id: 9,
        members: vec![
            member("0x1", json!({"2_9": {"state": {"state": "ON"}}}), true),
            member("0x2", json!({}), false),
        ],
        ..Default::default()
    };
    let dev = with_endpoint(device("ZBEK-37"), json!({}));
    let target = ConvertTarget::Group(&group);
    // ID 0 is fine for a group; hsv as xy as not all members support enhanced hue
    let r = convert(
        &dev,
        target,
        json!({}),
        "scene_add",
        json!({"ID": 0, "color": {"h": 240, "s": 100}}),
    );
    let actions = r.unwrap().actions;
    assert_eq!(frame(&actions[0]).1, [9, 0, 0]);
    assert_eq!(
        frame(&actions[1]).1,
        [9, 0, 0, 0, 0, 0, 0, 3, 4, 176, 34, 53, 10]
    );
    assert_eq!(saved(&actions[2]).0, None);
    // recall: each member's state
    let r = convert(&dev, target, json!({}), "scene_recall", json!(2)).unwrap();
    assert_eq!(frame(&r.actions[0]).1, [9, 0, 2, 255, 255]);
    let Action::MembersState(states) = &r.actions[1] else {
        panic!("{:?}", r.actions);
    };
    assert_eq!(states[0].0, protocol::types::Ieee(1));
    assert_eq!(states[0].1.get("state"), Some(&json!("ON")));
    assert!(states[1].1.is_empty());
    assert!(r.state.is_empty());
    // a member without the scene is no error
    let r = convert(
        &dev,
        target,
        json!({}),
        "scene_rename",
        json!({"ID": 3, "name": "x"}),
    );
    assert!(r.is_ok());
}

/// herdsman `getMetaValue(entity, meta.mapped, "supportsEnhancedHue", "allEqual", false)` of
/// `tz.light_color`: a group uses the enhanced hue commands only when every member supports them.
#[test]
fn group_light_color_uses_enhanced_hue_only_when_all_members_support_it() {
    let dev = Arc::new(with_endpoint(device("ZBEK-37"), json!({})));
    let member = |enhanced: bool| GroupMemberMeta {
        device: dev.clone(),
        endpoint: 1,
        flags: DefinitionFlags {
            supports_enhanced_hue: enhanced,
            ..Default::default()
        },
    };
    let command = |target: ConvertTarget| {
        let r = convert(
            &dev,
            target,
            json!({}),
            "color",
            json!({"hue": 120, "saturation": 50}),
        )
        .unwrap();
        command_of(&r.actions[0]).1
    };
    // EnhancedMoveToHueAndSaturation / MoveToHueAndSaturation
    assert_eq!(command(ConvertTarget::Endpoint(Some(1))), 0x43);
    let all = GroupMeta {
        id: 3,
        members: vec![member(true), member(true)],
        ..Default::default()
    };
    assert_eq!(command(ConvertTarget::Group(&all)), 0x43);
    let mixed = GroupMeta {
        id: 3,
        members: vec![member(true), member(false)],
        ..Default::default()
    };
    assert_eq!(command(ConvertTarget::Group(&mixed)), 0x06);
}

/// herdsman `getMetaValue(entity, meta.mapped, "omitOptionalLevelAndColorParams", "allEqual",
/// false)` of the light converters: a group leaves `optionsMask` / `optionsOverride` out only
/// when every member's definition does.
#[test]
fn group_light_commands_omit_options_only_when_all_members_do() {
    let dev = Arc::new(with_endpoint(device("NLG-CCT light"), json!({})));
    let member = |omit: bool| GroupMemberMeta {
        device: dev.clone(),
        endpoint: 1,
        flags: DefinitionFlags {
            omit_optional_level_and_color_params: omit,
            ..Default::default()
        },
    };
    // moveToLevelWithOnOff: level, transtime (2 bytes), then the two option bytes
    let payload_len = |target: ConvertTarget| {
        let r = convert(&dev, target, json!({}), "brightness", json!(100)).unwrap();
        match &r.actions[0] {
            Action::Zcl(ZclAction::Command(c)) => c.bytes().expect("encoded").len(),
            other => panic!("not a command: {other:?}"),
        }
    };
    assert_eq!(payload_len(ConvertTarget::Endpoint(Some(1))), 3);
    let all = GroupMeta {
        id: 3,
        members: vec![member(true), member(true)],
        ..Default::default()
    };
    assert_eq!(payload_len(ConvertTarget::Group(&all)), 3);
    let mixed = GroupMeta {
        id: 3,
        members: vec![member(true), member(false)],
        ..Default::default()
    };
    assert_eq!(payload_len(ConvertTarget::Group(&mixed)), 5);
}
