//! The optimistic group state ([`super::sync`]) against zigbee2mqtt's
//! `test/extensions/groups.test.ts`, with its devices: `bulb_color` (IKEA LED1624G9), `bulb`
//! (IKEA LED1545G12), `wall_switch_double` (Aqara QBKG03LM, `left` on endpoint 2, `right` on 3).

use std::sync::Arc;

use serde_json::{Value as Json, json};

use crate::test_support::controller_with;
use crate::{App, AppEvent, Event, Events};
use devices::Payload;
use protocol::types::{EntityId, Ieee};

const BULB_COLOR: Ieee = Ieee(0x0017_8801_0000_0001);
const BULB: Ieee = Ieee(0x0017_8801_0000_0002);
const SWITCH: Ieee = Ieee(0x0015_8d00_0000_0003);
const CURTAIN_1: Ieee = Ieee(0x0015_8d00_0000_0004);
const CURTAIN_2: Ieee = Ieee(0x0015_8d00_0000_0005);

fn device(ieee: Ieee, model_id: &str, manufacturer: &str, endpoints: &[u8]) -> Json {
    let endpoint = |id: &u8| {
        let clusters = json!({"epId": id, "inClusterList": [0, 6, 8, 768], "outClusterList": []});
        (id.to_string(), clusters)
    };
    json!({
        "id": 2, "type": "Router", "ieeeAddr": ieee, "nwkAddr": 4660, "manufName": manufacturer,
        "modelId": model_id, "epList": endpoints,
        "endpoints": endpoints.iter().map(endpoint).collect::<serde_json::Map<_, _>>(),
        "interviewCompleted": true, "meta": {}
    })
}

fn group(id: u16, members: &[(Ieee, u8)]) -> Json {
    let members: Vec<Json> = (members.iter())
        .map(|(ieee, endpoint)| json!({"deviceIeeeAddr": ieee, "endpointID": endpoint}))
        .collect();
    json!({"id": 100 + id, "type": "Group", "groupID": id, "meta": {}, "members": members})
}

/// The devices above, groups 1 and 2 with `members`, and `yaml` added to the settings.
fn app(name: &str, groups: &[&[(Ieee, u8)]], yaml: &str) -> (Arc<App>, Events) {
    app_with(name, groups, "", yaml)
}

/// [`app`] with `group_1`'s options (YAML lines under it).
fn app_with(name: &str, groups: &[&[(Ieee, u8)]], group_1: &str, yaml: &str) -> (Arc<App>, Events) {
    let mut records = vec![
        device(
            BULB_COLOR,
            "TRADFRI bulb E27 CWS opal 600lm",
            "IKEA of Sweden",
            &[1],
        ),
        device(
            BULB,
            "TRADFRI bulb E27 WS opal 980lm",
            "IKEA of Sweden",
            &[1],
        ),
        device(SWITCH, "lumi.ctrl_neutral2", "LUMI", &[1, 2, 3]),
        device(CURTAIN_1, "lumi.curtain", "LUMI", &[1]),
        device(CURTAIN_2, "lumi.curtain", "LUMI", &[1]),
    ];
    for (i, members) in groups.iter().enumerate() {
        records.push(group(u16::try_from(i + 1).unwrap(), members));
    }
    let base = format!(
        "homeassistant:\n  enabled: false\ngroups:\n  '1':\n    friendly_name: group_1\n{group_1}  '2':\n    friendly_name: group_2\n"
    );
    let c = controller_with(
        &format!("groups-{name}"),
        &format!("{base}{yaml}"),
        &records,
    );
    let events = c.subscribe("test");
    (c, events)
}

/// The states published since the last call: (entity, the update of the merged state).
fn published(events: &mut Events) -> Vec<(EntityId, Payload)> {
    std::iter::from_fn(|| events.try_recv().ok())
        .filter_map(|e| match e {
            Event::App(AppEvent::StateChanged { ieee, state }) => Some((ieee.into(), state)),
            Event::App(AppEvent::GroupStateChanged { id, state }) => {
                Some((EntityId::Group(id), state))
            }
            _ => None,
        })
        .collect()
}

