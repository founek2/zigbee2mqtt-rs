//! tuya.ts local converters in the base module (`devices/tuya/base/local.rhai`): the dual rail
//! shade, ZT08's clock, the TS110E countdown, TS011F's thresholds, the miboxer group, the smart
//! scene knob and HZ-WT02's countdown. Expected values from herdsman-converters 26.125.0, run in
//! node on the same messages.

use serde_json::{Value as Json, json};

use super::*;

fn find(
    reg: &Registry,
    model_id: &str,
    manufacturer: &str,
    model: &str,
) -> (Arc<Definition>, DeviceRecord) {
    let dev = tuya_device(model_id, manufacturer);
    let def = reg.find_device(&dev).expect("definition");
    assert_eq!(def.model, model);
    (def, dev)
}

/// `convertSet` with the cached `state`, these device options and `meta.endpoint_name`.
fn set_in(
    reg: &Registry,
    def: &Definition,
    dev: &DeviceRecord,
    (state, options, endpoint): (Json, Json, Option<&str>),
    key: &str,
    value: Json,
) -> anyhow::Result<SetResult> {
    let (state, options, message) = (data(state), data(options), data(json!({ key: value })));
    let dev = &Arc::new(dev.test_copy());
    let meta = Meta::new(def, dev, reg.store(), &options, &state)
        .for_set(&message)
        .with_endpoint(endpoint);
    let index = reg.find_converter(def, key).expect("converter");
    Ok(reg.run_set(def, index, key, &value, &meta)?)
}

fn lift(a: &Action) -> u8 {
    let (cluster, id, payload) = command_of(a);
    assert_eq!((cluster, id), ("closuresWindowCovering", 5));
    payload[0]
}

#[test]
fn dual_rail_shade() {
    let reg = registry();
    let (def, dev) = find(&reg, "TS0301", "_TZE200_eatmkx5j", "Day-Night Shade");
    let report = |n: u8, options: Json| {
        let m = msg(
            "closuresWindowCovering",
            "attributeReport",
            json!({"currentPositionLiftPercentage": n}),
        );
        convert_with(&reg, &def, &dev, options, m)
    };
    let rails = |n, bottom: u8, top: u8| {
        let s = |p| if p == 0 { "CLOSE" } else { "OPEN" };
        json!({"position": n, "state": s(n), "position_bottom": bottom, "state_bottom": s(bottom),
               "position_top": top, "state_top": s(top)})
    };
    for (n, bottom, top) in [
        (0, 0, 0),
        (30, 0, 60),
        (50, 0, 100),
        (75, 50, 0),
        (100, 100, 0),
    ] {
        assert_eq!(report(n, json!({})), rails(n, bottom, top), "{n}");
    }
    assert_eq!(
        report(30, json!({"invert_top_rail": true})),
        rails(30, 0, 40)
    );
    assert_eq!(report(101, json!({})), json!({}));

    let set = |options: Json, endpoint, key, value: Json| {
        set_in(&reg, &def, &dev, (json!({}), options, endpoint), key, value)
            .expect("set")
            .actions
    };
    assert_eq!(
        lift(&set(json!({}), Some("bottom"), "position", json!(33))[0]),
        67
    );
    let inverted = json!({"invert_top_rail": true});
    assert_eq!(
        lift(&set(inverted, Some("top"), "position", json!(33))[0]),
        34
    );
    assert_eq!(lift(&set(json!({}), None, "position", json!(33))[0]), 33);
    assert_eq!(
        lift(&set(json!({}), Some("top"), "state", json!("open"))[0]),
        50
    );
    let close = set(json!({}), None, "state", json!("close"));
    assert_eq!(
        command_of(&close[0]),
        ("closuresWindowCovering", 1, &[][..])
    );
    let stop = set(json!({}), Some("top"), "state", json!("stop"));
    assert_eq!(command_of(&stop[0]), ("closuresWindowCovering", 2, &[][..]));
}

