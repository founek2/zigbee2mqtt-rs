//! Covers: the generic ZCL converters, Tuya datapoint covers and TS130F.

use serde_json::{Value as Json, json};

use super::*;
use crate::CommandKey;
use crate::TimeResponse;

fn meta_with<'a>(
    reg: &'a Registry,
    def: &'a Definition,
    dev: &'a Arc<DeviceRecord>,
    message: &'a Payload,
    state: &'a Payload,
    options: &'a Payload,
) -> SetMeta<'a> {
    Meta::new(def, dev, reg.store(), options, state).for_set(message)
}

fn convert_with(
    reg: &Registry,
    def: &Definition,
    dev: &DeviceRecord,
    m: ZclMessage,
    options: &Payload,
    state: &Payload,
) -> Json {
    let empty = Payload::new();
    let dev = &Arc::new(dev.test_copy());
    let meta = meta_with(reg, def, dev, &empty, state, options);
    Json::Object(reg.convert_from_zigbee(def, &m, &meta.meta))
}

#[test]
fn zcl_cover_position_and_inversion() {
    let reg = registry();
    let dev = device("ZBCurtain");
    let def = reg.find_device(&dev).expect("ZBCurtain");
    let report = |v: u8| {
        msg(
            "closuresWindowCovering",
            "attributeReport",
            json!({"currentPositionLiftPercentage": v}),
        )
    };
    let none = Payload::new();
    // Zigbee 0 = open; zigbee2mqtt 100 = open
    assert_eq!(
        convert_with(&reg, &def, &dev, report(30), &none, &none),
        json!({"position": 70, "state": "OPEN"})
    );
    assert_eq!(
        convert_with(&reg, &def, &dev, report(100), &none, &none),
        json!({"position": 0, "state": "CLOSE"})
    );
    let inverted = data(json!({"invert_cover": true}));
    assert_eq!(
        convert_with(&reg, &def, &dev, report(0), &inverted, &none),
        json!({"position": 0, "state": "CLOSE"})
    );
    // 255 (unknown) is skipped
    assert_eq!(
        convert_with(&reg, &def, &dev, report(255), &none, &none),
        json!({})
    );

    let set = |key: &str, value: Json, options: &Payload| {
        let message = data(json!({ key: value.clone() }));
        let dev = &Arc::new(dev.test_copy());
        let meta = meta_with(&reg, &def, dev, &message, &none, options);
        reg.convert_set(&def, key, &value, &meta).unwrap()
    };
    // goToLiftPercentage 100 - 70 = 30
    let r = set("position", json!(70), &none);
    assert!(
        matches!(&r.actions[..], [Action::Zcl(ZclAction::Command(ZclCommand { command: CommandKey::Id(0x05), payload, .. }))] if payload == &[30])
    );
    assert_eq!(r.state, data(json!({"position": 70})));
    let r = set("position", json!(70), &inverted);
    assert!(
        matches!(&r.actions[..], [Action::Zcl(ZclAction::Command(ZclCommand { command: CommandKey::Id(0x05), payload, .. }))] if payload == &[70])
    );
    // state: open / close / stop commands, no state published
    for (state, cmd) in [("OPEN", 0x00), ("close", 0x01), ("STOP", 0x02)] {
        let r = set("state", json!(state), &none);
        assert!(
            matches!(&r.actions[..], [Action::Zcl(ZclAction::Command(ZclCommand { command, .. }))] if *command == cmd),
            "{state}"
        );
        assert!(r.state.is_empty());
    }
}

#[test]
fn tuya_datapoint_cover_position() {
    let reg = registry();
    let dev = tuya_device("TS0601", "_TZE200_eqpaxqdv");
    let def = reg.find_device(&dev).expect("PIMS3028");
    let report = msg(
        "manuSpecificTuya",
        "commandDataReport",
        json!({"seq": 1, "dpValues": [{"dp": 2, "datatype": 2, "data": [0, 0, 0, 0]}]}),
    );
    let none = Payload::new();
    // coverPosition: the state (0 is CLOSE) is published with the position
    assert_eq!(
        convert_with(&reg, &def, &dev, report.clone(), &none, &none),
        json!({"state": "CLOSE", "position": 0})
    );
    let inverted = data(json!({"invert_cover": true}));
    assert_eq!(
        convert_with(
            &reg,
            &def,
            &dev,
            ZclMessage { tsn: 2, ..report },
            &inverted,
            &none
        ),
        json!({"state": "OPEN", "position": 100})
    );
}

