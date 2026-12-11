//! easyiot.ts local converters (devices/easyiot/base/local.rhai): the tunnel devices (IR remote,
//! MP3 player, RS485 / RS232), the radar sensor and the door lock. Expected values from
//! herdsman-converters 26.125.0, run in node on the same messages.

use serde_json::json;

use super::*;

fn easyiot(reg: &Registry, model: &str) -> (Arc<Definition>, DeviceRecord) {
    let dev = tuya_device(model, "easyiot");
    let def = reg.find_device(&dev).expect("definition");
    assert_eq!(def.model, model);
    (def, dev)
}

fn set(
    reg: &Registry,
    def: &Definition,
    dev: &DeviceRecord,
    key: &str,
    value: Json,
) -> anyhow::Result<SetResult> {
    set_with(reg, def, dev, json!({}), json!({ key: value }), key)
}

/// The data of a `transferData` (command 2) on `tunnel` (`[tunnelId (uint16 LE), data..]` on the wire).
fn tunnel_data(def: &Definition, r: &SetResult, tunnel: u8) -> Vec<u8> {
    let Action::Zcl(ZclAction::Command(c)) = &r.actions[0] else {
        panic!("{:?}", r.actions)
    };
    assert!(c.disable_default_response);
    let (cluster, id, payload) = command_in(def, &r.actions[0]);
    assert_eq!(
        (cluster, id, &payload[..2]),
        ("seTunneling", 2, &[tunnel, 0][..])
    );
    payload[2..].to_vec()
}

fn transfer(data: &[u8]) -> ZclMessage {
    msg(
        "seTunneling",
        "commandTransferData",
        json!({"tunnelID": 0, "data": data}),
    )
}

#[test]
fn ir_remote() {
    let reg = registry();
    let (def, dev) = easyiot(&reg, "ZB-IR01");
    assert_eq!(
        convert(&reg, &def, &dev, transfer(&[0x0a, 0xff, 1])),
        json!({"last_received_command": "0aff01"})
    );
    let set = |key, value| set(&reg, &def, &dev, key, value);
    // Buffer.from(.., "hex") stops at the first pair that isn't hex
    assert_eq!(
        tunnel_data(&def, &set("send_command", json!("0aFF01z")).unwrap(), 0),
        [10, 255, 1]
    );
    let err = set("send_command", json!("")).unwrap_err().to_string();
    assert!(err.contains("There is no IR code to send"), "{err}");

    let r = set("ac_power", json!("off")).unwrap();
    assert_eq!(tunnel_data(&def, &r, 0), [134, 1, 0, 1, 0, 134]);
    assert_eq!(Json::Object(r.state), json!({"ac_power": "off"}));
    let err = set("ac_power", json!("ON")).unwrap_err().to_string();
    assert!(err.contains("ac_power must be 'on' or 'off'"), "{err}");
    assert_eq!(
        tunnel_data(&def, &set("ac_temperature", json!(24)).unwrap(), 0),
        [134, 1, 2, 8, 0, 141]
    );
    let err = set("ac_temperature", json!(24.5)).unwrap_err().to_string();
    assert!(err.contains("ac_temperature must be 16-32"), "{err}");
    assert_eq!(
        tunnel_data(&def, &set("ac_mode", json!("heating")).unwrap(), 0),
        [134, 1, 1, 4, 0, 130]
    );
    let err = set("ac_mode", json!("x")).unwrap_err().to_string();
    assert!(
        err.contains(
            "ac_mode must be one of: auto, cooling, dehumidification, air_supply, heating"
        ),
        "{err}"
    );
    assert_eq!(
        tunnel_data(&def, &set("ac_wind_speed", json!("high")).unwrap(), 0),
        [134, 1, 4, 3, 0, 128]
    );

    let model = json!({"ac_brand": "samsung(xx)(300-319)", "ac_kfid_offset": 301});
    let r = set("ac_kfid_offset_model", model.clone()).unwrap();
    assert_eq!(tunnel_data(&def, &r, 0), [128, 1, 1, 45, 0, 173]);
    assert_eq!(Json::Object(r.state), json!({"kfid_offset": model}));
    let err = set(
        "ac_kfid_offset_model",
        json!({"ac_brand": "haier(xx)(20-39)", "ac_kfid_offset": 300}),
    )
    .unwrap_err()
    .to_string();
    assert!(
        err.contains("ac_kfid_offset 300 is out of range for brand haier (valid range: 20-39)"),
        "{err}"
    );
    let err = set(
        "ac_kfid_offset_model",
        json!({"ac_brand": "nobrand", "ac_kfid_offset": 3}),
    )
    .unwrap_err()
    .to_string();
    assert!(
        err.contains(
            "ac_brand must be one of: gree, haier, midea, changhong, chigo, aux, tcl, hisense"
        ),
        "{err}"
    );
}