fn payload(v: Json) -> Payload {
    v.as_object().unwrap().clone()
}

fn entities(published: &[(EntityId, Payload)]) -> Vec<EntityId> {
    published.iter().map(|(e, _)| *e).collect()
}

const G1: EntityId = EntityId::Group(1);
const G2: EntityId = EntityId::Group(2);

/// "Should publish state of group when specific state of specific endpoint is changed": the
/// endpoint name is taken off, and only the groups of that endpoint follow.
#[tokio::test]
async fn an_endpoints_state_goes_to_the_groups_of_that_endpoint() {
    let (c, mut events) = app("endpoint-to-group", &[&[(SWITCH, 2)]], "");
    c.publish_state(SWITCH, payload(json!({"state_left": "ON"})));
    let p = published(&mut events);
    assert_eq!(entities(&p), [EntityId::Device(SWITCH), G1]);
    assert_eq!(p[1].1, payload(json!({"state": "ON"})));
    c.publish_state(SWITCH, payload(json!({"state_right": "ON"})));
    assert_eq!(
        entities(&published(&mut events)),
        [EntityId::Device(SWITCH)]
    );
}

/// "Should publish state of device with endpoint name": a member endpoint with a name takes
/// the group's state under it.
#[tokio::test]
async fn a_member_endpoint_takes_the_group_state_with_its_name() {
    let (c, mut events) = app("group-to-endpoint", &[&[(SWITCH, 2)]], "");
    c.publish_group_state(1, payload(json!({"state": "ON"})));
    let p = published(&mut events);
    assert_eq!(entities(&p), [G1, EntityId::Device(SWITCH)]);
    assert_eq!(p[1].1, payload(json!({"state_left": "ON"})));
}

/// "Should publish state change of another group with shared device when a group changes its
/// state", and "Should not publish state change when group changes state and device is
/// disabled".
#[tokio::test]
async fn a_members_other_groups_follow_but_not_through_a_disabled_member() {
    let groups: &[&[(Ieee, u8)]] = &[&[(BULB_COLOR, 1)], &[(BULB_COLOR, 1)]];
    let (c, mut events) = app("shared", groups, "");
    c.publish_group_state(1, payload(json!({"state": "ON"})));
    let p = published(&mut events);
    assert_eq!(entities(&p), [G1, EntityId::Device(BULB_COLOR), G2]);
    assert_eq!(p[2].1, payload(json!({"state": "ON"})));

    let disabled = format!("devices:\n  '{BULB_COLOR}':\n    disabled: true\n");
    let (c, mut events) = app("disabled", groups, &disabled);
    c.publish_group_state(1, payload(json!({"state": "ON"})));
    assert_eq!(entities(&published(&mut events)), [G1]);
}

/// "Should not publish state change off if any lights within are still on when changed via
/// device", "Should publish state change off if all lights within turn off", and with
/// `off_state: last_member_state` the member's off goes to the group at once.
#[tokio::test]
async fn off_goes_to_the_group_once_all_members_are_off() {
    let members: &[&[(Ieee, u8)]] = &[&[(BULB_COLOR, 1), (BULB, 1)]];
    let (c, mut events) = app("all-off", members, "");
    c.publish_group_state(1, payload(json!({"state": "ON"})));
    published(&mut events);
    c.publish_state(BULB_COLOR, payload(json!({"state": "OFF"})));
    assert_eq!(
        entities(&published(&mut events)),
        [EntityId::Device(BULB_COLOR)]
    );
    c.publish_state(BULB, payload(json!({"state": "OFF"})));
    let p = published(&mut events);
    assert_eq!(entities(&p), [EntityId::Device(BULB), G1]);
    assert_eq!(p[1].1, payload(json!({"state": "OFF"})));

    let last = "    off_state: last_member_state\n";
    let (c, mut events) = app_with("last-member", members, last, "");
    c.publish_group_state(1, payload(json!({"state": "ON"})));
    published(&mut events);
    c.publish_state(BULB_COLOR, payload(json!({"state": "OFF"})));
    assert_eq!(
        entities(&published(&mut events)),
        [EntityId::Device(BULB_COLOR), G1]
    );
}

