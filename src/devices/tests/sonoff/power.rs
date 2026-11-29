//! SONOFF power monitoring plugs. Expected frames and payloads were produced by running
//! zigbee-herdsman-converters 26.125.0's own converters with a mock endpoint.

use chrono::{Datelike, TimeZone};
use serde_json::{Value as Json, json};

use super::*;

fn plug(model_id: &str, ieee: &str, firmware: Option<&str>) -> DeviceRecord {
    DeviceRecord {
        ieee_addr: ieee.into(),
        sw_build_id: firmware.map(String::from),
        ..device(model_id)
    }
}

fn meta<'a>(
    reg: &'a Registry,
    def: &'a Definition,
    dev: &'a DeviceRecord,
    state: &'a Payload,
) -> Meta<'a> {
    static EMPTY: std::sync::LazyLock<Payload> = std::sync::LazyLock::new(Payload::new);
    Meta {
        store: reg.store(),
        endpoint_name: None,
        endpoints: &def.endpoints,
        model: &def.model,
        device: dev,
        options: &EMPTY,
        state,
        message: &EMPTY,
    }
}

fn convert_in(
    reg: &Registry,
    def: &Definition,
    dev: &DeviceRecord,
    state: Json,
    m: ZclMessage,
) -> Json {
    let state = data(state);
    Json::Object(reg.convert_from_zigbee(def, &m, &meta(reg, def, dev, &state)))
}

fn raw(frame: &[u8]) -> ZclMessage {
    ZclMessage {
        raw: frame.to_vec(),
        ..msg("customClusterEwelink", "raw", json!({}))
    }
}

fn props(def: &Definition, dev: Option<&DeviceRecord>) -> Vec<String> {
    def.exposes_for(dev)
        .iter()
        .filter_map(|e| e.property.clone())
        .collect()
}

/// A stringified JSON state value.
fn parsed(v: &Json) -> Json {
    serde_json::from_str(v.as_str().expect("JSON string")).expect("valid JSON")
}

#[test]
fn sonoff_s60_overload_protection_and_cleared_electricity() {
    let reg = registry();
    let def = reg.find(Some("S60ZBTPF"), None).expect("S60ZBTPF");
    let dev = plug("S60ZBTPF", "0x00124b0000000b60", None);
    let value = json!({"max_current": 10, "enable_min_current": "ENABLE", "min_current": 0.5,
        "enable_max_voltage": "ENABLE", "max_voltage": 250, "max_power": 2000.5,
        "enable_min_power": "ENABLE", "min_power": 1});
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"overload_protection": value}),
        "overload_protection",
    )
    .unwrap();
    let written: Vec<u8> = vec![
        25, 4, 23, 3, 1, 3, 16, 39, 0, 0, 244, 1, 0, 0, 144, 208, 3, 0, 116, 134, 30, 0, 232, 3, 0,
        0,
    ];
    assert_eq!(
        r.actions,
        vec![
            Action::Zcl(ZclAction::Write {
                endpoint: None,
                cluster: "customClusterEwelink".into(),
                attributes: vec![("28675".into(), Some(0x42), json!(written))],
                manufacturer_code: None,
                disable_response: false,
            }),
            native_read("customClusterEwelink", &["28675"]),
        ]
    );
    // decoded from the raw read response frame (herdsman's `rawData` offsets)
    let mut frame = vec![0x18, 0x05, 0x01, 0x03, 0x70, 0x00, 0x42];
    frame.extend_from_slice(&written);
    let report = ZclMessage {
        raw: frame,
        ..msg(
            "customClusterEwelink",
            "readResponse",
            json!({"28675": "x"}),
        )
    };
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({"overload_protection": {"enable_max_voltage": "ENABLE", "enable_min_current": "ENABLE",
            "enable_min_power": "ENABLE", "enable_min_voltage": "DISABLE", "max_current": 10,
            "max_power": 2000.5, "max_voltage": 250, "min_current": 0.5, "min_power": 1, "min_voltage": 0}})
    );
    // lower limit above the upper one
    let bad = json!({"overload_protection": {"max_current": 1, "enable_min_current": "ENABLE", "min_current": 2}});
    assert!(set_with(&reg, &def, &dev, json!({}), bad, "overload_protection").is_err());
    // 0x7003 is read by id at configure
    assert!(flat_configure(&def).iter().any(|a| matches!(a,
        Action::Zcl(ZclAction::Read { attributes, .. }) if attributes.contains(&"28675".to_string()))));

    // power / current are 0 when turned off, and while off
    let on_off = |v| msg("genOnOff", "attributeReport", json!({"onOff": v}));
    assert_eq!(
        convert(&reg, &def, &dev, on_off(0)),
        json!({"state": "OFF", "power": 0, "current": 0})
    );
    assert_eq!(convert(&reg, &def, &dev, on_off(1)), json!({"state": "ON"}));
    let current = msg(
        "customClusterEwelink",
        "attributeReport",
        json!({"acCurrentCurrentValue": 1500}),
    );
    assert_eq!(
        convert_in(&reg, &def, &dev, json!({"state": "ON"}), current.clone()),
        json!({"current": 1.5})
    );
    assert_eq!(
        convert_in(&reg, &def, &dev, json!({"state": "OFF"}), current),
        json!({"current": 0})
    );
}

