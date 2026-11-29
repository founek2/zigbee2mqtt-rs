use serde_json::{Value as Json, json};

use super::*;

#[test]
fn tuya_base_answers_time_sync_and_gateway_status() {
    let reg = registry();
    let def = reg.find(Some("TS011F"), Some("_TZ3000_2iiimqs9")).unwrap();
    let dev = tuya_device("TS011F", "_TZ3000_2iiimqs9");
    let state = Payload::new();
    let respond = |options: Json, msg_type: &str| {
        let options = options.as_object().cloned().unwrap();
        let meta = Meta {
            store: reg.store(),
            endpoint_name: None,
            endpoints: &NO_ENDPOINTS,
            model: &def.model,
            device: &dev,
            options: &options,
            state: &state,
            message: &Payload::new(),
        };
        reg.respond(&def, &msg("manuSpecificTuya", msg_type, json!({})), &meta)
    };
    // default time_start "off": no reply
    assert!(respond(json!({}), "commandMcuSyncTime").is_empty());
    let r = respond(json!({"time_start": "1970"}), "commandMcuSyncTime");
    assert!(
        matches!(&r[..], [Action::Zcl(ZclAction::Command { command: 0x24, cluster_specific: true, payload, .. })] if payload.len() == 10 && payload[..2] == [8, 0])
    );
    let r = respond(json!({}), "commandMcuGatewayConnectionStatus");
    assert!(
        matches!(&r[..], [Action::Zcl(ZclAction::Command { command: 0x25, payload, disable_response: true, .. })] if payload == &[1, 0, 1])
    );

    // 2024-01-01T00:00:00Z, UTC+1
    let p = vendors::tuya::sync_time_payload("2000", 1_704_067_200, 3600);
    let utc = 1_704_067_200u32 - 946_684_800;
    assert_eq!(p[2..6], utc.to_be_bytes());
    assert_eq!(p[6..10], (utc + 3600).to_be_bytes());
}

#[test]
fn ts0205_smoke_2_definition_matches_zigbee2mqtt() {
    let reg = registry();
    let def = reg
        .find(Some("TS0205"), Some("_TZ3210_up3pngle"))
        .expect("TS0205_smoke_2 matched");
    assert_eq!(
        (def.model.as_str(), def.vendor.as_str()),
        ("TS0205_smoke_2", "Tuya")
    );
    assert_eq!(
        def.payload(None)["exposes"],
        json!([
            {"name":"battery","label":"Battery","access":5,"type":"numeric","property":"battery","description":"Remaining battery in %",
             "category":"diagnostic","unit":"%","value_max":100,"value_min":0},
            {"name":"smoke","label":"Smoke","access":1,"type":"binary","property":"smoke",
             "description":"Indicates whether the device detected smoke","value_on":true,"value_off":false},
            {"name":"tamper","label":"Tamper","access":1,"type":"binary","property":"tamper",
             "description":"Indicates whether the device is tampered","category":"diagnostic","value_on":true,"value_off":false},
            {"name":"linkquality","label":"Linkquality","access":1,"type":"numeric","property":"linkquality","description":"Link quality (signal strength)",
             "category":"diagnostic","unit":"lqi","value_max":255,"value_min":0}
        ])
    );
    assert_eq!(def.payload(None)["options"], json!([]));
    assert_eq!(
        def.configure,
        vec![
            Action::Zcl(ZclAction::Bind {
                endpoint: None,
                cluster: "genPowerCfg".into()
            }),
            Action::Zcl(ZclAction::ConfigureReporting {
                endpoint: None,
                cluster: "genPowerCfg".into(),
                attribute: "batteryPercentageRemaining".into(),
                min: 3600,
                max: 65000,
                change: json!(0)
            }),
            native_read("genPowerCfg", &["batteryPercentageRemaining"]),
        ]
    );

    let dev = tuya_device("TS0205", "_TZ3210_up3pngle");
    // bit0 = alarm_1 (smoke), bit2 = tamper
    let out = convert(
        &reg,
        &def,
        &dev,
        msg(
            "ssIasZone",
            "commandStatusChangeNotification",
            json!({"zonestatus": 0b101}),
        ),
    );
    assert_eq!(out, json!({"smoke": true, "tamper": true}));
    let out = convert(
        &reg,
        &def,
        &dev,
        msg(
            "ssIasZone",
            "commandStatusChangeNotification",
            json!({"zonestatus": 0}),
        ),
    );
    assert_eq!(out, json!({"smoke": false, "tamper": false}));
    let out = convert(
        &reg,
        &def,
        &dev,
        msg(
            "genPowerCfg",
            "attributeReport",
            json!({"batteryPercentageRemaining": 200}),
        ),
    );
    assert_eq!(out, json!({"battery": 100}));
}

