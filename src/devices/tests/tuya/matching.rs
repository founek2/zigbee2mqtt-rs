//! Base definitions matched by their zigbee model, and the fingerprint white labels that win for
//! their manufacturers. The expected models are what herdsman's `findByDevice` returns.

use super::*;

fn assert_matches(cases: &[(&str, &str, &str, &str)]) {
    let reg = registry();
    for &(model_id, manufacturer, model, vendor) in cases {
        let dev = tuya_device(model_id, manufacturer);
        let def = reg
            .find_device(&dev)
            .unwrap_or_else(|| panic!("{model_id} {manufacturer}"));
        let payload = def.payload(Some(&dev));
        assert_eq!(
            (payload["model"].as_str(), payload["vendor"].as_str()),
            (Some(model), Some(vendor)),
            "{model_id} {manufacturer}"
        );
    }
}

#[test]
fn ts0041_base_and_white_labels() {
    assert_matches(&[
        ("TS0041", "_TZ3000_ajsypttg", "TS0041", "Tuya"),
        ("TS0041", "_TZ3000_6km7djcm", "LZ4", "Nous"),
        ("TS0041", "_TZ3000_b4awzgct", "SH-SC07", "Tuya"),
        ("TS0041", "_TZ3000_4upl1fcj", "Push_LE", "Marmitek"),
    ]);
}

/// `_TZ3210_4c6b5m1e` is in no fingerprint: zigbee2mqtt shows it as TS0205.
#[test]
fn ts0205_base_and_white_labels() {
    assert_matches(&[
        ("TS0205", "_TZ3210_4c6b5m1e", "TS0205", "Tuya"),
        ("TS0205", "_TZ3210_up3pngle", "TS0205_smoke_2", "Tuya"),
        ("TS0205", "_TYZB01_wqcac7lo", "ZBDS10WT", "Nedis"),
    ]);
    let def = registry()
        .find(Some("TS0205"), Some("_TZ3210_4c6b5m1e"))
        .expect("TS0205");
    assert!(
        def.configure.is_empty(),
        "battery reporting only for _TZ3210_up3pngle"
    );
}

/// `_TZ3000_bsvqrxru` is both TS0202's HW500A white label and a TS0202_1 fingerprint: the
/// fingerprint wins.
#[test]
fn ts0202_ts0203_ts0207_base_and_white_labels() {
    assert_matches(&[
        ("TS0202", "_TZ3000_unknown1", "TS0202", "Tuya"),
        ("TS0202", "_TZ3000_bsvqrxru", "TS0202_1", "Tuya"),
        ("WHD02", "_TZ3000_hktqahrq", "TS0202", "Tuya"),
        ("TS0203", "_TZ3000_unknown1", "TS0203", "Tuya"),
        ("AY-101Z", "_TZ3000_unknown1", "TS0203", "Tuya"),
        ("TS0203", "_TZ3000_timx9ivq", "R7047", "Woox"),
        (
            "TS0207",
            "_TZ3000_unknown1",
            "TS0207_water_leak_detector",
            "Tuya",
        ),
        ("TS0207", "_TZ3000_mugyhz0q", "899WZ", "Tuya"),
    ]);
}

#[test]
fn ts011f_plug_1_base_and_white_labels() {
    assert_matches(&[
        ("TS011F", "_TZ3000_unknown1", "TS011F_plug_1", "Tuya"),
        ("TS011F", "_TZ3000_okaz9tjs", "LSPA9", "Elivco"),
        ("TS011F", "_TZ3000_2putqrmw", "A1Z", "Nous"),
        ("TS011F", "_TZ3008_tary5dvv", "EIGHTREE Socket", "EIGHTREE"),
    ]);
}

#[test]
fn ts0601_cover_1_base_and_white_labels() {
    assert_matches(&[
        ("TS0601", "_TZE200_5zbp6j0u", "TS0601_cover_1", "Tuya"),
        ("TS0601", "_TZE204_wzre8hu2", "TS0601_cover_1", "Tuya"),
        ("TS0601", "_TZE200_bqcqqjpb", "YS-MT750L", "Yushun"),
        ("owvfni3", "_TZE200_unknown", "TS0601_cover_1", "Tuya"),
    ]);
}
