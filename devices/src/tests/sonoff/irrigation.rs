//! SWV-ZFE, SWV-ZF2 and SWV-ZNE: the irrigation settings, plans, schedule status and history.
//! `fixtures/swv_herdsman.jsonl` holds herdsman's converters run in node (TZ=UTC) against a
//! mock endpoint: per line a `/set` (message, cached state → writes / commands and state) or a
//! message (attribute report or raw frame → state). `swv_herdsman_ist.jsonl` repeats the cases
//! that depend on the zone with TZ=Asia/Kolkata (+05:30). The replay fixes the local offset.

use serde_json::{Value as Json, json};

use super::*;
use model::util::with_utc_offset;

fn swv(model: &str, fw: &str) -> DeviceRecord {
    let mut dev = with_endpoints(
        sonoff_device(model, "0x00124b0000005702"),
        &[(1, &[0xfc11], &[]), (2, &[0xfc11], &[])],
    );
    dev.sw_build_id = Some(fw.into());
    dev
}

/// An action like the fixture: commands as `[command, cluster, id, data, disableDefaultResponse]`.
fn action(a: &Action) -> Json {
    match a {
        Action::Zcl(ZclAction::Command(ZclCommand {
            cluster,
            command,
            payload,
            disable_response,
            ..
        })) => json!(["command", cluster, command, payload, disable_response]),
        other => logged(other),
    }
}

fn replay_set(reg: &Registry, def: &Definition, dev: &DeviceRecord, case: &Json) {
    let key = case["key"].as_str().unwrap();
    let ep = case["ep"].to_string();
    // herdsman's harness passes the endpoint name to every converter of the dual valve
    let topic_endpoint = (dev.model_id.as_deref() == Some("SWV-ZF2")).then_some(ep.as_str());
    let state = data(case.get("state_in").cloned().unwrap_or(json!({})));
    let message = data(case["message"].clone());
    let r = set_routed_with(reg, def, dev, topic_endpoint, &state, &message, key);
    if case["no_converter"] == json!(true) {
        assert!(r.is_err(), "{case}");
        return;
    }
    let (r, _) = r.unwrap_or_else(|e| panic!("{case}: {e}"));
    let actions: Vec<Json> = r.actions.iter().map(action).collect();
    assert_eq!(json!(actions), case["actions"], "{case}");
    let expected = case.get("state").filter(|s| !s.is_null());
    let state = (!r.state.is_empty()).then(|| Json::Object(r.state));
    let same_state = match (&state, expected) {
        (Some(a), Some(b)) => same(a, b),
        (a, b) => a.is_none() && b.is_none(),
    };
    assert!(same_state, "{case}\n got {state:?}");
}

fn replay_message(reg: &Registry, def: &Definition, dev: &DeviceRecord, case: &Json) {
    let msg_type = case["type"].as_str().unwrap();
    let mut m = if msg_type == "raw" {
        let bytes: Vec<u8> = serde_json::from_value(case["data"].clone()).unwrap();
        frame(sonoff_cluster(), &bytes)
    } else {
        msg(sonoff_cluster(), msg_type, case["data"].clone())
    };
    m.endpoint = u8::try_from(case["ep"].as_u64().unwrap()).unwrap();
    let out = convert(reg, def, dev, m);
    assert!(same(&out, &case["out"]), "{case}\n got {out}");
}

/// JSON equality with numbers compared to 1e-12 (serde_json parses the fixture's floats to the
/// nearest few ulps only).
fn same(a: &Json, b: &Json) -> bool {
    match (a, b) {
        (Json::Number(x), Json::Number(y)) => {
            let (x, y) = (x.as_f64().unwrap(), y.as_f64().unwrap());
            (x - y).abs() <= 1e-12 * x.abs().max(1.0)
        }
        (Json::Array(x), Json::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(x, y)| same(x, y))
        }
        (Json::Object(x), Json::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| same(v, w)))
        }
        _ => a == b,
    }
}

fn sonoff_cluster() -> &'static str {
    vendors::sonoff::CLUSTER
}

fn replay(fixture: &str, offset: i64) {
    let reg = registry();
    with_utc_offset(offset, || {
        for line in fixture.lines() {
            let case: Json = serde_json::from_str(line).unwrap();
            let dev = swv(
                case["model"].as_str().unwrap(),
                case["fw"].as_str().unwrap(),
            );
            let def = reg.find_device(&dev).expect("SWV definition");
            if case.get("key").is_some() {
                replay_set(&reg, &def, &dev, &case);
            } else {
                replay_message(&reg, &def, &dev, &case);
            }
        }
    });
}

#[test]
fn swv_irrigation_like_herdsman() {
    replay(include_str!("fixtures/swv_herdsman.jsonl"), 0);
    replay(
        include_str!("fixtures/swv_herdsman_ist.jsonl"),
        5 * 3600 + 1800,
    );
}

/// A configure step: `[kind, endpoint, cluster, ..]` (endpoint `null`: every endpoint with the
/// cluster, or the definition's).
fn step(a: &Action) -> Json {
    match a {
        Action::Optional(a) => step(a),
        Action::IfFirmware {
            version, actions, ..
        } => {
            json!([
                "if_firmware",
                version,
                actions.iter().map(step).collect::<Vec<_>>()
            ])
        }
        Action::Zcl(ZclAction::Bind {
            endpoint, cluster, ..
        }) => json!(["bind", endpoint, cluster]),
        Action::Zcl(ZclAction::Read {
            endpoint,
            cluster,
            attributes,
            ..
        }) => json!(["read", endpoint, cluster, attributes]),
        Action::Zcl(ZclAction::ConfigureReporting {
            cluster,
            attribute,
            min,
            max,
            change,
            ..
        }) => json!(["report", cluster, attribute, min, max, change]),
        other => panic!("unexpected configure step {other:?}"),
    }
}

