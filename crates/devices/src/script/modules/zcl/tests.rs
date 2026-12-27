//! The `zcl::` module from scripts.

use std::sync::Arc;

use crate::action::TimeEpoch;
use crate::{
    Action, Answer, CommandKey, CommandPayload, DeviceStore, ReportingItem, ZclAction, ZclCommand,
    ZclOptions,
};
use protocol::zcl::{self, SendPolicy};

fn eval(script: &str) -> Result<Action, String> {
    let (engine, _) = crate::script::engine(Arc::new(DeviceStore::default()));
    engine.eval::<Action>(script).map_err(|e| e.to_string())
}

/// `await utils.sleep(ms)` is a pause the next action waits for; `setTimeout` isn't.
#[test]
fn wait_and_delayed() {
    assert_eq!(eval("zcl::wait(500)"), Ok(Action::Wait { ms: 500 }));
    let delayed = eval(r#"zcl::delayed(100, zcl::read("genOnOff", ["onOff"]))"#).unwrap();
    assert!(matches!(delayed, Action::Delayed { ms: 100, .. }));
    assert_eq!(
        eval("zcl::write_local_time(1)"),
        Ok(Action::write_time_daily(1))
    );
    let sinope = r#"zcl::write_local_time("genTime", "time", "uint32", #{endpoint: 2})"#;
    let write = ZclAction::write(
        "genTime",
        vec![("time".into(), Some(0x23), serde_json::json!(0))],
    );
    assert_eq!(
        eval(sinope),
        Ok(Action::WriteLocalTime(
            Box::new(write.endpoint(2).into()),
            TimeEpoch::Y2000
        ))
    );
    let unix = r#"zcl::write_local_time("genTime", "time", "uint32", #{endpoint: 1, epoch: 1970})"#;
    assert!(matches!(
        eval(unix),
        Ok(Action::WriteLocalTime(_, TimeEpoch::Unix))
    ));
}

/// `try { .. } catch { .. }`: Centralite 4257050-RZHAC saves the divisors when reading them
/// fails.
#[test]
fn attempt_with_fallback() {
    let read = r#"zcl::read("haElectricalMeasurement", ["acPowerDivisor"])"#;
    let save = r#"zcl::save_attributes("haElectricalMeasurement", #{ acPowerDivisor: 10 }, #{ endpoint: 1 })"#;
    let Ok(Action::Try { actions, fallback }) = eval(&format!("zcl::attempt([{read}], [{save}])"))
    else {
        panic!("expected a Try");
    };
    assert_eq!(
        (actions, fallback),
        (vec![eval(read).unwrap()], vec![eval(save).unwrap()])
    );
    assert!(matches!(
        eval(&format!("zcl::attempt([{read}])")),
        Ok(Action::Try { fallback, .. }) if fallback.is_empty()
    ));
}

/// herdsman's `setupConfigureForReporting` without `config` or GET returns no configure
/// step: a step that runs on no endpoint.
#[test]
fn setup_reporting_without_config_or_get_does_nothing() {
    assert_eq!(
        eval(
            r#"zcl::setup_reporting(#{ cluster: "genOnOff", attribute: "onOff", access: "STATE" })"#
        )
        .unwrap(),
        Action::ForEachEndpoint {
            endpoints: crate::EndpointSelector::Ids(vec![]),
            actions: vec![],
        }
    );
}

/// A command by name keeps its parameters; they are encoded with the device's clusters when
/// it is sent ([`ZclCommand::encode`]).
#[test]
fn commands_by_name_take_their_parameters() {
    let command = |script: &str| match eval(script) {
        Ok(Action::Zcl(ZclAction::Command(c))) => c,
        other => panic!("not a command: {other:?}"),
    };
    let encoded = |c: &ZclCommand| {
        let clusters = zcl::Clusters::default();
        let id = clusters.resolve_cluster(&c.cluster).unwrap_or_default();
        c.encode(&clusters, id)
            .map(|(id, payload, _)| (id, payload))
    };
    let level =
        command(r#"zcl::command("genLevelCtrl", "moveToLevel", #{ level: 100, transtime: 5 })"#);
    assert_eq!(
        Action::Zcl(ZclAction::Command(level.clone())),
        Action::Zcl(ZclAction::named_command(
            "genLevelCtrl",
            "moveToLevel",
            serde_json::json!({"level": 100, "transtime": 5})
        ))
    );
    assert_eq!(encoded(&level).unwrap(), (0, vec![100, 5, 0]));
    let toggle = command(r#"zcl::command("genOnOff", "toggle")"#);
    assert_eq!(encoded(&toggle).unwrap(), (2, vec![]));
    // encoded bytes: by name, or by ID for clusters herdsman's table doesn't know
    assert_eq!(
        eval(r#"zcl::command("genOnOff", "onWithTimedOff", [0, 1, 0, 0, 0], #{ disable_response: true })"#)
            .unwrap(),
        Action::Zcl(ZclAction::Command(ZclCommand {
            disable_response: true,
            ..ZclCommand::with(
                "genOnOff",
                CommandKey::Name("onWithTimedOff".into()),
                CommandPayload::Bytes(vec![0, 1, 0, 0, 0])
            )
        }))
    );
    assert_eq!(
        eval(r#"zcl::command("customClusterSonoff", 0x0f, [1])"#).unwrap(),
        Action::Zcl(ZclAction::command("customClusterSonoff", 0x0f, vec![1]))
    );
    let missing = command(r#"zcl::command("genLevelCtrl", "moveToLevel", #{ level: 1 })"#);
    assert_eq!(
        encoded(&missing).unwrap_err().to_string(),
        "Parameter 'transtime' is missing",
        "herdsman's error"
    );
}
/// herdsman `commandResponse(cluster, command, payload, {}, tsn)`: a response command
/// looked up among the cluster's `commandsResponse` when it is sent.
#[test]
fn command_responses_go_by_name() {
    let script = r#"zcl::command_response("ssIasAce", "getPanelStatusRsp",
        #{ panelstatus: 4, secondsremain: 30, audiblenotif: 1, alarmstatus: 0 },
        #{ tsn: 42, endpoint: 1 })"#;
    let Ok(Action::Zcl(ZclAction::Response {
        endpoint: Some(1),
        cluster,
        answer:
            Answer::Command {
                command,
                payload,
                tsn: Some(42),
            },
    })) = eval(script)
    else {
        panic!("not a response command");
    };
    let clusters = zcl::Clusters::default();
    let encode = |command| crate::encode_response(&clusters, &cluster, 0x0501, command, &payload);
    assert_eq!(encode(&command).unwrap(), (0x05, vec![4, 30, 1, 0]));
    // a client to server command of the cluster isn't a response: herdsman's error
    assert_eq!(
        encode(&CommandKey::Name("arm".into()))
            .unwrap_err()
            .to_string(),
        "Status 'UNSUP_COMMAND' response ssIasAce:arm"
    );
}

/// herdsman's `{sendPolicy}`, `{disableRecovery}` and `{profileId}` options: attached to the
/// action; without them the action goes as it is.
#[test]
fn request_options_wrap_the_action() {
    let read = ZclAction::read("genPowerCfg", ["batteryVoltage"]);
    assert_eq!(
        eval(r#"zcl::read("genPowerCfg", ["batteryVoltage"], #{ send_policy: "queue" })"#).unwrap(),
        Action::WithOptions {
            options: ZclOptions::send_policy(SendPolicy::Queue),
            action: Box::new(read.clone()),
        }
    );
    let script = r#"zcl::read("genPowerCfg", ["batteryVoltage"],
        #{ send_policy: "immediate", disable_recovery: true, profile: 0xc001, src_endpoint: 110,
           timeout: 3000 })"#;
    assert_eq!(
        eval(script).unwrap(),
        Action::WithOptions {
            options: ZclOptions {
                profile: Some(0xc001),
                send_policy: Some(SendPolicy::Immediate),
                disable_recovery: true,
                src_endpoint: Some(110),
                no_manufacturer_code: false,
                timeout_ms: Some(3000),
                default_response: false,
                write_undivided: false,
                tsn: None,
                reserved_bits: 0,
                server_to_client: None,
            },
            action: Box::new(read.clone()),
        }
    );
    // herdsman's default for a read or write, unless it is `false`
    for (value, default_response) in [(true, false), (false, true)] {
        let script = format!(
            r#"zcl::read("genPowerCfg", ["batteryVoltage"], #{{ disable_default_response: {value} }})"#
        );
        let read = read.clone();
        let expected = if default_response {
            let options = ZclOptions {
                default_response,
                ..ZclOptions::default()
            };
            Action::WithOptions {
                options,
                action: Box::new(read),
            }
        } else {
            Action::Zcl(read)
        };
        assert_eq!(eval(&script).unwrap(), expected);
    }
    let write = r#"zcl::write("genTime", "time", "UINT32", 1, #{ send_policy: "keep-command" })"#;
    assert!(matches!(
        eval(write).unwrap(),
        Action::WithOptions { options, .. } if options.send_policy == Some(SendPolicy::KeepCommand)
    ));
    assert_eq!(
        eval(r#"zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 })"#).unwrap(),
        Action::Zcl(read.endpoint(1))
    );
    let unknown = eval(r#"zcl::read("genBasic", ["zclVersion"], #{ send_policy: "later" })"#);
    assert!(
        unknown.unwrap_err().contains("unknown send policy 'later'"),
        "an unknown policy is an error"
    );
    let not_text = eval(r#"zcl::command("genOnOff", "on", #{}, #{ send_policy: 1 })"#);
    assert!(
        not_text
            .unwrap_err()
            .contains("send_policy must be a string")
    );
}

/// herdsman `configureReporting(cluster, items, {manufacturerCode})`: `zcl::report` with a list of
/// items is one action; an attribute `#{ id, type }` keeps its data type.
#[test]
fn a_report_of_several_attributes() {
    let script = r#"zcl::report("closuresDoorLock", [
        #{ attribute: "masterPinMode", min: 0, max: 3600, change: 1 },
        #{ attribute: #{ id: 0x4003, type: "uint8" }, min: 1, max: 60, change: 2 },
    ], #{ manufacturer_code: 0x1337, endpoint: 1 })"#;
    let mode = ReportingItem::new("masterPinMode", 0, 3600, serde_json::json!(1));
    let service = ReportingItem {
        data_type: Some(0x20),
        ..ReportingItem::new("16387", 1, 60, serde_json::json!(2))
    };
    let expected = ZclAction::ConfigureReporting {
        endpoint: Some(1),
        cluster: "closuresDoorLock".into(),
        items: vec![mode, service],
        manufacturer_code: Some(0x1337),
    };
    assert_eq!(eval(script), Ok(Action::Zcl(expected)));
    let single = r#"zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ manufacturer_code: 4447 })"#;
    let on_off = ReportingItem::new("onOff", 0, 3600, serde_json::json!(0));
    assert_eq!(
        eval(single),
        Ok(Action::Zcl(
            ZclAction::configure_reporting("genOnOff", on_off).manufacturer(4447)
        ))
    );
    assert!(
        eval(r#"zcl::report("genOnOff", [])"#)
            .unwrap_err()
            .contains("report: no items")
    );
    let missing = eval(r#"zcl::report("genOnOff", [#{ attribute: "onOff", min: 0, max: 1 }])"#);
    assert!(
        missing
            .unwrap_err()
            .contains("report: an item needs 'change'")
    );
}

/// An option a function doesn't read is an error naming the ones it does, so herdsman's
/// `manufacturerCode` isn't silently dropped; so is a value of the wrong type.
#[test]
fn unknown_or_invalid_options_are_errors() {
    let misspelled = eval(r#"zcl::read("genBasic", ["zclVersion"], #{ manufacturerCode: 4447 })"#);
    let message = misspelled.unwrap_err();
    assert!(
        message.contains("zcl::read: unknown option 'manufacturerCode'")
            && message.contains("manufacturer_code"),
        "{message}"
    );
    let report =
        eval(r#"zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ disable_response: true })"#);
    assert!(
        report
            .unwrap_err()
            .contains("zcl::report: unknown option 'disable_response'")
    );
    let endpoint = eval(r#"zcl::bind("genOnOff", #{ endpoint: 300 })"#);
    assert!(
        endpoint
            .unwrap_err()
            .contains("zcl::bind: invalid endpoint '300'")
    );
    let flag = eval(r#"zcl::write("genOnOff", "onTime", "uint16", 1, #{ disable_response: 1 })"#);
    assert!(
        flag.unwrap_err()
            .contains("disable_response must be true or false")
    );
    // `manufacturer_code: ()`: herdsman's `{manufacturerCode: null}`
    assert!(matches!(
        eval(r#"zcl::read("genBasic", ["zclVersion"], #{ manufacturer_code: () })"#),
        Ok(Action::WithOptions { options, .. }) if options.no_manufacturer_code
    ));
}

/// herdsman `endpoint.report(cluster, {measuredValue: 2150}, {direction: SERVER_TO_CLIENT,
/// srcEndpoint: 1, disableResponse: true, disableDefaultResponse: true})`.
#[test]
fn send_report_takes_herdsmans_options() {
    let script = r#"zcl::send_report("msTemperatureMeasurement", [["measuredValue", 2150]],
        #{ direction: "server_to_client", src_endpoint: 1, disable_response: true,
           disable_default_response: true })"#;
    let report = ZclAction::Report {
        endpoint: None,
        cluster: "msTemperatureMeasurement".into(),
        attributes: vec![("measuredValue".into(), None, serde_json::json!(2150))],
        manufacturer_code: None,
        server_to_client: true,
        disable_response: true,
    };
    assert_eq!(
        eval(script),
        Ok(Action::WithOptions {
            options: ZclOptions {
                src_endpoint: Some(1),
                ..ZclOptions::default()
            },
            action: Box::new(report),
        })
    );
    let plain = eval(r#"zcl::send_report("msOccupancySensing", [["occupancy", "bitmap8", 1]])"#);
    assert!(matches!(
        plain,
        Ok(Action::Zcl(ZclAction::Report { server_to_client: false, disable_response: false, ref attributes, .. }))
            if attributes[0].1 == Some(zcl::dt::BITMAP8)
    ));
    let wrong =
        eval(r#"zcl::send_report("msOccupancySensing", [["occupancy", 1]], #{ direction: "up" })"#);
    assert!(
        wrong
            .unwrap_err()
            .contains("zcl::send_report: direction 'up', use client_to_server or server_to_client")
    );
}

/// herdsman `devMgmtEp.writeStructured("manuSpecificUbisysDeviceSetup", [{attrId, selector,
/// dataType, elementData}], {manufacturerCode: null})`.
#[test]
fn write_structured_records() {
    let script = r#"zcl::write_structured("manuSpecificUbisysDeviceSetup", [
        #{ attribute: "inputConfigurations", type: "array", value: #{ elementType: 0x08, elements: [0, 0] } },
        #{ attribute: 1, selector: #{ indexes: [0] }, type: 0x21, value: 2 },
        #{ attribute: 1, selector: #{ indexes: [3, 4], indicator: "add" }, type: "octet_str", value: [0, 13] },
    ], #{ endpoint: 232, manufacturer_code: () })"#;
    let Ok(Action::WithOptions { options, action }) = eval(script) else {
        panic!("{:?}", eval(script));
    };
    assert!(options.no_manufacturer_code);
    let ZclAction::WriteStructured {
        endpoint: Some(232),
        records,
        manufacturer_code: None,
        ..
    } = *action
    else {
        panic!("{action:?}");
    };
    let shape: Vec<_> = (records.iter())
        .map(|r| {
            (
                r.attribute.as_str(),
                r.selector.clone().unwrap_or_default().indexes,
                r.selector.clone().unwrap_or_default().indicator,
                r.data_type,
            )
        })
        .collect();
    assert_eq!(
        shape,
        [
            (
                "inputConfigurations",
                vec![],
                zcl::Indicator::Whole,
                Some(0x48)
            ),
            ("1", vec![0], zcl::Indicator::Whole, Some(0x21)),
            ("1", vec![3, 4], zcl::Indicator::Add, Some(0x41)),
        ]
    );
    assert_eq!(
        records[0].value,
        serde_json::json!({"elementType": 8, "elements": [0, 0]})
    );
    assert_eq!(records[2].value, serde_json::json!([0, 13]));
    let typo = r#"zcl::write_structured("genBasic", [#{ attribute: 1, type: "uint8", value: 1, select: #{} }])"#;
    assert!(
        eval(typo)
            .unwrap_err()
            .contains("unknown record key 'select'")
    );
}

/// Livolo's frame options (`tsn`, `reserved_bits`, `direction`, `write_undiv`) on a write, a
/// structured record without selector or type, and `zcl::read_response`.
#[test]
fn frame_options_and_read_response() {
    use serde_json::json;
    let write = eval(
        r#"zcl::write("genPowerCfg", [[1, 136, [8, 0]], [4865, (), [128]]], #{ manufacturer_code: 0x1ad2,
           tsn: 0xe9, reserved_bits: 3, direction: "server_to_client", write_undiv: true })"#,
    )
    .unwrap();
    let Action::WithOptions { options, action } = write else {
        panic!("{write:?}");
    };
    assert_eq!(
        (options.tsn, options.reserved_bits, options.server_to_client),
        (Some(0xe9), 3, Some(true))
    );
    assert!(options.write_undivided);
    let ZclAction::Write { attributes, .. } = *action else {
        panic!("{action:?}");
    };
    assert_eq!(
        attributes,
        [
            ("1".into(), Some(136), json!([8, 0])),
            ("4865".into(), None, json!([128]))
        ]
    );
    let structured = eval(
        r#"zcl::write_structured("genPowerCfg", [#{ attribute: 0, selector: (), value: [4] }])"#,
    )
    .unwrap();
    let Action::Zcl(ZclAction::WriteStructured { records, .. }) = structured else {
        panic!("{structured:?}");
    };
    assert_eq!((&records[0].selector, records[0].data_type), (&None, None));
    let answer =
        eval(r#"zcl::read_response("genPowerCfg", 0xe9, [[8194, 0x0e, 0]], #{ endpoint: 6 })"#);
    assert_eq!(
        answer,
        Ok(Action::Zcl(ZclAction::Response {
            endpoint: Some(6),
            cluster: "genPowerCfg".into(),
            answer: Answer::ReadResponse {
                tsn: 0xe9,
                attributes: vec![("8194".into(), Some(0x0e), json!(0))],
                manufacturer_code: None,
            },
        }))
    );
    let bits = eval(r#"zcl::write("genPowerCfg", [[1, 1]], #{ reserved_bits: 8 })"#);
    assert!(bits.unwrap_err().contains("reserved_bits is 0 to 7"));
    let direction = eval(r#"zcl::command("genOnOff", "toggle", #{}, #{ direction: "up" })"#);
    assert!(direction.unwrap_err().contains("direction 'up'"));
}
