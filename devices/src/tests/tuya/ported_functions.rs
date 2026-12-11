//! Datapoint converters whose herdsman functions are translated by hand (`rhaiport/translations/` of the
//! Tuya scripts): inline `from` / `to` closures, a keyless `from` publishing another converter's
//! value under a key, and `basic.lookup` with a function of the options or the device.
//! Expected values come from herdsman's JavaScript run in Node.

use serde_json::{Value as Json, json};

use super::*;

fn report_tsn(tsn: u8, dps: Json) -> ZclMessage {
    ZclMessage { tsn, ..report(dps) }
}

fn enum_dp(dp: u8, value: u8) -> Json {
    json!({"dp": dp, "datatype": 4, "data": [value]})
}

fn set(
    reg: &Registry,
    def: &Definition,
    dev: &DeviceRecord,
    options: Json,
    message: Json,
) -> SetResult {
    let (options, message) = (data(options), data(message));
    let dev = Arc::new(dev.test_copy());
    let meta = Meta::new(def, &dev, reg.store(), &options, &EMPTY).for_set(&message);
    let key = message.keys().next().expect("key").clone();
    let index = reg.find_converter(def, &key).expect("converter");
    reg.run_set(def, index, &key, &message[&key], &meta)
        .expect("set")
}

/// `_TZE200_i48qyn9s`: the battery is `toFixed(1)` (a string) between the limits, the away
/// setting is decoded from its bytes, and its `to` returns nothing (herdsman builds the bytes but
/// never returns them): no datapoint, the state is still optimistic.
#[test]
fn essentials_thermostat_closures() {
    let reg = registry();
    let dev = tuya_device("TS0601", "_TZE200_i48qyn9s");
    let def = reg.find_device(&dev).expect("definition");
    for (tsn, (raw, battery)) in [
        (100, json!("51.0")),
        (140, json!(100)),
        (60, json!(0)),
        (71, json!("1.7")),
    ]
    .into_iter()
    .enumerate()
    {
        let tsn = u8::try_from(tsn + 1).unwrap();
        assert_eq!(
            convert(
                &reg,
                &def,
                &dev,
                report_tsn(tsn, json!([value_dp(34, raw)]))
            ),
            json!({"battery": battery}),
            "{raw}"
        );
    }
    assert_eq!(
        convert(&reg, &def, &dev, report_tsn(10, json!([value_dp(45, 3)]))),
        json!({"fault_code": 3})
    );
    let away = json!({"dp": 103, "datatype": 0, "data": [24, 6, 15, 8, 30, 41, 0, 48]});
    assert_eq!(
        convert(&reg, &def, &dev, report_tsn(11, json!([away]))),
        json!({"away_setting": {
            "year": 2024, "month": 6, "day": 15, "hour": 8, "minute": 30,
            "away_preset_temperature": 20.5, "away_preset_days": 48,
        }})
    );
    let r = set(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"away_setting": {"year": 2024}}),
    );
    assert!(r.actions.is_empty());
    assert_eq!(
        Json::Object(r.state),
        json!({"away_setting": {"year": 2024}})
    );
}

/// `_TZE204_q9xty0ad`: datapoint 8 is keyless, `{position: coverPosition.from(..)}`, so it
/// publishes the position and coverPosition's state; the `invert_cover` option inverts it and
/// picks the other `basic.lookup` table, both ways.
#[test]
fn cover_keyed_position_and_option_lookup() {
    let reg = registry();
    let dev = tuya_device("TS0601", "_TZE204_q9xty0ad");
    let def = reg.find_device(&dev).expect("definition");
    assert_eq!(
        convert_with(
            &reg,
            &def,
            &dev,
            json!({}),
            report_tsn(1, json!([value_dp(8, 30)]))
        ),
        json!({"position": 30, "state": "OPEN"})
    );
    assert_eq!(
        convert_with(
            &reg,
            &def,
            &dev,
            json!({"invert_cover": true}),
            report_tsn(2, json!([value_dp(8, 100)]))
        ),
        json!({"position": 0, "state": "CLOSE"})
    );
    assert_eq!(
        convert_with(
            &reg,
            &def,
            &dev,
            json!({}),
            report_tsn(3, json!([enum_dp(1, 0)]))
        ),
        json!({"state": "OPEN"})
    );
    assert_eq!(
        convert_with(
            &reg,
            &def,
            &dev,
            json!({"invert_cover": true}),
            report_tsn(4, json!([enum_dp(1, 0)]))
        ),
        json!({"state": "CLOSE"})
    );
    let r = set(
        &reg,
        &def,
        &dev,
        json!({"invert_cover": true}),
        json!({"state": "OPEN"}),
    );
    assert_eq!(frames(&r.actions), vec![vec![1, 4, 0, 1, 2]]);
    let r = set(&reg, &def, &dev, json!({}), json!({"state": "OPEN"}));
    assert_eq!(frames(&r.actions), vec![vec![1, 4, 0, 1, 0]]);
    // datapoint 8 can't be set: `position` is datapoint 9's
    let r = set(&reg, &def, &dev, json!({}), json!({"position": 40}));
    assert_eq!(frames(&r.actions), vec![vec![9, 2, 0, 4, 0, 0, 0, 40]]);
}

