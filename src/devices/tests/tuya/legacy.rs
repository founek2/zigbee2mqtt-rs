//! herdsman's legacy Tuya datapoint switches and sensors (lib/legacy.ts), and the inline value
//! converters translated to `#{ from, to }`, `utf8_bytes` and `char_codes`.

use serde_json::{Value as Json, json};

use super::*;

fn bool_dp(dp: u8, value: bool) -> Json {
    json!({"dp": dp, "datatype": 1, "data": [u8::from(value)]})
}

fn value_dp(dp: u8, value: u32) -> Json {
    json!({"dp": dp, "datatype": 2, "data": value.to_be_bytes()})
}

fn enum_dp(dp: u8, value: u8) -> Json {
    json!({"dp": dp, "datatype": 4, "data": [value]})
}

fn raw_dp(dp: u8, bytes: &[u8]) -> Json {
    json!({"dp": dp, "datatype": 0, "data": bytes})
}

/// A `commandDataReport` with its own transaction number.
fn dp_report(tsn: u8, data: Json) -> ZclMessage {
    cmd("manuSpecificTuya", "commandDataReport", 1, tsn, data)
}

fn tuya(reg: &Registry, model_id: &str, manufacturer: &str) -> (Arc<Definition>, DeviceRecord) {
    let dev = tuya_device(model_id, manufacturer);
    let def = reg.find_device(&dev).expect(manufacturer);
    (def, dev)
}

/// `convertSet` of `key` addressed to `endpoint`.
fn set_on(
    reg: &Registry,
    (def, dev): (&Definition, &DeviceRecord),
    key: &str,
    value: Json,
    endpoint: Option<&str>,
) -> anyhow::Result<SetResult> {
    let message = data(json!({ key: value.clone() }));
    let meta = tuya_meta(reg, def, dev, &message, endpoint);
    let index = reg.find_converter(def, key).expect("converter");
    reg.run_set(def, index, key, &value, &meta)
}

/// `tuya_switch` / `moes_switch` of the multi endpoint ZTS-EU_2gang (endpoints l1, l2).
#[test]
fn legacy_switch_multi_endpoint() {
    let reg = registry();
    let (def, dev) = tuya(&reg, "TS0601", "_TZE200_g1ib5ldv");
    let state = |dp| convert(&reg, &def, &dev, report(json!([dp])));
    assert_eq!(state(bool_dp(2, true)), json!({"state_l2": "ON"}));
    assert_eq!(state(bool_dp(1, false)), json!({"state_l1": "OFF"}));
    // `l3 in model.endpoint(device)` is false
    assert_eq!(state(bool_dp(3, true)), json!({}));
    assert_eq!(
        state(enum_dp(14, 2)),
        json!({"power_on_behavior": "previous"})
    );
    assert_eq!(state(enum_dp(15, 3)), json!({"indicate_light": "freeze"}));
    // moesSwitch.indicateLight[4] is undefined
    assert_eq!(state(enum_dp(15, 4)), json!({}));

    let r = set_on(&reg, (&def, &dev), "state", json!("ON"), Some("l2")).unwrap();
    assert_eq!(frames(&r.actions), [vec![2, 1, 0, 1, 1]]);
    assert_eq!(Json::Object(r.state), json!({"state": "ON"}));
    let r = set_on(
        &reg,
        (&def, &dev),
        "indicate_light",
        json!("position"),
        None,
    )
    .unwrap();
    assert_eq!(frames(&r.actions), [vec![15, 4, 0, 1, 2]]);
    assert!(r.state.is_empty());
    let r = set_on(&reg, (&def, &dev), "power_on_behavior", json!("on"), None).unwrap();
    assert_eq!(frames(&r.actions), [vec![14, 4, 0, 1, 1]]);
}

/// `tuya_switch` of the single gang X711A: only datapoint 1; `value === "ON"` is strict while
/// the state is upper cased.
#[test]
fn legacy_switch_single() {
    let reg = registry();
    let (def, dev) = tuya(&reg, "TS0601", "_TZE200_8vxj8khv");
    let state = |dp| convert(&reg, &def, &dev, report(json!([dp])));
    assert_eq!(state(bool_dp(1, true)), json!({"state": "ON"}));
    assert_eq!(state(bool_dp(2, true)), json!({}));
    let r = set_on(&reg, (&def, &dev), "state", json!("on"), None).unwrap();
    assert_eq!(frames(&r.actions), [vec![1, 1, 0, 1, 0]]);
    assert_eq!(Json::Object(r.state), json!({"state": "ON"}));
}

/// `tuya_water_leak` (reports only) and `TS0222` (every datapoint).
#[test]
fn legacy_water_leak_and_ts0222() {
    let reg = registry();
    let (def, dev) = tuya(&reg, "TS0601", "_TZE200_qq9mpfhw");
    assert_eq!(
        convert(&reg, &def, &dev, report(json!([bool_dp(101, true)]))),
        json!({"water_leak": true})
    );
    let response = msg(
        "manuSpecificTuya",
        "commandDataResponse",
        json!({"seq": 1, "dpValues": [bool_dp(101, true)]}),
    );
    assert_eq!(convert(&reg, &def, &dev, response), json!({}));

    let (def, dev) = tuya(&reg, "TS0222", "_TYZB01_4mdqxxnn");
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            report(json!([value_dp(2, 120), value_dp(4, 87)]))
        ),
        json!({"illuminance": 120, "battery": 87})
    );
}