/// ZT08 answers `mcuSyncTime` with the time since 1970, then sets dp 17 (best effort).
#[test]
fn zt08_clock_sync() {
    let reg = registry();
    let (def, dev) = find(&reg, "TS0601", "_TZE284_hodyryli", "ZT08");
    let dev_arc = Arc::new(dev.test_copy());
    let meta = Meta::new(&def, &dev_arc, reg.store(), &EMPTY, &EMPTY);
    let actions = reg.respond(
        &def,
        &msg("manuSpecificTuya", "commandMcuSyncTime", json!({})),
        &meta,
    );
    let [
        Action::Zcl(ZclAction::Command(sync)),
        Action::Wait { ms: 500 },
        Action::Optional(dp),
    ] = &actions[..]
    else {
        panic!("{actions:?}");
    };
    assert!(sync.disable_default_response);
    let (id, payload) = wire(sync);
    assert_eq!(
        (sync.cluster.as_str(), id, payload.len()),
        ("manuSpecificTuya", 0x24, 10)
    );
    let utc = i64::from(u32::from_be_bytes(payload[2..6].try_into().unwrap()));
    assert!(
        (utc - model::util::now_ms() / 1000).abs() < 5,
        "since 1970: {utc}"
    );
    let (cluster, _, payload) = command_of(dp);
    assert_eq!(
        (cluster, &payload[2..]),
        ("manuSpecificTuya", &[17, 1, 0, 1, 0][..])
    );
}

#[test]
fn ts110e_countdown() {
    let reg = registry();
    let (def, dev) = find(&reg, "TS110E", "_TZ3210_k1msuvg6", "TS110E_1gang_2");
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"countdown": 300}),
        "countdown",
    )
    .unwrap();
    assert_eq!(
        command_in(&def, &r.actions[0]),
        ("genOnOff", 0xf0, &[44, 1, 0, 0][..])
    );
    let err = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"countdown": "x"}),
        "countdown",
    )
    .unwrap_err();
    assert!(
        err.to_string()
            .contains("Value is not a number, got string (x)"),
        "{err}"
    );
}

#[test]
fn ts011f_thresholds() {
    let reg = registry();
    let (def, dev) = find(&reg, "TS011F", "_TZ3000_cayepv1a", "TO-Q-SY2-163JZT");
    let raw = |bytes: &[u8]| convert(&reg, &def, &dev, raw_msg("manuSpecificTuya3", bytes));
    assert_eq!(
        raw(&[9, 1, 0xe6, 5, 1, 0, 80, 7, 0, 0x1a, 0x0a]),
        json!({"temperature_threshold": 80, "temperature_breaker": "ON", "power_threshold": 6666, "power_breaker": "OFF"})
    );
    assert_eq!(
        raw(&[9, 1, 0xe7, 1, 1, 0, 63, 3, 0, 0, 250, 4, 1, 0, 180]),
        json!({"over_current_threshold": 63, "over_current_breaker": "ON", "over_voltage_threshold": 250,
               "over_voltage_breaker": "OFF", "under_voltage_threshold": 180, "under_voltage_breaker": "ON"})
    );
    // herdsman throws on a 0xe7 report without all three entries: nothing is published
    assert_eq!(raw(&[9, 1, 0xe7, 1, 1, 0, 63]), json!({}));

    let set = |state: Json, key: &str, value: Json| {
        set_with(&reg, &def, &dev, state, json!({ key: value }), key)
    };
    let sent = |r: SetResult| {
        let (c, id, p) = command_in(&def, &r.actions[0]);
        (c.to_string(), id, p)
    };
    let r = set(
        json!({"temperature_breaker": "ON"}),
        "temperature_threshold",
        json!(70),
    )
    .unwrap();
    assert_eq!(
        sent(r),
        ("manuSpecificTuya3".to_string(), 0xe6, &[5, 1, 0, 70][..])
    );
    let r = set(
        json!({"power_threshold": 30}),
        "power_breaker",
        json!("OFF"),
    )
    .unwrap();
    assert_eq!(
        sent(r),
        ("manuSpecificTuya3".to_string(), 0xe6, &[7, 0, 0, 30][..])
    );
    // writeUInt16BE: 260 = 0x0104
    let r = set(
        json!({"over_voltage_breaker": "on"}),
        "over_voltage_threshold",
        json!(260),
    )
    .unwrap();
    assert_eq!(
        sent(r),
        ("manuSpecificTuya3".to_string(), 0xe7, &[3, 1, 1, 4][..])
    );
    // Buffer.from: 300 modulo 256
    let r = set(
        json!({"over_current_threshold": 300}),
        "over_current_breaker",
        json!("on"),
    )
    .unwrap();
    assert_eq!(
        sent(r),
        ("manuSpecificTuya3".to_string(), 0xe7, &[1, 1, 0, 44][..])
    );
    let err = set(json!({}), "under_voltage_breaker", json!("on")).unwrap_err();
    assert!(
        err.to_string()
            .contains("'under_voltage_breaker' is not a number, got undefined (undefined)"),
        "{err}"
    );
}

