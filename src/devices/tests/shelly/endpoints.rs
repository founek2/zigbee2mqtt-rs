//! Multi-endpoint relays: endpoint names, inputs and device-dependent exposes.

use serde_json::{Value as Json, json};

use super::*;

#[test]
fn shelly_2pm_endpoint_names_route_set_and_postfix_reports() {
    let reg = registry();
    let dev = shelly_2pm("0x8c65a3fffe000101");
    let def = reg.find_device(&dev).expect("2PM switch mode");
    assert_eq!(def.model, "S4SW-002P16EU-SWITCH");
    // reports are published with the endpoint name of the relay
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            cmd("genOnOff", "attributeReport", 2, 1, json!({"onOff": 1}))
        ),
        json!({"state_l2": "ON"})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            cmd(
                "haElectricalMeasurement",
                "attributeReport",
                1,
                2,
                json!({"activePower": 12})
            )
        ),
        json!({"power_l1": 12})
    );
    // `state_l2`: the endpoint comes from the key, the state gets it back
    let (actions, state) = set_routed(&reg, &def, &dev, None, "state_l2", json!("OFF")).unwrap();
    assert_eq!(command_of(&actions[0]), ("genOnOff", 0x00, &[][..]));
    assert_eq!(zcl_endpoint(&actions[0]), Some(2));
    assert_eq!(Json::Object(state), json!({"state_l2": "OFF"}));
    // toggle uses the cached state of the addressed endpoint
    let routed = reg.route(&def, &dev, None, "state_l1").unwrap();
    let cached = data(json!({"state": "OFF", "state_l1": "ON"}));
    let message = data(json!({"state": "TOGGLE"}));
    let meta = Meta {
        store: reg.store(),
        target: ConvertTarget::None,
        endpoint_name: routed.endpoint_name.as_deref(),
        endpoints: &def.endpoints,
        model: &def.model,
        device: &dev,
        options: &Payload::new(),
        state: &cached,
        message: &message,
    };
    let r = reg
        .run_set(
            &def,
            routed.converter.unwrap(),
            "state",
            &json!("TOGGLE"),
            &meta,
        )
        .unwrap();
    assert_eq!(
        Json::Object(r.state),
        json!({"state": "OFF"}),
        "becomes state_l1"
    );
    // `<device>/l1/set` with `state`
    let (actions, state) = set_routed(&reg, &def, &dev, Some("l1"), "state", json!("ON")).unwrap();
    assert_eq!(zcl_endpoint(&actions[0]), Some(1));
    assert_eq!(Json::Object(state), json!({"state_l1": "ON"}));
    // a numeric endpoint is published with its name
    let routed = reg.route(&def, &dev, Some("2"), "state").unwrap();
    assert_eq!(
        (routed.endpoint_name.as_deref(), routed.endpoint),
        (Some("l2"), Some(2))
    );
    // on_off only handles its endpoints: a plain `state` has no converter (as in zigbee2mqtt)
    assert_eq!(
        reg.route(&def, &dev, None, "state").unwrap().converter,
        None
    );
    assert!(reg.route(&def, &dev, Some("x"), "state").is_err());
    // meta.message loses the endpoint name
    assert_eq!(
        Json::Object(Registry::strip_endpoint(
            &data(json!({"state_l1": "ON", "brightness": 3})),
            Some("l1")
        )),
        json!({"brightness": 3, "state": "ON"})
    );
}

#[test]
fn shelly_switch_inputs_by_endpoint_name() {
    let reg = registry();
    let dev = shelly_2pm("0x8c65a3fffe000102");
    let def = reg.find_device(&dev).unwrap();
    // inputs sw1 / sw2 are endpoints 3 / 4 of the switch mode 2PM
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            cmd("genOnOff", "commandToggle", 3, 10, json!({}))
        ),
        json!({"action": "input_1_toggle"})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            cmd(
                "genScenes",
                "commandRecall",
                4,
                11,
                json!({"groupid": 0, "sceneid": 2})
            )
        ),
        json!({"action": "input_2_double"})
    );
    // a command from a relay endpoint is not an input event
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            cmd("genOnOff", "commandOn", 1, 12, json!({}))
        ),
        json!({})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            cmd(
                "genOnOffSwitchCfg",
                "readResponse",
                3,
                13,
                json!({"switchType": 1})
            )
        ),
        json!({"switch_type_sw1": "momentary"})
    );
    // the input type is set over RPC: sw2 is input id 1
    let (actions, state) = set_routed(
        &reg,
        &def,
        &dev,
        None,
        "switch_type_sw2",
        json!("momentary"),
    )
    .unwrap();
    assert_eq!(
        rpc_message(&actions),
        json!({"id": 1, "method": "Input.SetConfig", "params": {"id": 1, "config": {"type": "button"}}})
    );
    assert_eq!(Json::Object(state), json!({"switch_type_sw2": "momentary"}));
    // the input mode too, sw1 is switch id 0
    let (actions, state) =
        set_routed(&reg, &def, &dev, None, "switch_mode_sw1", json!("detached")).unwrap();
    assert_eq!(
        rpc_message(&actions)["params"],
        json!({"id": 0, "config": {"in_mode": "detached"}})
    );
    assert_eq!(Json::Object(state), json!({"switch_mode_sw1": "detached"}));
    // reading the input type reads the addressed endpoint
    let routed = reg.route(&def, &dev, None, "switch_type_sw2").unwrap();
    let meta = Meta {
        store: reg.store(),
        target: ConvertTarget::None,
        endpoint_name: routed.endpoint_name.as_deref(),
        endpoints: &def.endpoints,
        model: &def.model,
        device: &dev,
        options: &Payload::new(),
        state: &Payload::new(),
        message: &Payload::new(),
    };
    let reads = reg.convert_get(&def, "switch_type", &meta).unwrap();
    // no endpoint of its own: the controller sends it to the routed endpoint
    assert_eq!(routed.endpoint, Some(4));
    assert!(matches!(
        &reads[0],
        Action::Zcl(ZclAction::Read { endpoint: None, cluster, attributes, .. })
            if cluster == "genOnOffSwitchCfg" && attributes == &["switchType"]
    ));
}