#[test]
fn qt06_2_tuya_datapoints() {
    let reg = registry();
    let def = reg
        .find(Some("TS0601"), Some("_TZE200_a7sghmms"))
        .expect("QT06_2");
    assert_eq!(
        (def.model.as_str(), def.vendor.as_str()),
        ("QT06_2", "GIEX")
    );
    assert_eq!(
        reg.find(Some("TS0601"), Some("_TZE204_7ytb3h8u"))
            .unwrap()
            .model,
        "GX02"
    );
    assert!(
        def.payload(None)["options"][0]["description"]
            .as_str()
            .unwrap()
            .ends_with("Default for this device: \"1970\"")
    );
    let dev = tuya_device("TS0601", "_TZE200_a7sghmms");
    let report = |dps: Json| {
        msg(
            "manuSpecificTuya",
            "commandDataReport",
            json!({"seq": 1, "dpValues": dps}),
        )
    };
    let dp =
        |dp: u8, datatype: u8, data: Json| json!({"dp": dp, "datatype": datatype, "data": data});
    assert_eq!(
        convert(&reg, &def, &dev, report(json!([dp(2, 1, json!([1]))]))),
        json!({"state": "ON"})
    );
    assert_eq!(
        convert(&reg, &def, &dev, report(json!([dp(1, 1, json!([0]))]))),
        json!({"mode": "duration"})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            report(json!([dp(108, 2, json!([0, 0, 0, 87]))]))
        ),
        json!({"battery": 87})
    );
    let duration: Vec<u8> = b"00:10:00,0".to_vec();
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            report(json!([dp(114, 3, json!(duration))]))
        ),
        json!({"last_irrigation_duration": "00:10:00"})
    );
    // first known datapoint wins, unknown ones are skipped
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            report(json!([
                dp(77, 2, json!([0, 0, 0, 1])),
                dp(111, 2, json!([0, 0, 0, 25])),
                dp(2, 1, json!([0]))
            ]))
        ),
        json!({"water_consumed": 25})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            report(json!([
                dp(106, 2, json!([0, 0, 0, 1])),
                dp(2, 1, json!([0]))
            ]))
        ),
        json!({})
    );

    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({"mode": "duration"}),
        json!({"irrigation_target": 5}),
        "irrigation_target",
    )
    .unwrap();
    let (cluster, id, p) = command_of(&r.actions[0]);
    assert_eq!(
        (cluster, id, &p[2..]),
        ("manuSpecificTuya", 0x00, &[104u8, 2, 0, 4, 0, 0, 0, 10][..])
    );
    assert_eq!(Json::Object(r.state), json!({"irrigation_target": 10}));
    let r = set_with(&reg, &def, &dev, json!({}), json!({"state": "ON"}), "state").unwrap();
    assert_eq!(&command_of(&r.actions[0]).2[2..], &[2u8, 1, 0, 1, 1]);
    assert!(r.state.is_empty());
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"mode": "capacity"}),
        "mode",
    )
    .unwrap();
    assert_eq!(&command_of(&r.actions[0]).2[2..], &[1u8, 1, 0, 1, 1]);

    // tuyaBase({forceTimeUpdates, timeStart: "1970"}): the time is pushed on the first message, then hourly
    let meta = Meta {
        store: reg.store(),
        endpoint_name: None,
        endpoints: &NO_ENDPOINTS,
        model: &def.model,
        device: &dev,
        options: &Payload::new(),
        state: &Payload::new(),
        message: &Payload::new(),
    };
    let r = reg.respond(&def, &report(json!([])), &meta);
    assert!(matches!(
        &r[..],
        [Action::Zcl(ZclAction::Command { command: 0x24, .. })]
    ));
    assert!(reg.respond(&def, &report(json!([])), &meta).is_empty());
    assert!(matches!(
        &reg.respond(
            &def,
            &msg("manuSpecificTuya", "commandMcuSyncTime", json!({})),
            &meta
        )[..],
        [Action::Zcl(ZclAction::Command { command: 0x24, .. })]
    ));
}