/// `tuya_air_quality`: temperature above 0x2000 is negative; datapoints 2, 21 and 22 depend on
/// the manufacturer.
#[test]
fn legacy_air_quality() {
    let reg = registry();
    let state = |manufacturer: &str, dp| {
        let (def, dev) = tuya(&reg, "TS0601", manufacturer);
        convert(&reg, &def, &dev, report(json!([dp])))
    };
    let air_box = "_TZE200_8ygsuhe1";
    assert_eq!(
        state(air_box, value_dp(18, 65526)),
        json!({"temperature": -0.9})
    );
    assert_eq!(state(air_box, value_dp(19, 452)), json!({"humidity": 45.2}));
    assert_eq!(state(air_box, value_dp(2, 500)), json!({"co2": 500}));
    assert_eq!(state(air_box, value_dp(22, 3)), json!({"formaldehyd": 3}));
    assert_eq!(state(air_box, value_dp(21, 15)), json!({"voc": 15}));

    let housekeeper = "_TZE200_dwcarsat";
    assert_eq!(state(housekeeper, value_dp(2, 35)), json!({"pm25": 35}));
    assert_eq!(state(housekeeper, value_dp(2, 1200)), json!({}));
    assert_eq!(state(housekeeper, value_dp(22, 640)), json!({"co2": 640}));

    // 0.55 and 1.5, rounded by the default precision 0 of formaldehyd and voc
    let ryfmq5rl = "_TZE200_ryfmq5rl";
    assert_eq!(state(ryfmq5rl, value_dp(2, 55)), json!({"formaldehyd": 1}));
    assert_eq!(state(ryfmq5rl, value_dp(21, 15)), json!({"voc": 2}));
}

/// `tuya_dinrail_switch`: state and the power meter.
#[test]
fn legacy_dinrail_switch() {
    let reg = registry();
    let (def, dev) = tuya(&reg, "TS0601", "_TZE200_byzdayie");
    let state = |dp| convert(&reg, &def, &dev, report(json!([dp])));
    assert_eq!(state(bool_dp(1, true)), json!({"state": "ON"}));
    assert_eq!(state(value_dp(17, 12345)), json!({"energy": 123.45}));
    assert_eq!(state(value_dp(18, 1500)), json!({"current": 1.5}));
    assert_eq!(state(value_dp(19, 2305)), json!({"power": 230.5}));
    assert_eq!(state(value_dp(20, 2301)), json!({"voltage": 230.1}));
}

/// Zemismart's inline converters: names as UTF-8 (`TextDecoder` / `TextEncoder`) and the cycle
/// schedule as char codes, both written as at most 12 UTF-16 code units.
#[test]
fn zemismart_name_and_char_codes() {
    let reg = registry();
    let (def, dev) = tuya(&reg, "TS0601", "_TZE204_sa2ueffe");
    // datapoint tables drop a repeated transaction (`hasAlreadyProcessedMessage`)
    let state = |tsn: u8, dp| {
        let data = json!({"seq": 1, "dpValues": [dp]});
        convert(&reg, &def, &dev, dp_report(tsn, data))
    };
    assert_eq!(
        state(1, raw_dp(105, "Küche".as_bytes())),
        json!({"name": "Küche"})
    );
    assert_eq!(
        state(2, raw_dp(209, &[0x41, 0xe9])),
        json!({"cycle_schedule": "Aé"})
    );

    let r = set_on(&reg, (&def, &dev), "name", json!("Wohnzimmerlicht"), None).unwrap();
    let mut frame = vec![105, 0, 0, 12];
    frame.extend(b"Wohnzimmerli");
    assert_eq!(frames(&r.actions), [frame]);
    let r = set_on(&reg, (&def, &dev), "name", json!("Küche"), None).unwrap();
    assert_eq!(
        frames(&r.actions),
        [vec![105, 0, 0, 6, b'K', 0xc3, 0xbc, b'c', b'h', b'e']]
    );
    let r = set_on(&reg, (&def, &dev), "cycle_schedule", json!("AĀ"), None).unwrap();
    // charCodeAt(0) of "Ā" is 256: Buffer.from keeps the low byte
    assert_eq!(frames(&r.actions), [vec![209, 0, 0, 2, 0x41, 0x00]]);
}

/// Inline `from` / `to` sides: ZS-300Z reads datapoint 110 as the warning and writes the
/// threshold to it; TS130F_xbexmf8h only reads the calibration time (`v / 10`).
#[test]
fn inline_from_and_to_sides() {
    let reg = registry();
    let (def, dev) = tuya(&reg, "TS0601", "_TZE284_k7p2q5d9");
    assert_eq!(
        convert(&reg, &def, &dev, report(json!([bool_dp(110, true)]))),
        json!({"soil_moisture_warning": true})
    );
    let r = set_on(
        &reg,
        (&def, &dev),
        "soil_moisture_warning_threshold",
        json!(30),
        None,
    )
    .unwrap();
    assert_eq!(frames(&r.actions), [vec![110, 2, 0, 4, 0, 0, 0, 30]]);
    // without a `to` the warning has no converter to set
    assert!(reg.find_converter(&def, "soil_moisture_warning").is_none());

    let (def, dev) = tuya(&reg, "TS130F", "_TZE20C_xbexmf8h");
    let data = json!({"seq": 1, "dpValues": [value_dp(10, 125)]});
    assert_eq!(
        convert(&reg, &def, &dev, dp_report(9, data)),
        json!({"calibration_time": 12.5})
    );
}