#[test]
fn shelly_device_dependent_exposes_follow_the_endpoints() {
    let reg = registry();
    let props = |def: &Definition, dev: Option<&DeviceRecord>| -> Vec<String> {
        def.exposes_for(dev)
            .iter()
            .filter_map(|e| e.property.clone())
            .collect()
    };
    // 1L with both inputs wired
    let dev = with_endpoints(
        shelly_device("1L", "0x8c65a3fffe000103"),
        &[
            (1, &[0, 3, 4, 5, 6], &[]),
            (2, &[7], &[6]),
            (3, &[7], &[6]),
            (239, &[64513, 64514], &[]),
        ],
    );
    let def = reg.find_device(&dev).unwrap();
    let p = props(&def, Some(&dev));
    for key in [
        "switch_type_sw1",
        "switch_type_sw2",
        "momentary_toggle_binding_sw1",
        "switch_mode_sw1",
    ] {
        assert!(p.contains(&key.to_string()), "{key} in {p:?}");
    }
    // the action of the device dependent exposes stays first (it is not merged)
    assert_eq!(p[0], "action");
    // without the RPC endpoint there is no input mode; the dummy device has all input types
    let no_rpc = with_endpoints(
        shelly_device("1L", "0x8c65a3fffe000104"),
        &[(1, &[0, 3, 4, 5, 6], &[]), (2, &[7], &[6])],
    );
    let p = props(&def, Some(&no_rpc));
    assert!(
        p.contains(&"switch_type_sw1".to_string()) && !p.contains(&"switch_type_sw2".to_string())
    );
    assert!(!p.contains(&"switch_mode_sw1".to_string()));
    let p = props(&def, None);
    assert!(
        p.contains(&"switch_type_sw2".to_string()) && !p.contains(&"switch_mode_sw1".to_string())
    );
    // 1 Mini without a wired input: no endpoint names at all, so nothing is postfixed
    let mini = with_endpoints(
        shelly_device("Mini1", "0x8c65a3fffe000105"),
        &[(1, &[0, 3, 4, 5, 6], &[]), (239, &[64513, 64514], &[])],
    );
    let def = reg.find_device(&mini).unwrap();
    assert!(def.endpoints.names(Some(&mini)).is_empty());
    assert!(!props(&def, Some(&mini)).iter().any(|p| p.ends_with("_sw1")));
    assert_eq!(
        convert(
            &reg,
            &def,
            &mini,
            cmd("genOnOff", "attributeReport", 1, 1, json!({"onOff": 0}))
        ),
        json!({"state": "OFF"})
    );
}

#[test]
fn shelly_momentary_toggle_binding_checks_the_switch_type() {
    let reg = registry();
    let dev = with_endpoints(
        shelly_device("I4", "0x8c65a3fffe000106"),
        &[
            (1, &[7], &[6]),
            (2, &[7], &[6]),
            (3, &[7], &[6]),
            (4, &[7], &[6]),
            (239, &[64513, 64514], &[]),
        ],
    );
    let def = reg.find_device(&dev).unwrap();
    let (actions, state) = set_routed(
        &reg,
        &def,
        &dev,
        None,
        "momentary_toggle_binding_sw3",
        json!("ON"),
    )
    .unwrap();
    assert!(matches!(
        &actions[0],
        Action::ExpectRead { action, attribute, value, .. }
            if attribute == "switchType" && *value == json!(1) && action.target() == ("genOnOffSwitchCfg", Some(3))
    ));
    assert!(matches!(
        &actions[1],
        Action::Zcl(ZclAction::Write { endpoint: Some(3), attributes, .. })
            if attributes[0].0 == "switchActions" && attributes[0].2 == json!(2)
    ));
    assert_eq!(
        Json::Object(state),
        json!({"momentary_toggle_binding_sw3": "ON"})
    );
    assert!(
        set_routed(
            &reg,
            &def,
            &dev,
            None,
            "momentary_toggle_binding_sw3",
            json!("on")
        )
        .is_err()
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            cmd(
                "genOnOffSwitchCfg",
                "attributeReport",
                2,
                1,
                json!({"switchActions": 2})
            )
        ),
        json!({"momentary_toggle_binding_sw2": "ON"})
    );
    // configure: each input endpoint the device has
    assert!(matches!(
        &def.configure[0],
        Action::ForEachEndpoint { endpoints: EndpointSelector::Ids(ids), actions } if ids == &[1, 2, 3, 4] && actions.len() == 3
    ));
}