/// The device conditions of herdsman's predicates survive the script (TS011F_plug_3's metering
/// poll, TS0001_power's reporting at configure).
#[test]
fn tuya_device_conditions_from_scripts() {
    fn conditions(actions: &[Action], out: &mut Vec<DeviceCondition>) {
        for a in actions {
            match a {
                Action::IfDevice {
                    condition,
                    actions,
                    otherwise,
                } => {
                    out.push(condition.clone());
                    conditions(actions, out);
                    conditions(otherwise, out);
                }
                Action::Optional(a) => conditions(std::slice::from_ref(a), out),
                Action::ForEachEndpoint { actions, .. } => conditions(actions, out),
                _ => {}
            }
        }
    }
    let reg = registry();
    let dev = |m: &str, v: u64, sw: Option<&str>| DeviceRecord {
        manuf_name: Some(m.into()),
        app_version: Some(v),
        sw_build_id: sw.map(Into::into),
        ..device("TS011F")
    };
    let plug = reg.find_device(&dev("_TZ3000_x", 160, None)).unwrap();
    assert_eq!(plug.model, "TS011F_plug_3");
    let mut c = vec![];
    for p in &plug.poll {
        conditions(&p.actions, &mut c);
    }
    let metering = c.first().expect("metering poll condition");
    assert!(metering.matches(&dev("_TZ3000_x", 192, None)));
    assert!(metering.matches(&dev("_TZ3000_x", 1, Some("1.0.5\0"))));
    assert!(!metering.matches(&dev("_TZ3000_x", 1, None)));

    let switch = reg.find(Some("TS0001"), Some("_TZ3000_tgddllx4")).unwrap();
    // a white label of TS0001_power, which shares its configure
    assert_eq!(switch.model, "CR-MNZ1");
    let mut c = vec![];
    conditions(&switch.configure, &mut c);
    let polled = c.first().expect("configure condition");
    let sw = |m: &str, v: u64| DeviceRecord {
        manuf_name: Some(m.into()),
        app_version: Some(v),
        ..device("TS0001")
    };
    assert!(polled.matches(&sw("_TZ3000_xkap8wtb", 100)));
    assert!(!polled.matches(&sw("_TZ3000_xkap8wtb", 74)));
    assert!(polled.matches(&sw("_TZ3000_tgddllx4", 1)));
}

fn tuya_meta<'a>(
    reg: &'a Registry,
    def: &'a Definition,
    dev: &'a DeviceRecord,
    message: &'a Payload,
    endpoint: Option<&'a str>,
) -> Meta<'a> {
    Meta {
        store: reg.store(),
        endpoint_name: endpoint,
        endpoints: &def.endpoints,
        model: &def.model,
        device: dev,
        options: message,
        state: message,
        message,
    }
}