#[test]
fn sonoff_s61_total_energy_and_consumption_records() {
    let reg = registry();
    let def = reg.find(Some("S61SZBTPB"), None).expect("S61SZBTPB");
    let mut dev = plug("S61SZBTPB", "0x00124b0000000b61", None);
    dev.endpoint_mut(1).cache_attributes(
        "seMetering",
        &data(json!({"multiplier": 1, "divisor": 100})),
    );
    let summ = |v: Json| {
        msg(
            "seMetering",
            "attributeReport",
            json!({"currentSummDelivered": v}),
        )
    };
    assert_eq!(
        convert(&reg, &def, &dev, summ(json!(12345))),
        json!({"total_energy_consumption": 123.45})
    );
    // 0xffffffffffff: no value
    assert_eq!(
        convert(&reg, &def, &dev, summ(json!(281_474_976_710_655_u64))),
        json!({})
    );
    let power = msg(
        "customClusterEwelink",
        "attributeReport",
        json!({"acCurrentPowerValue": 2500}),
    );
    assert_eq!(
        convert_in(&reg, &def, &dev, json!({"state": "ON"}), power),
        json!({"power": 2.5, "ac_current_power_value": 2.5})
    );

    // readRecord requests: index 0 of a day fetches both blocks
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"read_consumption_records": {"type": "get24Hours", "index": 0, "offset": 1}}),
        "read_consumption_records",
    )
    .unwrap();
    assert_eq!(r.actions.len(), 2);
    let (cluster, cmd, payload) = command_of(&r.actions[1]);
    assert_eq!(
        (cluster, cmd, &payload[..3]),
        ("customClusterEwelink", 0x02, &[0, 1, 1][..])
    );
    let local_time = r.state["read_consumption_records"]["local_time"]
        .as_i64()
        .unwrap();
    assert_eq!(
        payload[3..],
        u32::try_from(local_time).unwrap().to_le_bytes()
    );
    assert_eq!(r.state["read_consumption_records"]["index"], json!(0));
    assert!(matches!(
        &r.actions[0],
        Action::Zcl(ZclAction::Command {
            disable_response: true,
            ..
        })
    ));
    let bad = json!({"read_consumption_records": {"type": "get180Days", "index": 0, "offset": 1}});
    assert!(set_with(&reg, &def, &dev, json!({}), bad, "read_consumption_records").is_err());

    // 180 days: the months up to the current one, unknown usage null
    let mut frame = vec![0x18, 0x01, 0x02, 0x00, 0x02, 0x00, 0x00];
    for usage in [7u32, u32::MAX, 9] {
        frame.extend_from_slice(&usage.to_le_bytes());
    }
    let out = convert(&reg, &def, &dev, raw(&frame));
    let v = parsed(&out["consumption_records"]);
    assert_eq!(v["type"], json!("month_of_halfyear"));
    let records = v["records"].as_array().unwrap();
    assert_eq!(
        records
            .iter()
            .map(|r| r["usage"].clone())
            .collect::<Vec<_>>(),
        [json!(7), Json::Null, json!(9)]
    );
    assert_eq!(records[0]["end"], records[1]["start"]);
    let this_month = chrono::Local::now().date_naive().with_day(1).unwrap();
    let start = chrono::Local
        .from_local_datetime(&this_month.and_hms_opt(0, 0, 0).unwrap())
        .earliest()
        .unwrap()
        .with_timezone(&chrono::Utc);
    assert_eq!(
        records[2]["start"],
        json!(start.to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
    );

    // 24 hours, second block (from 18:00): hourly records, merged with the first block
    let mut frame = vec![0x18, 0x02, 0x02, 0x00, 0x00, 0x00, 0x01];
    frame.extend_from_slice(&5u32.to_le_bytes());
    frame.extend_from_slice(&6u32.to_le_bytes());
    let out = convert(&reg, &def, &dev, raw(&frame));
    let v = parsed(&out["consumption_records"]);
    assert_eq!(
        (&v["type"], &v["index"]),
        (&json!("day_of_hour"), &json!(1))
    );
    let records = v["records"].as_array().unwrap().clone();
    assert_eq!(records.len(), 2);
    assert_eq!(records[0]["end"], records[1]["start"]);
    let earlier = json!({"type": "day_of_hour", "offset": 0, "index": 0,
        "records": [{"usage": 1, "start": "2000-01-01T00:00:00.000Z", "end": "2000-01-01T01:00:00.000Z"}]});
    let out = convert_in(
        &reg,
        &def,
        &dev,
        json!({"consumption_records": earlier.to_string()}),
        raw(&frame),
    );
    let merged = parsed(&out["consumption_records"]);
    assert_eq!(merged["records"].as_array().unwrap().len(), 3);
    assert_eq!(merged["records"][0]["usage"], json!(1));
    // hours repeated by a DST change
    let mut frame = vec![0x18, 0x03, 0x02, 0x00, 0x00, 0x00, 240, 1, 0, 2];
    frame.extend_from_slice(&5u32.to_le_bytes());
    assert_eq!(
        parsed(&convert(&reg, &def, &dev, raw(&frame))["consumption_records_dst"]),
        json!({"type": "dst_repeat", "offset": 0, "count": 1, "records": [{"day_offset": 0, "hour": 2, "usage": 5}]})
    );

    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"clear_history": "CLEAR"}),
        "clear_history",
    )
    .unwrap();
    assert_eq!(
        command_of(&r.actions[0]),
        ("customClusterEwelink", 0x0c, &[2, 1, 0][..])
    );
    assert_eq!(
        Json::Object(r.state),
        json!({"clear_history": "clear", "consumption_records": null, "consumption_records_dst": null})
    );
}

