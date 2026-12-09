//! Vendor extends built by hand in herdsman-converters (not through an `m.*` factory), ported to
//! vendor base modules: Heiman's `heimanExtend` and `heimanRawData`, ORVIBO's power-on behavior.
//! Expected values follow herdsman-converters 26.125.0.

use serde_json::{Value as Json, json};

use super::*;

fn special(data: Json) -> ZclMessage {
    msg("heimanClusterSpecial", "attributeReport", data)
}

/// heimanClusterSensorFaultState / heimanClusterDeviceMuteState: set bits joined with " | ",
/// "normal" for none. heimanClusterSensorMutable / IndicatorLight: `!!value`.
#[test]
fn heiman_bitmaps_and_booleans() {
    let reg = registry();
    let dev = device("S2-E");
    let def = def_of(&reg, &dev, "S2-E");
    let report = |data: Json| convert(&reg, &def, &dev, special(data));
    assert_eq!(
        report(json!({"sensorFaultState": 0b1010})),
        json!({"fault_state": "open_circuit_fault | pollution_fault"})
    );
    assert_eq!(
        report(json!({"deviceMuteState": 0})),
        json!({"muted": "normal"})
    );
    assert_eq!(
        report(json!({"deviceMuteControl": 1, "indicatorLightLevelControlOf1": 0})),
        json!({"temporary_mute": true, "heartbeat_indicator": false})
    );

    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"heartbeat_indicator": true}),
        "heartbeat_indicator",
    )
    .unwrap();
    let (cluster, attr, _) = write_of(&r.actions[0]);
    assert_eq!(
        (cluster, attr.0.as_str(), &attr.2),
        (
            "heimanClusterSpecial",
            "indicatorLightLevelControlOf1",
            &json!(1)
        )
    );

    let dev = device("HS2TD");
    let def = def_of(&reg, &dev, "HS2TD");
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            special(json!({"indicatorLightLevelControlOf1": 1}))
        ),
        json!({"alarm_indicator": true})
    );
}

/// fzLocal.heimanClusterSpecialfz: `smoke_level` as `(v / 100).toFixed(2)`, lookups dropped
/// when the value is unknown (`undefined` in JSON). Where a definition also has the `numeric`
/// extend `smoke_level` (S2-E), the extend runs after the definition's converters and its number
/// wins, as in herdsman.
#[test]
fn heiman_cluster_special() {
    let reg = registry();
    let dev = device("S1-TL-AI");
    let def = def_of(&reg, &dev, "S1-TL-AI");
    let report = |data: Json| convert(&reg, &def, &dev, special(data));
    assert_eq!(
        report(json!({
            "smokeConcentrationLevel": 105,
            "smokeChamberContaminationLevel": 2,
            "smokeConcentationUnit": 1,
            "wifiStatus": 9,
            "rebootedCount": 4,
        })),
        json!({
            "smoke_level": "1.05",
            "chamber_contamination": "medium_contamination",
            "smoke_unit": "%ft OBS",
            "reboot_count": 4,
        })
    );
    assert_eq!(
        report(json!({"smokeConcentrationLevel": 7, "interconnectable": 1})),
        json!({"smoke_level": "0.07", "link_available": "smoke_active"})
    );

    let dev = device("S2-E");
    let def = def_of(&reg, &dev, "S2-E");
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            special(json!({"smokeConcentrationLevel": 105}))
        ),
        json!({"smoke_level": 1.05})
    );
}

/// iasZoneInitiateTestMode: `initTestMode` (2) with duration 1 and sensitivity 1;
/// iasWarningDeviceMute: a silent `startWarning` of 600 s.
#[test]
fn heiman_ias_commands() {
    let reg = registry();
    let dev = device("Smokesensor-EF2-3.0");
    let def = def_of(&reg, &dev, "HS1SA-E Lover");
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"trigger_selftest": "test"}),
        "trigger_selftest",
    )
    .unwrap();
    assert_eq!(command_of(&r.actions[0]), ("ssIasZone", 2, &[1u8, 1][..]));
    assert_eq!(Json::Object(r.state), json!({"trigger_selftest": "test"}));

    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"temporary_mute": "mute"}),
        "temporary_mute",
    )
    .unwrap();
    assert_eq!(
        command_of(&r.actions[0]),
        ("ssIasWd", 0, &[0u8, 0x58, 0x02, 0, 0][..])
    );
}

/// heimanRawData: unparsed genBasic frames as lowercase hexadecimal.
#[test]
fn heiman_raw_data() {
    let reg = registry();
    let dev = device("S1-TL-AI");
    let def = def_of(&reg, &dev, "S1-TL-AI");
    assert_eq!(
        convert(&reg, &def, &dev, raw_msg("genBasic", &[0x1c, 0x0a, 0xff])),
        json!({"secure": "1c0aff"})
    );
}

/// orvibo.ts power-on behavior on manuSpecificOrvibo2 (0xff00): 1 off, 2 previous.
#[test]
fn orvibo_power_on_behavior() {
    let reg = registry();
    let dev = device("31c989b65ebb45beaf3b67b1361d3965");
    let def = def_of(&reg, &dev, "T18W3Z");
    let resp = msg(
        "manuSpecificOrvibo2",
        "readResponse",
        json!({"powerOnBehavior": 2}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, resp),
        json!({"power_on_behavior": "previous"})
    );
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"power_on_behavior": "off"}),
        "power_on_behavior",
    )
    .unwrap();
    let (cluster, attr, _) = write_of(&r.actions[0]);
    assert_eq!(
        (cluster, attr.0.as_str(), &attr.2),
        ("manuSpecificOrvibo2", "powerOnBehavior", &json!(1))
    );
}