#[test]
fn ts130f_stale_position_is_corrected() {
    let reg = registry();
    let dev = tuya_device("TS130F", "_TZ3000_yruungrl");
    let def = reg.find_device(&dev).expect("B4Z");
    let none = Payload::new();
    // commanded from 20 to 60 (coverInverted: the device reports the position as it is)
    let state = data(json!({"position": 20}));
    let message = data(json!({"position": 60}));
    let dev = &Arc::new(dev.test_copy());
    let meta = meta_with(&reg, &def, dev, &message, &state, &none);
    let r = reg
        .convert_set(&def, "position", &json!(60), &meta)
        .unwrap();
    assert!(
        matches!(&r.actions[..], [Action::Zcl(ZclAction::Command(ZclCommand { command: CommandKey::Id(0x05), payload, .. }))] if payload == &[60])
    );
    let report = |tsn: u8, position: u8, moving: u8| ZclMessage {
        tsn,
        ..msg(
            "closuresWindowCovering",
            "attributeReport",
            json!({"currentPositionLiftPercentage": position, "tuyaMovingState": moving}),
        )
    };
    // moving (DOWN) and reaching the target, then a STOP report of the stale start position
    let out = convert_with(&reg, &def, dev, report(1, 60, 2), &none, &state);
    assert_eq!(out["position"], 60);
    let stop = report(2, 20, 1);
    let out = convert_with(&reg, &def, dev, stop.clone(), &none, &state);
    assert_eq!(
        out["position"], 60,
        "corrected to the position reported while moving"
    );
    assert_eq!(out["state"], "OPEN");
    // ... and the device is told the corrected position
    let empty = Payload::new();
    let dev = &Arc::new(dev.test_copy());
    let meta = meta_with(&reg, &def, dev, &empty, &state, &none);
    assert!(matches!(
        &reg.respond(&def, &stop, &meta.meta)[..],
        [Action::Optional(a)] if matches!(&**a, Action::Zcl(ZclAction::Write { attributes, .. }) if attributes[0].0 == "currentPositionLiftPercentage" && attributes[0].2 == json!(60))
    ));
    // other manufacturers: as reported
    let dev = tuya_device("TS130F", "_TZ3000_cet6ch1r");
    convert_with(&reg, &def, &dev, report(3, 60, 2), &none, &state);
    assert_eq!(
        convert_with(&reg, &def, &dev, report(4, 20, 1), &none, &state)["position"],
        20
    );
}

#[test]
fn shelly_cover_tilt_option() {
    let reg = registry();
    let def = reg
        .index()
        .iter()
        .position(|e| &*e.model == "S4SW-002P16EU-COVER")
        .and_then(|i| reg.definition(i))
        .expect("S4SW-002P16EU-COVER");
    let dev = shelly_device("2PM", "0x8c65a3fffe000099");
    let cover = |options: Json| -> Json {
        let options = data(options);
        def.exposes_for_with(Some(&dev), &options)
            .into_iter()
            .find(|e| e.kind == "cover")
            .map(|e| {
                json!(
                    e.features
                        .unwrap()
                        .iter()
                        .map(|f| f.name.clone().unwrap())
                        .collect::<Vec<_>>()
                )
            })
            .unwrap()
    };
    assert_eq!(cover(json!({})), json!(["state", "position", "tilt"]));
    assert_eq!(
        cover(json!({"cover_tilt_enabled": "false"})),
        json!(["state", "position"])
    );
}

