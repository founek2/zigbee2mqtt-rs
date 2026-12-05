//! Smaller legacy converters and the `numeric` presets (`m.co2`).

use serde_json::{Value as Json, json};

use super::*;

fn meta<'a>(
    reg: &'a Registry,
    def: &'a Definition,
    dev: &'a DeviceRecord,
    options: &'a Payload,
) -> Meta<'a> {
    Meta {
        store: reg.store(),
        target: ConvertTarget::None,
        endpoint_name: None,
        endpoints: &def.endpoints,
        model: &def.model,
        device: dev,
        options,
        state: options,
        message: options,
    }
}

fn timers(actions: &[Action]) -> Vec<(&str, u64)> {
    actions
        .iter()
        .filter_map(|a| match a {
            Action::Timer { key, ms, .. } => Some((key.as_str(), *ms)),
            _ => None,
        })
        .collect()
}

#[test]
fn ias_smoke_alarm_1_bits() {
    let reg = registry();
    let def = reg.find(Some("SMOK_V16"), None).expect("HS1SA-E");
    let dev = device("SMOK_V16");
    // smoke, tamper and battery defect
    let p = convert(
        &reg,
        &def,
        &dev,
        msg(
            "ssIasZone",
            "commandStatusChangeNotification",
            json!({"zonestatus": 0b10_0000_0101}),
        ),
    );
    for (key, value) in [
        ("smoke", true),
        ("tamper", true),
        ("battery_low", false),
        ("test", false),
        ("battery_defect", true),
    ] {
        assert_eq!(p[key], json!(value), "{key}");
    }
    // attribute reports use zoneStatus
    let p = convert(
        &reg,
        &def,
        &dev,
        msg("ssIasZone", "attributeReport", json!({"zoneStatus": 8})),
    );
    assert_eq!(
        (&p["smoke"], &p["battery_low"]),
        (&json!(false), &json!(true))
    );
}

#[test]
fn occupancy_start_and_stop() {
    let reg = registry();
    let def = reg
        .find(Some("ZHA-PIRSensor"), Some("Leedarson"))
        .expect("5AA-SS-ZA-H0");
    let dev = tuya_device("ZHA-PIRSensor", "Leedarson");
    let report = |o: u8| {
        msg(
            "msOccupancySensing",
            "attributeReport",
            json!({"occupancy": o}),
        )
    };
    assert_eq!(
        convert(&reg, &def, &dev, report(1)),
        json!({"occupancy": true})
    );
    assert_eq!(
        convert(&reg, &def, &dev, report(2)),
        json!({"occupancy": false})
    );
    // no_occupancy_since counts from the end of the motion ("start" on occupancy false)
    let options = data(json!({"no_occupancy_since": [10, 60]}));
    let m = meta(&reg, &def, &dev, &options);
    assert_eq!(
        timers(&reg.respond(&def, &report(0), &m)),
        [
            ("no_occupancy_since_1", 10_000),
            ("no_occupancy_since_1", 60_000)
        ]
    );
    let stop = reg.respond(&def, &report(1), &m);
    assert!(timers(&stop).is_empty());
    assert!(stop.contains(&Action::CancelTimers {
        key: "no_occupancy_since_1".into()
    }));
}

#[test]
fn ias_occupancy_alarm_1_with_timeout_clears() {
    let reg = registry();
    let def = reg
        .find(Some("5e56b9c85b6e4fcaaaad3c1319e16c57"), None)
        .expect("MS-20-Z");
    let dev = device("5e56b9c85b6e4fcaaaad3c1319e16c57");
    let notification = msg(
        "ssIasZone",
        "commandStatusChangeNotification",
        json!({"zonestatus": 1}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, notification.clone()),
        json!({"occupancy": true, "tamper": false, "battery_low": false})
    );
    let empty = Payload::new();
    assert_eq!(
        timers(&reg.respond(&def, &notification, &meta(&reg, &def, &dev, &empty))),
        [("occupancy_timer_1", 90_000)]
    );
    let off = data(json!({"occupancy_timeout": 0}));
    assert!(timers(&reg.respond(&def, &notification, &meta(&reg, &def, &dev, &off))).is_empty());
    // `options.occupancy_timeout != null ? Number(options.occupancy_timeout) : 90`
    for (option, ms) in [
        (json!(null), 90_000),
        (json!("30"), 30_000),
        (json!("0x10"), 16_000),
    ] {
        let options = data(json!({ "occupancy_timeout": option }));
        assert_eq!(
            timers(&reg.respond(&def, &notification, &meta(&reg, &def, &dev, &options))),
            [("occupancy_timer_1", ms)],
            "{option}"
        );
    }
}

