//! `tuya::datapoints` value converters written in the script (herdsman's inline
//! `{from: (v, meta) => .., to: (v, meta) => ..}`), from the definition or a base module.

use serde_json::{Value as Json, json};

use super::*;

const BASE: &str = r#"
    // a closure created in a base module
    fn setpoint() {
        #{ from: |v, meta| if v == -1 || v == 0xffffffff { () } else { v / 10.0 }, to: |v, meta| (v * 10.0).round().to_int() }
    }
"#;

const SCRIPT: &str = r#"
    import "local";
    device(#{
        fingerprint: [#{ model_id: "TS0601", manufacturer_name: "_TZE200_script" }],
        model: "SCRIPT1", vendor: "Acme", description: "Test",
        extend: [
            tuya::base(),
            tuya::datapoints([
                [4, "current_heating_setpoint", local::setpoint()],
                [2, "preset", #{
                    from: |v, meta| if v == 0 { "manual" } else { "auto" },
                    to: |v, meta| if v == "manual" { tuya::enum_(0) } else if v == "off" { () } else { tuya::enum_(1) },
                }],
                [5, "running", #{ from: |v, meta| meta.state.preset == "manual" && v > 0 }],
                [6, "limit", #{ to: |v, meta| if v < 0 { throw "limit must be positive" } else { v } }],
            ]),
        ],
    });
"#;

/// `name` is the test's own directory (tests run in parallel).
fn load(name: &str) -> (Registry, std::path::PathBuf) {
    let dir = scripts_dir(
        name,
        &[
            ("acme/base/local.rhai", BASE),
            ("acme/script1.rhai", SCRIPT),
        ],
    );
    (Registry::load_dir(&dir).unwrap(), dir)
}

/// A report with its own transaction number (herdsman drops repeated ones).
fn report_tsn(tsn: u8, dps: Json) -> ZclMessage {
    ZclMessage { tsn, ..report(dps) }
}

fn set(
    reg: &Registry,
    def: &Definition,
    dev: &DeviceRecord,
    message: Json,
) -> anyhow::Result<SetResult> {
    let message = data(message);
    let dev = &Arc::new(dev.test_copy());
    let meta = tuya_meta(reg, def, dev, &message, None);
    let key = message.keys().next().expect("key").clone();
    let index = reg.find_converter(def, &key).expect("converter");
    Ok(reg.run_set(def, index, &key, &message[&key], &meta)?)
}

/// `from`: the value published under the key, `()` (`undefined`) publishes nothing; `meta.state`
/// is the device's state.
#[test]
fn script_from() {
    let (reg, dir) = load("tuya-script-from");
    let dev = tuya_device("TS0601", "_TZE200_script");
    let def = reg.find_device(&dev).expect("definition");
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            report_tsn(
                1,
                json!([value_dp(4, 215), {"dp": 2, "datatype": 4, "data": [0]}])
            )
        ),
        json!({"current_heating_setpoint": 21.5, "preset": "manual"})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            report_tsn(2, json!([value_dp(4, u32::MAX)]))
        ),
        json!({})
    );
    let state = data(json!({"preset": "manual"}));
    let dev = Arc::new(dev);
    let meta = Meta::new(&def, &dev, reg.store(), &EMPTY, &state);
    assert_eq!(
        Json::Object(reg.convert_from_zigbee(&def, &report_tsn(3, json!([value_dp(5, 1)])), &meta)),
        json!({"running": true})
    );
    let _ = std::fs::remove_dir_all(dir);
}

/// `to`: a number, `tuya::enum_(n)` an enum datapoint, `()` sends nothing (the state is still
/// optimistic), a `throw` fails the request; a side without `to` can't be set.
#[test]
fn script_to() {
    let (reg, dir) = load("tuya-script-to");
    let dev = tuya_device("TS0601", "_TZE200_script");
    let def = reg.find_device(&dev).expect("definition");
    let r = set(&reg, &def, &dev, json!({"current_heating_setpoint": 21.5})).unwrap();
    assert_eq!(frames(&r.actions), vec![vec![4, 2, 0, 4, 0, 0, 0, 215]]);
    assert_eq!(
        Json::Object(r.state),
        json!({"current_heating_setpoint": 21.5})
    );
    let r = set(&reg, &def, &dev, json!({"preset": "manual"})).unwrap();
    assert_eq!(frames(&r.actions), vec![vec![2, 4, 0, 1, 0]]);
    let r = set(&reg, &def, &dev, json!({"preset": "off"})).unwrap();
    assert!(r.actions.is_empty());
    assert_eq!(Json::Object(r.state), json!({"preset": "off"}));
    let err = set(&reg, &def, &dev, json!({"limit": -1})).unwrap_err();
    assert!(
        format!("{err:#}").contains("limit must be positive"),
        "{err:#}"
    );
    assert_eq!(reg.find_converter(&def, "running"), None);
    let _ = std::fs::remove_dir_all(dir);
}