#[test]
fn zcl_thermostat_trvzb() {
    let reg = registry();
    let dev = device("TRVZB");
    let def = reg.find_device(&dev).expect("TRVZB");
    let none = Payload::new();
    let report = msg(
        "hvacThermostat",
        "attributeReport",
        json!({"localTemp": 2150, "localTemperatureCalibration": -5, "occupiedHeatingSetpoint": 2000, "systemMode": 4, "runningState": 1}),
    );
    assert_eq!(
        convert_with(&reg, &def, &dev, report, &none, &none),
        json!({"local_temperature": 21.5, "local_temperature_calibration": -0.5, "occupied_heating_setpoint": 20, "system_mode": "heat", "running_state": "heat"})
    );
    let set = |key: &str, value: Json, message: Json| {
        let message = data(message);
        let dev = &Arc::new(dev.test_copy());
        let meta = meta_with(&reg, &def, dev, &message, &none, &none);
        reg.convert_set(&def, key, &value, &meta).unwrap()
    };
    let written = |r: &SetResult| match &r.actions[0] {
        Action::Zcl(ZclAction::Write { attributes, .. }) => {
            (attributes[0].0.clone(), attributes[0].2.clone())
        }
        a => panic!("{a:?}"),
    };
    // half degrees: 21.3 -> 21.5
    let r = set(
        "occupied_heating_setpoint",
        json!(21.3),
        json!({"occupied_heating_setpoint": 21.3}),
    );
    assert_eq!(written(&r), ("occupiedHeatingSetpoint".into(), json!(2150)));
    let r = set("system_mode", json!("auto"), json!({"system_mode": "auto"}));
    assert_eq!(written(&r), ("systemMode".into(), json!(1)));
    let r = set(
        "local_temperature_calibration",
        json!(-1.2),
        json!({"local_temperature_calibration": -1.2}),
    );
    assert_eq!(
        written(&r),
        ("localTemperatureCalibration".into(), json!(-12))
    );
    // weekly schedule: monday (bit 1), heat mode, 00:00/20 and 06:30/22.5
    let r = set(
        "weekly_schedule_monday",
        json!("00:00/20 06:30/22.5"),
        json!({"weekly_schedule_monday": "00:00/20 06:30/22.5"}),
    );
    assert!(
        matches!(&r.actions[..], [Action::Zcl(ZclAction::Command(ZclCommand { cluster, command: CommandKey::Id(0x01), payload, .. }))]
            if cluster == "hvacThermostat" && payload == &[2, 0b10, 1, 0, 0, 0xd0, 0x07, 0x86, 0x01, 0xca, 0x08]),
        "{:?}",
        r.actions
    );
    // timer mode target: 0 (no timer) isn't published
    let timer = |v: i64, tsn: u8| ZclMessage {
        tsn,
        ..msg(
            "customSonoffTrvzb",
            "attributeReport",
            json!({"temporaryModeTemp": v}),
        )
    };
    assert_eq!(
        convert_with(&reg, &def, &dev, timer(0, 2), &none, &none),
        json!({})
    );
    assert_eq!(
        convert_with(&reg, &def, &dev, timer(2250, 3), &none, &none),
        json!({"timer_mode_target_temp": 22.5})
    );
    assert_eq!(def.time_response, Some(TimeResponse::Unix));
}

#[test]
fn nous_h1z_saswell_datapoints() {
    let reg = registry();
    let dev = tuya_device("TS0601", "_TZE200_3ymoslep");
    let def = reg.find_device(&dev).expect("H1Z");
    assert_eq!(def.model, "H1Z");
    let none = Payload::new();
    let dp = |tsn: u8, dp: u8, datatype: u8, data: Json| ZclMessage {
        tsn,
        ..msg(
            "manuSpecificTuya",
            "commandDataReport",
            json!({"seq": 1, "dpValues": [{"dp": dp, "datatype": datatype, "data": data}]}),
        )
    };
    assert_eq!(
        convert_with(
            &reg,
            &def,
            &dev,
            dp(1, 102, 2, json!([0, 0, 0, 215])),
            &none,
            &none
        ),
        json!({"local_temperature": 21.5})
    );
    assert_eq!(
        convert_with(&reg, &def, &dev, dp(2, 3, 1, json!([1])), &none, &none),
        json!({"heating": "ON", "running_state": "heat"})
    );
    // `value << 8` in herdsman's getDataValue overflows to a signed 32 bit value: -2
    assert_eq!(
        convert_with(
            &reg,
            &def,
            &dev,
            dp(3, 27, 2, json!([0xff, 0xff, 0xff, 0xfe])),
            &none,
            &none
        ),
        json!({"local_temperature_calibration": -2})
    );
    let message = data(json!({"system_mode": "auto"}));
    let dev = &Arc::new(dev.test_copy());
    let meta = meta_with(&reg, &def, dev, &message, &none, &none);
    let r = reg
        .convert_set(&def, "system_mode", &json!("auto"), &meta)
        .unwrap();
    // `await utils.sleep(3000)` between the two datapoints
    assert!(
        matches!(
            &r.actions[..],
            [Action::Zcl(_), Action::Wait { ms: 3000 }, Action::Zcl(_)]
        ),
        "{:?}",
        r.actions
    );
    assert!(r.state.is_empty(), "herdsman publishes no state for /set");
}