#[test]
fn ts0726_scenes_and_on_off_options() {
    let reg = registry();
    let tdev = |model: &str, man: &str| {
        let d = tuya_device(model, man);
        (reg.find_device(&d).expect("definition"), d)
    };
    let (def, dev) = tdev("TS0726", "_TZ3002_1s0vfmtv");
    assert_eq!(def.model, "TS0726_2_gang");
    let scene = cmd("genOnOff", "commandTuyaAction", 2, 1, json!({}));
    assert_eq!(
        convert(&reg, &def, &dev, scene),
        json!({"action": "scene_2"})
    );
    let message = data(json!({"switch_mode": "scene"}));
    let m = tuya_meta(&reg, &def, &dev, &message, Some("l1"));
    let r = reg
        .convert_set(&def, "switch_mode", &json!("scene"), &m)
        .unwrap();
    assert_eq!(
        r.actions,
        vec![Action::Zcl(ZclAction::Write {
            endpoint: None,
            cluster: "manuSpecificTuya3".into(),
            attributes: vec![("53280".into(), Some(0x30), json!(1))],
            manufacturer_code: None,
            disable_response: false,
        })]
    );
    // tuyaOnOff switchMode per endpoint
    let (def, dev) = tdev("TS0726", "_TZ3002_sal078g8");
    let report = cmd(
        "manuSpecificTuya3",
        "attributeReport",
        2,
        1,
        json!({"switchMode": 1}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({"switch_mode_l2": "scene"})
    );
    // powerOnBehavior3: manuSpecificTuya 0x4002 per endpoint
    let (def, dev) = tdev("TS0004", "_TZ3210_iymfxdis");
    let message = data(json!({"power_on_behavior": "previous"}));
    let m = tuya_meta(&reg, &def, &dev, &message, Some("l1"));
    let r = reg
        .convert_set(&def, "power_on_behavior", &json!("previous"), &m)
        .unwrap();
    assert!(
        matches!(&r.actions[0], Action::Zcl(ZclAction::Write { cluster, attributes, .. })
        if cluster == "manuSpecificTuya" && attributes[0] == ("16386".into(), Some(0x30), json!(2)))
    );
    // backlightModeLowMediumHigh
    let (def, dev) = tdev("TS011F", "_TZ3000_mvn6jl7x");
    let report = msg(
        "genOnOff",
        "attributeReport",
        json!({"tuyaBacklightMode": 2}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({"backlight_mode": "high"})
    );
}

#[test]
fn tuya_light_min_brightness_power_on_behavior_and_move_condition() {
    let reg = registry();
    let tdev = |model: &str, man: &str| {
        let d = tuya_device(model, man);
        (reg.find_device(&d).expect("definition"), d)
    };
    // TS0052: minBrightness "attribute", powerOnBehavior, switchType
    let (def, dev) = tdev("TS0052", "_TZ3000_xxxxxxxx");
    assert_eq!(def.model, "TS0052");
    // herdsman parses the first two hex digits: 0x20ff -> 32, but 0x0aff ("aff") -> 0xaf
    for (raw, min) in [(0x20ff, 32), (0x0aff, 0xaf)] {
        let report = msg("genLevelCtrl", "attributeReport", json!({"64512": raw}));
        assert_eq!(
            convert(&reg, &def, &dev, report),
            json!({ "min_brightness": min })
        );
    }
    let message = data(json!({"min_brightness": 10}));
    let m = tuya_meta(&reg, &def, &dev, &message, None);
    let r = reg
        .convert_set(&def, "min_brightness", &json!(10), &m)
        .unwrap();
    assert_eq!(
        r.actions,
        vec![Action::Zcl(ZclAction::Write {
            endpoint: None,
            cluster: "genLevelCtrl".into(),
            attributes: vec![("64512".into(), Some(0x21), json!(0x0aff))],
            manufacturer_code: None,
            disable_response: true,
        })]
    );
    let r = reg
        .convert_set(&def, "power_on_behavior", &json!("previous"), &m)
        .unwrap();
    assert!(
        matches!(&r.actions[0], Action::Zcl(ZclAction::Write { cluster, attributes, .. })
        if cluster == "manuSpecificTuya3" && attributes[0].0 == "powerOnBehavior" && attributes[0].2 == json!(2))
    );

    // TS0505B_1: moveToLevelWithOnOffDisable only for the listed manufacturers
    let level_command = |man: &str| {
        let (def, dev) = tdev("TS0505B", man);
        let message = data(json!({"brightness": 100}));
        let state = data(json!({"state": "ON"}));
        let m = Meta {
            state: &state,
            ..tuya_meta(&reg, &def, &dev, &message, None)
        };
        let r = reg
            .convert_set(&def, "brightness", &json!(100), &m)
            .unwrap();
        match &r.actions[0] {
            Action::Zcl(ZclAction::Command {
                cluster, command, ..
            }) if cluster == "genLevelCtrl" => *command,
            a => panic!("{a:?}"),
        }
    };
    // moveToLevel without on/off, and moveToLevelWithOnOff otherwise
    assert_eq!(level_command("_TZB210_uoiqhjqe"), 0x00);
    assert_eq!(level_command("_TZ3210_xxxxxxxx"), 0x04);
}
