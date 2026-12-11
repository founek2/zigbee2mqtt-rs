//! custom_devices_diy.ts local converters (devices/custom_devices_diy/base/local.rhai): the ptvo
//! firmware's, ZigUP, the CC2530 router, smarthjemmet.dk's switches, MySmartHouse's sensors.
//! Expected values from herdsman-converters 26.125.0, run in node on the same messages.

use serde_json::json;

use super::*;

/// `model_id` with these endpoints and input clusters.
fn with_endpoints(model_id: &str, endpoints: &[(u8, &[u16])]) -> DeviceRecord {
    let mut dev = device(model_id);
    for &(id, clusters) in endpoints {
        dev.ep_list.push(id);
        let ep = dev.endpoint_mut(id);
        (ep.prof_id, ep.in_cluster_list) = (Some(260), clusters.to_vec());
    }
    dev
}

fn report(cluster: &str, endpoint: u8, data: Json) -> ZclMessage {
    ZclMessage {
        endpoint,
        ..msg(cluster, "attributeReport", data)
    }
}

fn set_on(
    reg: &Registry,
    def: &Definition,
    dev: &DeviceRecord,
    key: &str,
    value: Json,
) -> SetResult {
    set_with(reg, def, dev, json!({}), json!({ key: value }), key).expect("set")
}

/// The endpoint a write is sent to.
fn write_endpoint(a: &Action) -> Option<u8> {
    match a {
        Action::Zcl(ZclAction::Write { endpoint, .. }) => *endpoint,
        other => panic!("not a write: {other:?}"),
    }
}

#[test]
fn cc2530_router_and_trigger() {
    let reg = registry();
    let dev = with_endpoints("lumi.router", &[(8, &[0, 6, 17])]);
    let def = def_of(&reg, &dev, "CC2530.ROUTER");
    let meta =
        json!({"description": "CC2530.router", "inactiveText": "Router", "presentValue": -52});
    assert_eq!(
        convert(&reg, &def, &dev, report("genBinaryValue", 8, meta)),
        json!({"description": "CC2530.router", "type": "Router", "rssi": -52})
    );
    let r = set_on(&reg, &def, &dev, "trigger", json!(1250));
    // onWithTimedOff: ctrlbits 0, ontime 13 (1250 ms in tenths, rounded), offwaittime 0
    assert_eq!(
        command_of(&r.actions[0]),
        ("genOnOff", 0x42, &[0, 13, 0, 0, 0][..])
    );
    let r = set_on(&reg, &def, &dev, "interval", json!(60));
    let Action::Zcl(ZclAction::ConfigureReporting {
        cluster, min, max, ..
    }) = &r.actions[0]
    else {
        panic!("not a report: {:?}", r.actions);
    };
    assert_eq!((cluster.as_str(), *min, *max), ("genOnOff", 60, 60));
}

#[test]
fn zigup_sensors_and_led() {
    let reg = registry();
    let dev = with_endpoints("ZigUP", &[(1, &[0, 6, 257])]);
    let def = def_of(&reg, &dev, "ZigUP");
    let data = json!({"onOff": 1, "41361": 31.256, "41362": 21.15, "41364": 7, "41367": 1, "41368": "28-0316:22.567"});
    assert_eq!(
        convert(&reg, &def, &dev, report("genOnOff", 1, data)),
        json!({"state": "ON", "cpu_temperature": 31.26, "external_temperature": 21.2, "external_humidity": null,
               "s0_counts": 7, "adc_volt": null, "reason": "key", "28-0316": 22.57})
    );
    // herdsman publishes the missing DS18B20 under the key "null"
    assert_eq!(
        convert(&reg, &def, &dev, report("genOnOff", 1, json!({"onOff": 0}))),
        json!({"state": "OFF", "cpu_temperature": null, "external_temperature": null,
               "external_humidity": null, "adc_volt": null, "null": null})
    );
    let r = set_on(&reg, &def, &dev, "led", json!("toggle"));
    // toggleDoor with an empty PIN code
    assert_eq!(command_of(&r.actions[0]), ("closuresDoorLock", 2, &[0][..]));
}

