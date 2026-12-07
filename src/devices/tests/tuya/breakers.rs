//! `tuya.valueConverter.threshold_2` / `threshold_3` (lib/tuya.ts) on STB3L-125-ZJ and
//! ZBN-DJ-63: the first alarm the message changes is sent as a raw datapoint, the other half
//! taken from the state.

use serde_json::{Value as Json, json};

use super::*;

fn set_on(manufacturer: &str, state: Json, key: &str, value: Json) -> anyhow::Result<SetResult> {
    let reg = registry();
    let dev = tuya_device("TS0601", manufacturer);
    let def = reg.find_device(&dev).expect("a definition");
    set_with(&reg, &def, &dev, state, json!({ key: value }), key)
}

/// ZBN-DJ-63 (threshold_2 without the overload keys, threshold_3)
fn set(state: Json, key: &str, value: Json) -> anyhow::Result<SetResult> {
    set_on("_TZE204_lb0fsvba", state, key, value)
}

#[test]
fn breaker_thresholds_written_like_herdsman() {
    // threshold_2, overload: Buffer.from([3, breaker, 0, threshold])
    let stb3l = |state, key, value| set_on("_TZE200_wbhaespm", state, key, value);
    let r = stb3l(
        json!({"overload_breaker": "ON"}),
        "overload_threshold",
        json!(40),
    )
    .expect("set");
    assert_eq!(frames(&r.actions), [vec![17, 0, 0, 4, 3, 1, 0, 40]]);
    assert_eq!(r.state, data(json!({"overload_threshold": 40})));
    // the breaker is checked before the threshold: both in the message send the breaker's
    // value with the threshold of the state, once per key
    let message = json!({"overload_threshold": 50, "overload_breaker": "OFF"});
    let reg = registry();
    let dev = tuya_device("TS0601", "_TZE200_wbhaespm");
    let def = reg.find_device(&dev).expect("STB3L-125-ZJ");
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({"overload_threshold": 40}),
        message,
        "overload_threshold",
    )
    .expect("set");
    assert_eq!(
        frames(&r.actions),
        [
            vec![17, 0, 0, 4, 3, 0, 0, 40],
            vec![17, 0, 0, 4, 3, 0, 0, 40]
        ]
    );
    // leakage: Buffer.alloc(8), id / breaker / writeUInt16BE in the second slot
    let r = set(
        json!({"leakage_threshold": 300}),
        "leakage_breaker",
        json!("off"),
    )
    .expect("set");
    assert_eq!(
        frames(&r.actions),
        [vec![17, 0, 0, 8, 0, 0, 0, 0, 4, 0, 1, 44]]
    );
    // threshold_3, under voltage in the third slot
    let r = set(
        json!({"under_voltage_breaker": "ON"}),
        "under_voltage_threshold",
        json!(180),
    )
    .expect("set");
    assert_eq!(
        frames(&r.actions),
        [vec![18, 0, 0, 12, 0, 0, 0, 0, 0, 0, 0, 0, 4, 1, 0, 180]]
    );
}

#[test]
fn breaker_threshold_errors_like_herdsman() {
    let error = |state: Json, key: &str, value: Json| {
        set(state, key, value).expect_err("an error").to_string()
    };
    assert_eq!(
        error(json!({}), "over_current_breaker", json!("ON")),
        "'over_current_threshold' is not a number, got undefined (undefined)"
    );
    assert_eq!(
        error(json!({}), "leakage_threshold", json!(30)),
        "Expected string or number, got: undefined"
    );
    // writeUInt16BE's RangeError
    assert!(
        error(
            json!({"leakage_breaker": "ON"}),
            "leakage_threshold",
            json!(70000)
        )
        .contains("out of range")
    );
    // threshold_3 falls back to 0 for an unknown breaker value
    let r = set(
        json!({"over_voltage_breaker": "maybe"}),
        "over_voltage_threshold",
        json!(250),
    )
    .expect("set");
    assert_eq!(
        frames(&r.actions),
        [vec![18, 0, 0, 8, 0, 0, 0, 0, 3, 0, 0, 250]]
    );
}