/// herdsman's configure of an SWV-ZF2 (node, mock endpoints 1 and 2): the definition's steps,
/// then the extends' (flow reporting, battery, genPollCtrl, the STATE_GET reads).
#[test]
fn swv_zf2_configure_like_herdsman() {
    let reg = registry();
    let def = reg.find_device(&swv("SWV-ZF2", "1.0.9")).unwrap();
    let steps: Vec<Json> = flat_configure(&def).iter().map(step).collect();
    let (ew, power) = (sonoff_cluster(), "genPowerCfg");
    let mut expected = vec![
        json!(["bind", 1, "genOnOff"]),
        json!(["read", 1, "genOnOff", ["onOff"]]),
        json!(["bind", 2, "genOnOff"]),
        json!(["read", 2, "genOnOff", ["onOff"]]),
        // herdsman reads it by ID (0x500c)
        json!(["read", 1, ew, ["valveAbnormalState"]]),
        json!([
            "if_firmware",
            "1.0.9",
            [["read", 1, ew, ["unitOfWaterFlow"]]]
        ]),
        json!(["bind", null, "msFlowMeasurement"]),
        json!(["report", "msFlowMeasurement", "measuredValue", 10, 3600, 1]),
        json!(["bind", null, power]),
        json!([
            "report",
            power,
            "batteryPercentageRemaining",
            3600,
            65000,
            10
        ]),
        json!(["read", null, power, ["batteryPercentageRemaining"]]),
        json!(["bind", null, "genPollCtrl"]),
    ];
    for a in [
        "childLock",
        "realTimeIrrigationDuration",
        "realTimeIrrigationVolume",
        "hourIrrigationDuration",
        "hourIrrigationVolume",
    ] {
        expected.push(json!(["read", null, ew, [a]]));
    }
    assert_eq!(steps, expected);
}

/// `fzConvert` of the SWV-ZF2 flow: endpoint 1 only, tenths of m³/h, `null` for an invalid value.
#[test]
fn swv_zf2_flow() {
    let reg = registry();
    let dev = swv("SWV-ZF2", "1.0.9");
    let def = reg.find_device(&dev).unwrap();
    let flow = |ep: u8, value: Json| {
        let mut m = msg(
            "msFlowMeasurement",
            "attributeReport",
            json!({ "measuredValue": value }),
        );
        m.endpoint = ep;
        convert(&reg, &def, &dev, m)
    };
    assert_eq!(flow(1, json!(25)), json!({"flow": 2.5}));
    assert_eq!(flow(1, json!(0xffff)), json!({"flow": null}));
    assert_eq!(flow(1, json!(null)), json!({"flow": null}));
    assert_eq!(flow(2, json!(25)), json!({}));
}

/// The device dependent exposes, from herdsman's `exposes(device)` in node: firmware with the
/// unified units adds `water_flow_unit` and the imperial gallon, older firmware sets the unit
/// per manual irrigation; the dual valve has its plans and status per endpoint.
#[test]
fn swv_exposes_follow_firmware_like_herdsman() {
    let reg = registry();
    let exposes = |model: &str, fw: &str| {
        let dev = swv(model, fw);
        let def = reg.find_device(&dev).unwrap();
        def.payload(Some(&dev))["exposes"]
            .as_array()
            .unwrap()
            .clone()
    };
    let has = |e: &[Json], property: &str| e.iter().any(|e| e["property"] == property);
    let values = |e: &[Json], property: &str, feature: Option<&str>| -> Json {
        let e = e.iter().find(|e| e["property"] == property).unwrap();
        match feature {
            None => e["values"].clone(),
            Some(f) => {
                let features = e["features"].as_array().unwrap();
                features.iter().find(|x| x["property"] == f).unwrap()["values"].clone()
            }
        }
    };
    let (all, legacy) = (
        json!(["us_gallon", "liter", "imperial_gallon"]),
        json!(["us_gallon", "liter"]),
    );

    let new = exposes("SWV-ZFE", "1.1.0");
    assert!(has(&new, "water_flow_unit") && !has(&new, "irrigation_amount_unit"));
    let flow_units = json!(["liter", "us_gallon", "imperial_gallon"]);
    assert_eq!(values(&new, "water_flow_unit", None), flow_units);
    let status = values(
        &new,
        "irrigation_schedule_status",
        Some("irrigation_amount_unit"),
    );
    assert_eq!(status, all);

    let old = exposes("SWV-ZFE", "1.0.5");
    assert!(!has(&old, "water_flow_unit") && has(&old, "irrigation_amount_unit"));
    for plan in ["irrigation_plan_settings", "irrigation_plan_report"] {
        assert_eq!(values(&old, plan, Some("irrigation_amount_unit")), legacy);
    }

    let dual = exposes("SWV-ZF2", "1.0.9");
    for p in [
        "irrigation_plan_settings_2",
        "irrigation_plan_removed_report_1",
        "irrigation_schedule_status_2",
        "actual_irrigation_amount_1",
        "real_time_irrigation_duration_1",
        "real_time_irrigation_volume",
    ] {
        assert!(has(&dual, p), "{p}");
    }

    let zne = exposes("SWV-ZNE", "1.1.0");
    assert!(!has(&zne, "water_flow_unit") && !has(&zne, "actual_irrigation_amount"));
}
