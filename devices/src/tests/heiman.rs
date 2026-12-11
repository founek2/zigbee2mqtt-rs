//! Heiman radar sensors (`devices/heiman/base/local.rhai`): expected values from
//! herdsman-converters 26.125.0's heiman.ts extends, run in node on the same values.

use serde_json::json;

use super::*;

#[test]
fn heiman_radar_tables_and_sense() {
    let reg = registry();
    let dev = device("HS2FD-EF1-3.0");
    let def = def_of(&reg, &dev, "HS2FD-EF1-3.0");
    let set =
        |key: &str, value: Json| set_with(&reg, &def, &dev, json!({}), json!({ key: value }), key);

    let r = set("cell_mounted_table", json!("-1000,1000,-2000,2000,2500")).unwrap();
    let bytes = json!([24, 252, 232, 3, 48, 248, 208, 7, 196, 9]);
    assert_eq!(
        write_of(&r.actions[0]),
        (
            "heimanClusterRadar",
            &("cellMountedTable".into(), Some(0x41), bytes.clone()),
            None
        )
    );
    assert!(r.state.is_empty());
    let thrown = |r: anyhow::Result<SetResult>, message: &str| {
        let e = r.unwrap_err().to_string();
        assert!(e.starts_with(&format!("Runtime error: {message} @")), "{e}");
    };
    thrown(
        set("cell_mounted_table", json!("-1000,1000,-2000,2000,9999")),
        "Values out of range for Cell Mounted Table.",
    );
    thrown(
        set("cell_mounted_table", json!("1,2")),
        "cell_mounted_table must be a string with 5 comma-separated values (e.g., '-2000,2000,-2500,2500,2300')",
    );
    let report = msg(
        "heimanClusterRadar",
        "attributeReport",
        json!({ "cellMountedTable": bytes }),
    );
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({"cell_mounted_table": "-1000,1000,-2000,2000,2500"})
    );

    let r = set("enable_indicator", json!("x")).unwrap();
    assert_eq!(
        write_of(&r.actions[0]),
        (
            "heimanClusterRadar",
            &("enableIndicator".into(), Some(0x20), json!(1)),
            None
        )
    );

    let sense = msg(
        "msOccupancySensing",
        "attributeReport",
        json!({"occupancy": 35}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, sense),
        json!({"occupancy": true, "sensor_status": "activity", "fall_status": "fall_alarm"})
    );
}