#[test]
fn smarthjemmet_switch_buttons_and_types() {
    let reg = registry();
    let eps: Vec<(u8, &[u16])> = (1..=5).map(|i| (i, &[0u16, 7, 18][..])).collect();
    let dev = with_endpoints("QUAD-ZIG-SW", &eps);
    let def = def_of(&reg, &dev, "QUAD-ZIG-SW");
    let press = report("genMultistateInput", 3, json!({"presentValue": 2}));
    assert_eq!(
        convert(&reg, &def, &dev, press),
        json!({"action": "button_2_double"})
    );
    let config = report("genOnOffSwitchCfg", 2, json!({"switchType": 2}));
    assert_eq!(
        convert(&reg, &def, &dev, config),
        json!({"switch_type_button_1": "multi-click"})
    );
    let battery = report("genPowerCfg", 1, json!({"batteryVoltage": 30}));
    assert_eq!(
        convert(&reg, &def, &dev, battery),
        json!({"battery": 100, "voltage": 3000})
    );
    let r = set_on(&reg, &def, &dev, "switch_type_2", json!("multi-click"));
    assert_eq!(
        write_of(&r.actions[0]),
        (
            "genOnOffSwitchCfg",
            &("switchType".into(), Some(0x30), json!(2)),
            None
        )
    );
    assert_eq!(
        Json::Object(r.state),
        json!({"switch_type_2": "multi-click"})
    );
}

#[test]
fn ptvo_analog_inputs() {
    let reg = registry();
    let dev = with_endpoints(
        "ptvo_counter_2ch",
        &[(1, &[0, 6, 12]), (2, &[12]), (3, &[8, 12])],
    );
    let def = def_of(&reg, &dev, "ptvo_counter_2ch");
    let input = |ep, data| convert(&reg, &def, &dev, report("genAnalogInput", ep, data));
    assert_eq!(
        input(2, json!({"presentValue": 21.456, "description": "C,28-01"})),
        json!({"l2": 21.456, "device_l2": "28-01", "temperature_l2": 21.5})
    );
    assert_eq!(
        input(2, json!({"presentValue": 0.4567, "description": "A"})),
        json!({"l2": 0.457, "current_l2": 0.457})
    );
    assert_eq!(
        input(2, json!({"presentValue": 1.23456, "description": "mcpmA"})),
        json!({"l2": 1.235, "mcpm10_l2": 1.23})
    );
    assert_eq!(
        input(2, json!({"presentValue": 5, "description": "7"})),
        json!({"l2": 5, "val7_l2": 5})
    );
    assert_eq!(
        input(3, json!({"presentValue": 120})),
        json!({"l3": 120, "brightness_l3": 120})
    );
    let r = set_on(&reg, &def, &dev, "l2", json!("12.5"));
    assert_eq!(
        (write_of(&r.actions[0]).1, write_endpoint(&r.actions[0])),
        (&("presentValue".into(), Some(0x39), json!(12.5)), Some(2))
    );
    let r = set_on(&reg, &def, &dev, "l3", json!(100));
    assert_eq!(
        (write_of(&r.actions[0]).1, write_endpoint(&r.actions[0])),
        (&("currentLevel".into(), Some(0x20), json!(100)), Some(3))
    );
    // no such endpoint: nothing
    assert!(set_on(&reg, &def, &dev, "l9", json!(1)).actions.is_empty());
}

#[test]
fn ptvo_uart_and_senseair_calibration() {
    let reg = registry();
    let dev = with_endpoints(
        "msh.AirQMon",
        &[(1, &[0, 18, 20]), (2, &[12]), (3, &[12]), (4, &[12])],
    );
    let def = def_of(&reg, &dev, "msh.AirQMon");
    let text = report("genMultistateValue", 1, json!({"stateText": [72, 105]}));
    // herdsman's Array.toString()
    assert_eq!(convert(&reg, &def, &dev, text), json!({"action": "72,105"}));
    let codes = report("genMultistateValue", 1, json!({"stateText": [1, 200]}));
    assert_eq!(
        convert(&reg, &def, &dev, codes),
        json!({"action": [1, 200]})
    );
    let r = set_on(&reg, &def, &dev, "action", json!("hello"));
    assert_eq!(
        (write_of(&r.actions[0]).1, write_endpoint(&r.actions[0])),
        (&("14".into(), Some(0x42), json!("hello")), Some(1))
    );
    let r = set_on(&reg, &def, &dev, "calibrate", json!("ZERO"));
    assert_eq!(
        write_of(&r.actions[0]),
        ("genAnalogInput", &("85".into(), Some(0x39), json!(0)), None)
    );
}