const DEVICE_LOOKUP: &str = r#"
    device(#{
        fingerprint: [
            #{ model_id: "TS0601", manufacturer_name: "_TZE200_lookup_a" },
            #{ model_id: "TS0601", manufacturer_name: "_TZE200_lookup_b" },
        ],
        model: "LOOKUP1", vendor: "Acme", description: "Test",
        extend: [
            tuya::base(),
            tuya::datapoints([
                [1, "state", #{
                    lookup: #{ OPEN: tuya::enum_(0), STOP: tuya::enum_(1), CLOSE: tuya::enum_(2) },
                    when: [#{ device: #{ manufacturer_name: ["_TZE200_lookup_b"] },
                              lookup: #{ STOP: tuya::enum_(0), CLOSE: tuya::enum_(1), OPEN: tuya::enum_(2) } }],
                    fallback: "unknown",
                }],
            ]),
        ],
    });
"#;

/// `basic.lookup((_, device) => device.manufacturerName === "x" ? {a} : {b}, fallback)`: the
/// table of the device, both ways; a value missing from it reads as the fallback.
#[test]
fn device_lookup() {
    let dir = scripts_dir(
        "tuya-device-lookup",
        &[("acme/lookup1.rhai", DEVICE_LOOKUP)],
    );
    let reg = Registry::load_dir(&dir).unwrap();
    for (tsn, (manufacturer, open, reported)) in [
        ("_TZE200_lookup_a", 0, "STOP"),
        ("_TZE200_lookup_b", 2, "CLOSE"),
    ]
    .into_iter()
    .enumerate()
    {
        let dev = tuya_device("TS0601", manufacturer);
        let def = reg.find_device(&dev).expect("definition");
        let r = set(&reg, &def, &dev, json!({}), json!({"state": "OPEN"}));
        assert_eq!(
            frames(&r.actions),
            vec![vec![1, 4, 0, 1, open]],
            "{manufacturer}"
        );
        let tsn = u8::try_from(2 * tsn + 1).unwrap();
        assert_eq!(
            convert(&reg, &def, &dev, report_tsn(tsn, json!([enum_dp(1, 1)]))),
            json!({"state": reported}),
            "{manufacturer}"
        );
        assert_eq!(
            convert(
                &reg,
                &def,
                &dev,
                report_tsn(tsn + 1, json!([enum_dp(1, 7)]))
            ),
            json!({"state": "unknown"}),
            "{manufacturer}"
        );
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// `_TZE284_z5jz7wpo`: the speed step 0..4 is published as `(v + 1) * 51` and set to the nearest
/// step (`Math.round(v / 51) - 1`, kept within 0..4); the countdown is seconds, published as hours
/// (`+toFixed(2)`) and set as `Math.min(43200, Math.round(hours * 3600))`.
#[test]
fn ceiling_fan_speed_steps_and_countdown() {
    let reg = registry();
    let dev = tuya_device("TS0601", "_TZE284_z5jz7wpo");
    let def = reg.find_device(&dev).expect("definition");
    assert_eq!(
        convert(&reg, &def, &dev, report_tsn(1, json!([enum_dp(3, 2)]))),
        json!({"speed": 153})
    );
    assert_eq!(
        convert(&reg, &def, &dev, report_tsn(2, json!([value_dp(2, 5400)]))),
        json!({"countdown_hours": 1.5})
    );
    assert_eq!(
        convert(&reg, &def, &dev, report_tsn(3, json!([value_dp(2, 3700)]))),
        json!({"countdown_hours": 1.03})
    );
    let sent = |message: Json| frames(&set(&reg, &def, &dev, json!({}), message).actions);
    // 140 / 51 = 2.75 -> step 2; 300 -> 5, at most 4; 10 -> -1, at least 0
    assert_eq!(sent(json!({"speed": 140})), [vec![3, 4, 0, 1, 2]]);
    assert_eq!(sent(json!({"speed": 300})), [vec![3, 4, 0, 1, 4]]);
    assert_eq!(sent(json!({"speed": 10})), [vec![3, 4, 0, 1, 0]]);
    // 0.25 h = 900 s; 13 h is capped at 43200 s (0xa8c0)
    assert_eq!(
        sent(json!({"countdown_hours": 0.25})),
        [vec![2, 2, 0, 4, 0, 0, 3, 132]]
    );
    assert_eq!(
        sent(json!({"countdown_hours": 13})),
        [vec![2, 2, 0, 4, 0, 0, 0xa8, 0xc0]]
    );
}