#[test]
fn knob_dimmer_group() {
    let reg = registry();
    let (def, dev) = find(
        &reg,
        "TS0601",
        "_TZE284_tgeqdjgk",
        "TS0601_knob_dimmer_switch",
    );
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"group_id": "12"}),
        "group_id",
    )
    .unwrap();
    // miboxerSetZones: one zone, group 12 (uint16), zone number 1
    assert_eq!(
        command_in(&def, &r.actions[0]),
        ("genGroups", 0xf0, &[1, 12, 0, 1][..])
    );
}

fn knob(reg: &Registry) -> (Arc<Definition>, DeviceRecord) {
    find(reg, "TS0601", "_TZE284_nj7sfid2", "TS0601_smart_scene_knob")
}

#[test]
fn smart_scene_knob_from_zigbee() {
    let reg = registry();
    let (def, dev) = knob(&reg);
    let fz = |cluster: &str, msg_type: &str, payload: Json, state: Json, group_id: u16| {
        let m = ZclMessage {
            group_id,
            ..msg(cluster, msg_type, payload)
        };
        convert_in(&reg, &def, &dev, state, m)
    };
    let waiting = json!({"assignment_status": "waiting_button_1"});
    let ready = json!({"assignment_status": "ready", "base_group_id": 100});
    assert_eq!(
        fz("genOnOff", "commandOn", json!({}), waiting.clone(), 100),
        json!({"base_group_id": 100, "assignment_status": "ready", "action": "light_1_on", "action_group": 100, "action_button": 1})
    );
    assert_eq!(
        fz("genOnOff", "commandOff", json!({}), ready.clone(), 140),
        json!({"action": "light_3_off", "action_group": 140, "action_button": 3})
    );
    assert_eq!(
        fz("genOnOff", "commandOff", json!({}), ready.clone(), 150),
        json!({})
    );
    assert_eq!(
        fz("genOnOff", "commandOn", json!({}), json!({}), 7),
        json!({"action_group": 7, "assignment_status": "unassigned"})
    );
    assert_eq!(
        fz("genOnOff", "commandOn", json!({}), json!({}), 0),
        json!({})
    );

    let level = |state: Json, group_id| {
        fz(
            "genLevelCtrl",
            "commandMoveToLevel",
            json!({"level": 50}),
            state,
            group_id,
        )
    };
    assert_eq!(
        level(
            json!({"assignment_status": "ready", "base_group_id": 100, "brightness": 80}),
            120
        ),
        json!({"action": "light_2_brightness_down", "action_group": 120, "action_button": 2, "brightness": 50, "brightness_direction": "_down"})
    );
    assert_eq!(
        level(json!({}), 9),
        json!({"action_group": 9, "brightness": 50})
    );
    let same = json!({"assignment_status": "ready", "base_group_id": 100, "brightness": 80, "brightness_direction": "_up"});
    assert_eq!(
        fz(
            "genLevelCtrl",
            "commandMoveToLevelWithOnOff",
            json!({"level": 80}),
            same,
            100
        ),
        json!({"action": "light_1_brightness_up", "action_group": 100, "action_button": 1, "brightness": 80, "brightness_direction": "_up"})
    );
    let warmer = json!({"assignment_status": "waiting_button_1", "color_temp": 250});
    assert_eq!(
        fz(
            "lightingColorCtrl",
            "commandMoveToColorTemp",
            json!({"colortemp": 300}),
            warmer,
            60
        ),
        json!({"base_group_id": 60, "assignment_status": "ready", "action": "light_1_colortemp_down", "action_group": 60,
               "action_button": 1, "color_temp": 300, "color_temp_direction": "_down"})
    );

    let curtain = |dp: u8, data: &[u8], state: Json, group_id| {
        let dp_values = json!({"dpValues": [{"dp": dp, "datatype": 2, "data": data}]});
        fz(
            "manuSpecificTuya",
            "commandDataRequest",
            dp_values,
            state,
            group_id,
        )
    };
    assert_eq!(
        curtain(1, &[0], ready.clone(), 160),
        json!({"action_group": 160, "action": "curtain_4_start", "action_button": 4})
    );
    let mut moved = ready.clone();
    moved["curtain_position"] = json!(60);
    assert_eq!(
        curtain(2, &[0, 0, 0, 40], moved, 100),
        json!({"action_group": 100, "curtain_position": 40, "curtain_position_direction": "_close",
               "action": "curtain_1_position_close", "action_button": 1})
    );
    assert_eq!(
        curtain(2, &[0, 0, 0, 40], json!({}), 5),
        json!({"action_group": 5, "curtain_position": 40})
    );
    assert_eq!(curtain(1, &[1], json!({}), 5), json!({}));
}