#[test]
fn identify_and_move_to_color_temp_actions() {
    let reg = registry();
    let def = reg.find(Some("RC 210"), None).expect("RC 210");
    let dev = device("RC 210");
    let mut m = msg(
        "lightingColorCtrl",
        "commandMoveToColorTemp",
        json!({"colortemp": 300, "transtime": 5}),
    );
    m.tsn = 77;
    assert_eq!(
        convert(&reg, &def, &dev, m),
        json!({"action": "color_temperature_move", "action_color_temperature": 300, "action_transition_time": 5})
    );

    let def = reg.find(Some("SmartPlug51AU"), None).expect("AU-A1ZBPIA");
    let dev = device("SmartPlug51AU");
    let p = convert(
        &reg,
        &def,
        &dev,
        msg("genIdentify", "attributeReport", json!({})),
    );
    assert_eq!(p["action"], json!("identify"));
}

#[test]
fn co2_preset_scales_and_reports_fractions() {
    let reg = registry();
    let def = reg
        .find(Some("Air Quality Sensor Nexelec"), None)
        .expect("Open'R");
    let dev = device("Air Quality Sensor Nexelec");
    // `value / scale` (400.00000000000006), rounded to co2's default precision (0) by
    // `postProcessConvertedFromZigbeeMessage`
    let p = convert(
        &reg,
        &def,
        &dev,
        msg("msCO2", "attributeReport", json!({"measuredValue": 0.0004})),
    );
    assert_eq!(p["co2"], json!(400));
    assert!(
        flat_configure(&def).contains(&Action::Zcl(ZclAction::ConfigureReporting {
            endpoint: None,
            cluster: "msCO2".into(),
            attribute: "measuredValue".into(),
            min: 10,
            max: 3600,
            change: json!(0.00005),
        }))
    );
}

#[test]
fn commands_color_ctrl_actions() {
    let reg = registry();
    let def = reg.find(Some("Lighting Switch"), None).expect("BN-600087");
    let dev = device("Lighting Switch");
    let mut tsn = 10;
    let mut command = |name: &str, data: Json| {
        let mut m = msg("lightingColorCtrl", name, data);
        tsn += 1;
        m.tsn = tsn;
        convert(&reg, &def, &dev, m)
    };
    assert_eq!(
        command(
            "commandStepColorTemp",
            json!({"stepmode": 1, "stepsize": 30, "transtime": 5, "minimum": 0, "maximum": 0})
        ),
        json!({"action": "color_temperature_step_up_1", "action_step_size": 30,
               "action_color_temperature_delta": 30, "action_transition_time": 0.5})
    );
    assert_eq!(
        command(
            "commandMoveToColor",
            json!({"colorx": 45914, "colory": 19615, "transtime": 0})
        ),
        json!({"action": "color_move_1", "action_color": {"x": 0.701, "y": 0.299},
               "action_transition_time": 0})
    );
    assert_eq!(
        command(
            "commandColorLoopSet",
            json!({"updateflags": 7, "action": 1, "direction": 1, "time": 10, "starthue": 0})
        ),
        json!({"action": "color_loop_set_1",
               "action_update_flags": {"action": true, "direction": true, "time": true, "start_hue": false},
               "action_action": "activate_from_color_loop_start_enhanced_hue",
               "action_direction": "increment", "action_time": 10, "action_start_hue": 0})
    );
    // getFromLookup throws for an unknown move mode: nothing published
    assert_eq!(
        command(
            "commandMoveColorTemp",
            json!({"movemode": 2, "rate": 1, "minimum": 0, "maximum": 0})
        ),
        json!({})
    );
}