/// "Should not publish state change off if any lights within are still on when changed via
/// device with non default-ep": the member endpoint's state is `state_<endpoint>`.
#[tokio::test]
async fn a_member_endpoint_still_on_keeps_the_group_on() {
    let (c, mut events) = app("endpoint-on", &[&[(BULB_COLOR, 1), (SWITCH, 2)]], "");
    c.publish_group_state(1, payload(json!({"state": "ON"})));
    published(&mut events);
    assert_eq!(c.state(SWITCH).get("state_left"), Some(&json!("ON")));
    c.publish_state(BULB_COLOR, payload(json!({"state": "OFF"})));
    assert_eq!(
        entities(&published(&mut events)),
        [EntityId::Device(BULB_COLOR)]
    );
    c.publish_state(SWITCH, payload(json!({"state_left": "OFF"})));
    assert_eq!(
        entities(&published(&mut events)),
        [EntityId::Device(SWITCH), G1]
    );
}

/// zigbee2mqtt `shouldPublishPayloadForGroup`: `CLOSE` waits for every member to be closed as
/// `OFF` does, an `OPEN` member keeps the group open.
#[tokio::test]
async fn a_cover_group_closes_once_all_members_are_closed() {
    let (c, mut events) = app("covers", &[&[(CURTAIN_1, 1), (CURTAIN_2, 1)]], "");
    c.publish_state(CURTAIN_1, payload(json!({"state": "OPEN"})));
    c.publish_state(CURTAIN_2, payload(json!({"state": "OPEN"})));
    published(&mut events);
    c.publish_state(CURTAIN_1, payload(json!({"state": "CLOSE"})));
    assert_eq!(
        entities(&published(&mut events)),
        [EntityId::Device(CURTAIN_1)]
    );
    c.publish_state(CURTAIN_2, payload(json!({"state": "CLOSE"})));
    let p = published(&mut events);
    assert_eq!(entities(&p), [EntityId::Device(CURTAIN_2), G1]);
    assert_eq!(c.group_state(1).get("state"), Some(&json!("CLOSE")));
}

/// "Should only include relevant properties when publishing member states": the color goes to
/// the color bulb only, `color_mode: xy` too; both take `color_temp`.
#[tokio::test]
async fn members_take_only_what_their_light_has() {
    let (c, mut events) = app("properties", &[&[(BULB_COLOR, 1), (BULB, 1)]], "");
    let update = json!({"color": {"x": 0.5, "y": 0.3}, "color_mode": "xy", "color_temp": 548});
    c.publish_group_state(1, payload(update.clone()));
    let p = published(&mut events);
    assert_eq!(
        entities(&p),
        [G1, EntityId::Device(BULB_COLOR), EntityId::Device(BULB)]
    );
    assert_eq!(Json::Object(p[1].1.clone()), update);
    assert_eq!(p[2].1, payload(json!({"color_temp": 548})));
}

/// "Should not republish identical optimistic group states": the second member's same state
/// doesn't go to the group again.
#[tokio::test]
async fn the_same_state_from_another_member_isnt_republished() {
    let (c, mut events) = app("identical", &[&[(BULB_COLOR, 1), (BULB, 1)]], "");
    c.publish_state(BULB_COLOR, payload(json!({"state": "ON"})));
    c.publish_state(BULB, payload(json!({"state": "ON"})));
    let p = published(&mut events);
    assert_eq!(
        entities(&p),
        [EntityId::Device(BULB_COLOR), G1, EntityId::Device(BULB)]
    );
}