#[test]
fn mp3_player() {
    let reg = registry();
    let (def, dev) = easyiot(&reg, "ZB-SP1000");
    assert_eq!(
        convert(&reg, &def, &dev, transfer(&[0x80, 0, 1, 0x20, 7])),
        json!({"last_received_status": 7})
    );
    assert_eq!(
        convert(&reg, &def, &dev, transfer(&[0x81, 0, 1, 0x20, 7])),
        json!({})
    );
    let r = set(&reg, &def, &dev, "play_voice", json!(300)).unwrap();
    assert_eq!(tunnel_data(&def, &r, 1), [1, 0, 2, 33, 44, 1]);
    let r = set(&reg, &def, &dev, "set_volume", json!(25)).unwrap();
    assert_eq!(tunnel_data(&def, &r, 1), [2, 0, 1, 32, 25]);
}

#[test]
fn serial_config() {
    let reg = registry();
    let (def, dev) = easyiot(&reg, "ZB-RS485");
    let config = json!({"baud_rate": "115200", "parity": "even", "stop_bits": 1.5});
    let r = set(&reg, &def, &dev, "rs485_config", config.clone()).unwrap();
    assert_eq!(
        tunnel_data(&def, &r, 1),
        [1, 2, 4, 35, 0, 194, 1, 0, 5, 2, 1, 48, 1, 9, 2, 1, 48, 1]
    );
    assert_eq!(Json::Object(r.state), json!({"rs485_config": config}));
    let errors = [
        (
            json!({"stop_bits": "3"}),
            "stop_bits must be one of: 1, 2, 1.5",
        ),
        (
            json!({"baud_rate": 7}),
            "baud_rate must be one of: 1200, 2400, 4800, 9600, 19200, 38400, 57600, 115200, 230400, 460800, 921600",
        ),
        (
            json!({}),
            "At least one of baud_rate, parity, or stop_bits must be specified",
        ),
        (
            json!("x"),
            r#"rs485_config must be an object is not a object, got string ("x")"#,
        ),
    ];
    for (value, want) in errors {
        let err = set(&reg, &def, &dev, "rs485_config", value)
            .unwrap_err()
            .to_string();
        assert!(err.contains(want), "{err}");
    }
    // ZB-RS232: the state is still `rs485_config`
    let (def, dev) = easyiot(&reg, "ZB-RS232");
    let r = set(&reg, &def, &dev, "rs232_config", json!({"parity": "odd"})).unwrap();
    assert_eq!(tunnel_data(&def, &r, 1), [5, 2, 1, 48, 2]);
    assert_eq!(
        Json::Object(r.state),
        json!({"rs485_config": {"parity": "odd"}})
    );
}