#[test]
fn sonoff_basic_zb1gsp_firmware_gates_and_electricity_records() {
    let reg = registry();
    let def = reg.find(Some("BASIC-ZB1GSP"), None).expect("BASIC-ZB1GSP");
    let old = plug("BASIC-ZB1GSP", "0x00124b0000000b62", Some("1.2.0"));
    let new = plug("BASIC-ZB1GSP", "0x00124b0000000b63", Some("1.3.0"));
    let has = |dev: &DeviceRecord, p: &str| props(&def, Some(dev)).contains(&p.to_string());
    assert!(has(&old, "consumption_records") && !has(&old, "read_electricity_records"));
    assert!(!has(&old, "output_energy_today"));
    assert!(!has(&new, "consumption_records") && has(&new, "read_electricity_records"));
    assert!(has(&new, "output_energy_today") && has(&new, "total_output_energy"));
    // signed power
    let power = msg(
        "customClusterEwelink",
        "attributeReport",
        json!({"acCurrentPowerValue": 4_294_966_296_u64}),
    );
    assert_eq!(convert(&reg, &def, &new, power), json!({"power": -1}));
    // configure: onOff reporting below 1.0.5, the batched reads with export energy from 1.3.0
    let gates: Vec<&Action> = def
        .configure
        .iter()
        .filter(|a| matches!(a, Action::IfFirmware { .. }))
        .collect();
    assert!(
        matches!(gates[0], Action::IfFirmware { version, higher: false, .. } if version == "1.0.5")
    );
    let Action::IfFirmware {
        version,
        higher: true,
        actions,
        otherwise,
        ..
    } = gates[1]
    else {
        panic!("1.3.0 gate");
    };
    assert_eq!(version, "1.3.0");
    let batch = |list: &[Action]| match &list[0] {
        Action::ForEachEndpoint { actions, .. } => match &actions[0] {
            Action::ReadInBatches { attributes, .. } => attributes.clone(),
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    };
    assert_eq!(batch(actions).len(), 12);
    assert_eq!(
        batch(otherwise)[..4],
        [
            "acCurrentCurrentValue",
            "acCurrentVoltageValue",
            "acCurrentPowerValue",
            "28675"
        ]
    );
    assert_eq!(batch(otherwise).len(), 9);

    // hourly records in two packets
    let request = json!({"type": "hour", "with_energy": true, "with_reverse_energy": true, "with_timestamp": true,
        "start_time": "2026-05-20T12:00:00+08:00", "end_time": "2026-05-20T15:00:00+08:00"});
    let r = set_with(
        &reg,
        &def,
        &new,
        json!({}),
        json!({"read_electricity_records": request}),
        "read_electricity_records",
    )
    .unwrap();
    let key = "sonoff_electricity_records_1_0".to_string();
    assert_eq!(r.actions[0], Action::CancelTimers { key: key.clone() });
    assert_eq!(
        command_of(&r.actions[1]),
        (
            "customClusterEwelink",
            0x0d,
            &[0, 11, 192, 94, 160, 49, 240, 136, 160, 49, 0, 0][..]
        )
    );
    assert_eq!(
        r.actions[2],
        Action::Timer {
            key: key.clone(),
            ms: 10_000,
            action: Box::new(Action::PublishState(data(json!({
                "electricity_records": "{\"type\":\"hour\",\"status\":\"partial\",\"records\":[]}"
            })))),
        }
    );
    let empty = Payload::new();
    let m = meta(&reg, &def, &new, &empty);
    let packet0 = [
        24, 7, 13, 0, 0, 11, 2, 0, 0, 0, 100, 0, 0, 0, 1, 0, 0, 0, 200, 0, 0, 0, 2, 0, 0, 0, 208,
        108, 160, 49,
    ];
    let actions = reg.respond(&def, &raw(&packet0), &m);
    assert_eq!(actions[0], Action::CancelTimers { key: key.clone() });
    let Action::Try {
        actions: next,
        fallback,
    } = &actions[1]
    else {
        panic!("{actions:?}");
    };
    assert_eq!(
        command_of(&next[0]).2,
        [0, 11, 192, 94, 160, 49, 240, 136, 160, 49, 1, 0]
    );
    assert!(matches!(&next[1], Action::Timer { action, .. }
        if matches!(&**action, Action::PublishState(p) if parsed(&p["electricity_records"])["records"].as_array().unwrap().len() == 2)));
    assert!(
        matches!(&fallback[0], Action::PublishState(p) if p["electricity_records"].as_str().unwrap().contains("{error}"))
    );
    let packet1 = [
        24, 8, 13, 0, 0, 11, 2, 0, 1, 0, 44, 1, 0, 0, 3, 0, 0, 0, 240, 136, 160, 49,
    ];
    let actions = reg.respond(&def, &raw(&packet1), &m);
    assert_eq!(
        actions,
        vec![
            Action::CancelTimers { key },
            Action::PublishState(data(
                json!({"electricity_records": "{\"type\":\"hour\",\"records\":[{\"energy\":100,\"reverse_energy\":1,\"start\":\"2026-05-20T12:00:00+08:00\",\"end\":\"2026-05-20T13:00:00+08:00\"},{\"energy\":200,\"reverse_energy\":2,\"start\":\"2026-05-20T13:00:00+08:00\",\"end\":\"2026-05-20T14:00:00+08:00\"},{\"energy\":300,\"reverse_energy\":3,\"start\":\"2026-05-20T15:00:00+08:00\",\"end\":\"2026-05-20T16:00:00+08:00\"}],\"start\":\"2026-05-20T12:00:00+08:00\",\"end\":\"2026-05-20T15:00:00+08:00\"}"})
            )),
        ]
    );
    // nothing waits for a packet any more
    assert!(reg.respond(&def, &raw(&packet1), &m).is_empty());
    // invalid requests
    let bad = json!({"read_electricity_records": {"type": "hour", "with_energy": false, "with_reverse_energy": false,
        "with_timestamp": true, "start_time": "2026-05-20T12:00:00Z", "end_time": "2026-05-20T13:00:00Z"}});
    assert!(set_with(&reg, &def, &new, json!({}), bad, "read_electricity_records").is_err());
    let bad = json!({"read_all_electricity_records": {"type": "month", "with_energy": true, "with_reverse_energy": false,
        "with_timestamp": false, "page": 0}});
    assert!(
        set_with(
            &reg,
            &def,
            &new,
            json!({}),
            bad,
            "read_all_electricity_records"
        )
        .is_err()
    );
}

#[test]
fn sonoff_mini_zb1gsp_power_protector_scene() {
    let reg = registry();
    let def = reg.find(Some("MINI-ZB1GSP"), None).expect("MINI-ZB1GSP");
    let dev = plug("MINI-ZB1GSP", "0x00124b0000000b64", None);
    let scene = json!({"max_current_protect": 10.5, "max_power_protect": 2300, "max_voltage_protect_enabled": true,
        "max_voltage_protect": 250, "min_voltage_protect_enabled": false, "min_voltage_protect": 180,
        "external_switch_only_recovery": true, "auto_recovery": false});
    let elements = json!([
        0, 1, 1, 2, 20, 1, 4, 41, 0, 0, 96, 24, 35, 0, 1, 144, 208, 3, 128, 32, 191, 2, 0, 0, 1
    ]);
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"power_protector": scene}),
        "power_protector",
    )
    .unwrap();
    assert_eq!(
        r.actions,
        vec![Action::Zcl(ZclAction::Write {
            endpoint: None,
            cluster: "customClusterEwelink".into(),
            attributes: vec![(
                "28694".into(),
                Some(0x48),
                json!({"elementType": 32, "elements": elements})
            )],
            manufacturer_code: None,
            disable_response: false,
        })]
    );
    assert_eq!(r.state["power_protector"], scene);
    let report = msg(
        "customClusterEwelink",
        "attributeReport",
        json!({"localFastSceneConfiguration": elements}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({"power_protector": scene})
    );
    // out of range
    let bad = json!({"power_protector": {"max_current_protect": 20, "max_power_protect": 2300, "max_voltage_protect_enabled": true,
        "max_voltage_protect": 250, "min_voltage_protect_enabled": false, "min_voltage_protect": 180,
        "external_switch_only_recovery": true, "auto_recovery": false}});
    assert!(set_with(&reg, &def, &dev, json!({}), bad, "power_protector").is_err());

    // without the switch the recovery flags come from the cached scene
    let def = reg.find(Some("MINI-ZB1GP"), None).expect("MINI-ZB1GP");
    let dev = plug("MINI-ZB1GP", "0x00124b0000000b65", None);
    let monitoring = json!({"max_current_protect": 10.5, "max_power_protect": 2300, "max_voltage_protect_enabled": true,
        "max_voltage_protect": 250, "min_voltage_protect_enabled": false, "min_voltage_protect": 180});
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({"power_protector": {"external_switch_only_recovery": true}}),
        json!({"power_protector": monitoring}),
        "power_protector",
    )
    .unwrap();
    let Action::Zcl(ZclAction::Write { attributes, .. }) = &r.actions[0] else {
        panic!("write");
    };
    assert_eq!(attributes[0].2["elements"], elements);
}

#[test]
fn sonoff_mini_zbdim_calibration_string_keeps_its_length_byte() {
    let reg = registry();
    let def = reg.find(Some("MINI-ZBDIM"), None).expect("MINI-ZBDIM");
    let dev = plug("MINI-ZBDIM", "0x00124b0000000b66", None);
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"set_calibration_action": "start"}),
        "set_calibration_action",
    )
    .unwrap();
    assert!(
        matches!(&r.actions[0], Action::Zcl(ZclAction::Write { attributes, .. })
        if attributes[0].2 == json!([3, 1, 1, 1]))
    );
}