#[test]
fn smart_scene_knob_to_zigbee() {
    let reg = registry();
    let (def, dev) = knob(&reg);
    let set = |key: &str, value: Json| {
        set_with(&reg, &def, &dev, json!({}), json!({ key: value }), key).unwrap()
    };
    let r = set("bind_all_light", json!("bind"));
    assert_eq!(
        Json::Object(r.state),
        json!({"assignment_status": "waiting_button_1"})
    );
    let sent: Vec<_> = r
        .actions
        .iter()
        .filter(|a| !matches!(a, Action::Wait { ms: 500 }))
        .map(|a| command_of(a).2.to_vec())
        .collect();
    assert_eq!(r.actions.len(), 7);
    let name = b"Light ";
    for (slot, payload) in (1u8..).zip(&sent) {
        let mut want = vec![15 + slot, 0, 102, 0, 0, 19, 1, 1, 3];
        want.extend_from_slice(name);
        want.extend_from_slice(&[b'0' + slot, 0, 0, 0, 0, 0]);
        let mut suffix = [0xff; 4];
        suffix[usize::from(slot - 1)] = slot;
        want.extend_from_slice(&suffix);
        assert_eq!(payload, &want, "slot {slot}");
    }
    let r = set("bind_all_scene", json!("bind"));
    assert!(r.state.is_empty());
    assert_eq!(
        &command_of(&r.actions[0]).2[6..13],
        &[1, 1, 1, b'S', b'c', b'e', b'n']
    );

    let r = set("assign_button_1", json!("assign"));
    assert_eq!(
        Json::Object(r.state),
        json!({"assignment_status": "waiting_button_1"})
    );
    let r = set("set_base_group_id", json!("300"));
    assert_eq!(
        Json::Object(r.state),
        json!({"base_group_id": 300, "assignment_status": "ready"})
    );
    assert!(set("set_base_group_id", json!(70000)).state.is_empty());
}

#[test]
fn hz_wt02_countdown() {
    let reg = registry();
    let (def, dev) = find(&reg, "TS0049", "_TZ3000_kz1anoi8", "HZ-WT02");
    let raw = |bytes: &[u8]| convert(&reg, &def, &dev, raw_msg("manuSpecificTuyaE001", bytes));
    assert_eq!(
        raw(&[9, 1, 0x0a, 0, 0, 0, 5, 0x0b, 0, 0, 0x0e, 0x10]),
        json!({"countdown": 60})
    );
    assert_eq!(
        raw(&[9, 1, 0x0a, 0, 0, 0, 7, 0x0b, 0, 0, 0x0e, 0x10]),
        json!({})
    );
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"water_countdown": 30}),
        "water_countdown",
    )
    .unwrap();
    // setCountdown: [0x0b, minutes * 60 (uint32 BE)]
    assert_eq!(
        command_in(&def, &r.actions[0]),
        ("manuSpecificTuyaE001", 0xfe, &[11, 0, 0, 7, 8][..])
    );
}