#[test]
fn xyzroe_zigusb() {
    let reg = registry();
    let eps: Vec<(u8, &[u16])> = [1, 2, 4, 5].map(|i| (i, &[0u16, 6, 7, 12][..])).to_vec();
    let dev = with_endpoints("ZigUSB", &eps);
    let def = def_of(&reg, &dev, "ZigUSB");
    let config = json!({"switchType": 2, "16385": 1, "16386": 6});
    assert_eq!(
        convert(&reg, &def, &dev, report("genOnOffSwitchCfg", 1, config)),
        json!({"button_mode_l1": "multi_click", "link_to_output_l1": "yes", "bind_command_l1": "recall_scene_0"})
    );
    // the output's state is the inverse of onOff
    assert_eq!(
        convert(&reg, &def, &dev, report("genOnOff", 1, json!({"onOff": 1}))),
        json!({"state_l1": "OFF"})
    );
    let current = json!({"presentValue": 1.2345, "description": "A,x1"});
    assert_eq!(
        convert(&reg, &def, &dev, report("genAnalogInput", 2, current)),
        json!({"l2": 1.235, "device_l2": "x1", "current_l2": 1.23})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            report("genAnalogInput", 5, json!({"presentValue": 100}))
        ),
        json!({"l5": 100, "uptime_l5": 100})
    );
    let press = report("genMultistateInput", 1, json!({"presentValue": 3}));
    assert_eq!(
        convert(&reg, &def, &dev, press),
        json!({"action": "tripple_l1"})
    );

    let state = |message: Json, cached: Json| {
        let (r, _) = set_routed_with(
            &reg,
            &def,
            &dev,
            Some("l1"),
            &data(cached),
            &data(message),
            "state",
        )?;
        anyhow::Ok(r)
    };
    // "OFF" sends on
    let r = state(json!({"state": "OFF"}), json!({})).unwrap();
    assert_eq!(command_of(&r.actions[0]), ("genOnOff", 1, &[][..]));
    assert_eq!(Json::Object(r.state), json!({"state": "OFF"}));
    let r = state(json!({"state": "ON", "on_time": 2.5}), json!({})).unwrap();
    assert_eq!(
        command_of(&r.actions[0]),
        ("genOnOff", 0x42, &[0, 25, 0, 0, 0][..])
    );
    let r = state(json!({"state": "toggle"}), json!({"state_l1": "OFF"})).unwrap();
    assert_eq!(command_of(&r.actions[0]), ("genOnOff", 2, &[][..]));
    assert_eq!(Json::Object(r.state), json!({"state": "OFF"}));
    let err = state(json!({"state": "bogus"}), json!({})).unwrap_err();
    assert!(
        err.to_string()
            .contains("'bogus' not allowed, choose between: toggle,off,on"),
        "{err}"
    );
    let r = set_on(&reg, &def, &dev, "link_to_output", json!("yes"));
    assert_eq!(
        write_of(&r.actions[0]),
        (
            "genOnOffSwitchCfg",
            &("16385".into(), Some(0x20), json!(1)),
            None
        )
    );
}

#[test]
fn xyzroe_zigdc() {
    let reg = registry();
    let eps: Vec<(u8, &[u16])> = [1, 2, 3, 5, 6, 7, 8]
        .map(|i| (i, &[0u16, 6, 7, 12, 18][..]))
        .to_vec();
    let dev = with_endpoints("ZigDC", &eps);
    let def = def_of(&reg, &dev, "ZigDC");
    let config = json!({"switchType": 255, "switchActions": 2, "16386": 1});
    assert_eq!(
        convert(&reg, &def, &dev, report("genOnOffSwitchCfg", 7, config)),
        json!({"switch_type_l7": "reset_to_defaults", "switch_actions_l7": "toggle", "bind_command_l7": "toggle"})
    );
    // current ×30, its power from the channel's voltage in the state
    let current = report(
        "genAnalogInput",
        3,
        json!({"presentValue": 0.5, "description": "A,41-2"}),
    );
    assert_eq!(
        convert_in(&reg, &def, &dev, json!({"voltage_ch2": 12}), current),
        json!({"power_ch2": 180, "current_ch2": 15})
    );
    let voltage = report(
        "genAnalogInput",
        3,
        json!({"presentValue": 12.2, "description": "V,40-1"}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, voltage),
        json!({"power_ch4": null, "voltage_ch4": 12.2})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            report("genAnalogInput", 1, json!({"presentValue": 77}))
        ),
        json!({"uptime": 77})
    );
    let r = set_on(&reg, &def, &dev, "interval", json!("30"));
    let Action::Zcl(ZclAction::ConfigureReporting {
        endpoint, min, max, ..
    }) = &r.actions[0]
    else {
        panic!("not a report: {:?}", r.actions);
    };
    assert_eq!((*endpoint, *min, *max), (Some(2), 30, 30));
}