#[test]
fn radar_sensor() {
    let reg = registry();
    let (def, dev) = easyiot(&reg, "ZB-24GMS02");
    assert_eq!(
        convert(&reg, &def, &dev, transfer(&[3, 6, 1, 0x20, 42])),
        json!({"auto_calibration_progress": 42})
    );
    let occupancy = |v| {
        convert(
            &reg,
            &def,
            &dev,
            msg(
                "occupancySensing",
                "attributeReport",
                json!({"occupancy": v}),
            ),
        )
    };
    assert_eq!(occupancy(1), json!({"occupancy": true}));
    assert_eq!(occupancy(3), json!({"occupancy": false}));

    let set = |key, value| set(&reg, &def, &dev, key, value);
    let r = set("detection_range", json!("2.35")).unwrap();
    assert_eq!(tunnel_data(&def, &r, 1), [7, 6, 1, 32, 24]);
    assert_eq!(Json::Object(r.state), json!({"detection_range": 2.35}));
    let err = set("detection_range", json!(12)).unwrap_err().to_string();
    assert!(
        err.contains("detection_range must be between 0.7 and 10 meters"),
        "{err}"
    );
    let r = set("work_mode", json!("radarOnly")).unwrap();
    assert_eq!(
        write_of(&r.actions[0]),
        (
            "occupancySensing",
            &("65025".into(), Some(0x30), json!(2)),
            None
        )
    );
    let r = set("pir_u2o_delay", json!(30)).unwrap();
    assert_eq!(
        write_of(&r.actions[0]),
        (
            "occupancySensing",
            &("17".into(), Some(0x21), json!(30)),
            None
        )
    );
    let err = set("ultrasonic_u2o_delay", json!(1.5))
        .unwrap_err()
        .to_string();
    assert!(
        err.contains("ultrasonic_u2o_delay must be an integer between 0 and 65535"),
        "{err}"
    );
    let r = set(
        "auto_calibration",
        json!({"motion_coef": 300, "hold_coef": "x"}),
    )
    .unwrap();
    assert_eq!(tunnel_data(&def, &r, 1), [1, 6, 6, 76, 44, 1, 30, 0, 30, 0]);
    assert_eq!(
        Json::Object(r.state),
        json!({"auto_calibration_started": true, "auto_calibration": {"motion_coef": 300, "hold_coef": 30, "micro_coef": 30}})
    );
}

#[test]
fn door_lock() {
    let reg = registry();
    let (def, dev) = easyiot(&reg, "ZB-ZL01");
    let set = |key, value| set(&reg, &def, &dev, key, value);
    let sent = |r: SetResult| {
        let (cluster, id, payload) = command_in(&def, &r.actions[0]);
        (cluster.to_string(), id, payload)
    };
    let door = || "closuresDoorLock".to_string();
    // the PIN code is `[length, bytes]`, written as an octet string (with its own length)
    assert_eq!(
        sent(set("unlock_door", json!("1234")).unwrap()),
        (door(), 1, &[5, 4, 49, 50, 51, 52][..])
    );
    let err = set("unlock_door", json!(1234)).unwrap_err().to_string();
    assert!(
        err.contains("'PIN code must be a string' is not a string, got number (1234)"),
        "{err}"
    );
    // the custom cluster's timeout is a uint32
    let r = set(
        "unlock_door_with_timeout",
        json!({"pin_code": "12", "timeout": 70000}),
    )
    .unwrap();
    assert_eq!(sent(r), (door(), 3, &[0x70, 0x11, 1, 0, 3, 2, 49, 50][..]));
    let pin = json!({"start_time": 1_000_000_000, "end_time": 1_000_003_600, "userid": 3, "valid_times": 2, "pincode": "99"});
    // 53315200 / 53318800 seconds since 2000
    let r = set("ephemeral_pin_code", pin).unwrap();
    assert_eq!(
        sent(r),
        (
            door(),
            0xb6,
            &[
                0x80, 0x86, 0x2d, 0x03, 0x90, 0x94, 0x2d, 0x03, 3, 0, 2, 2, 57, 57
            ][..]
        )
    );
    let bad =
        json!({"start_time": "1", "end_time": 1, "userid": 3, "valid_times": 2, "pincode": "99"});
    let err = set("ephemeral_pin_code", bad).unwrap_err().to_string();
    assert!(
        err.contains("start_time must be a number (UNIX timestamp in seconds)"),
        "{err}"
    );
    assert_eq!(
        sent(set("ephemeral_clear_pin_code", json!({"userid": 4})).unwrap()),
        (door(), 0xb8, &[4, 0][..])
    );
    assert_eq!(
        sent(set("ephemeral_clear_all_pin_code", json!({})).unwrap()),
        (door(), 0xb9, &[][..])
    );
}
