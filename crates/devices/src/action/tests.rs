use super::*;
use model::database::DeviceRecord;

#[test]
fn device_condition_matches_any_listed_value() {
    let dev = DeviceRecord {
        manuf_name: Some("_TZ3000_266azbg3".into()),
        app_version: Some(64),
        sw_build_id: Some("1.0.5\0".into()),
        ..Default::default()
    };
    let by_version = DeviceCondition {
        app_versions: vec![100, 64],
        ..Default::default()
    };
    assert!(by_version.matches(&dev));
    let by_firmware = DeviceCondition {
        sw_build_ids: vec!["1.0.5\0".into()],
        ..Default::default()
    };
    assert!(by_firmware.matches(&dev));
    let other = DeviceCondition {
        manufacturer_names: vec!["_TZ3000_other".into()],
        app_versions: vec![160],
        ..Default::default()
    };
    assert!(!other.matches(&dev));
    assert!(!DeviceCondition::default().matches(&dev));
}

/// TS0001_power's poll: `(m in [a, b] && v in [162, 100]) || m == c`
#[test]
fn device_condition_all_and_any() {
    let cond = DeviceCondition {
        any: vec![
            DeviceCondition {
                manufacturer_names: vec!["a".into(), "b".into()],
                app_versions: vec![162, 100],
                all: true,
                ..Default::default()
            },
            DeviceCondition {
                manufacturer_names: vec!["c".into()],
                ..Default::default()
            },
        ],
        ..Default::default()
    };
    let dev = |m: &str, v: u64| DeviceRecord {
        manuf_name: Some(m.into()),
        app_version: Some(v),
        ..Default::default()
    };
    assert!(cond.matches(&dev("b", 100)));
    assert!(!cond.matches(&dev("b", 74)), "both must match");
    assert!(cond.matches(&dev("c", 1)));
    assert!(!cond.matches(&dev("d", 100)));
}

fn read(endpoint: Option<u8>) -> Action {
    ZclAction::read("genBasic", ["zclVersion"])
        .endpoint(endpoint)
        .into()
}

#[test]
fn default_endpoint_reaches_every_nested_request_but_loops() {
    let action = Action::Try {
        actions: vec![
            Action::IfFirmware {
                version: "1.0".into(),
                higher: true,
                model_id: None,
                actions: vec![read(None)],
                otherwise: vec![read(Some(3))],
            },
            Action::Timer {
                key: "t".into(),
                ms: 10,
                action: Box::new(read(None)),
            },
            Action::ForEachEndpoint {
                endpoints: EndpointSelector::Ids(vec![1]),
                actions: vec![read(None)],
            },
        ],
        fallback: vec![Action::Optional(Box::new(read(None)))],
    };
    let expected = Action::Try {
        actions: vec![
            Action::IfFirmware {
                version: "1.0".into(),
                higher: true,
                model_id: None,
                actions: vec![read(Some(2))],
                otherwise: vec![read(Some(3))],
            },
            Action::Timer {
                key: "t".into(),
                ms: 10,
                action: Box::new(read(Some(2))),
            },
            Action::ForEachEndpoint {
                endpoints: EndpointSelector::Ids(vec![1]),
                actions: vec![read(None)],
            },
        ],
        fallback: vec![Action::Optional(Box::new(read(Some(2))))],
    };
    assert_eq!(action.with_default_endpoint(2), expected);
}
