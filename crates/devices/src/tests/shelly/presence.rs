//! S4SN-0U61X Presence Gen4: occupancy per tracked person and the RPC presence settings.
//! `fixtures/s4sn_0u61x_exposes.json` is herdsman's `definition.exposes(device)` for a device with
//! endpoints 1-10 and 239 and `meta.presence_zone_count = 2`.

use serde_json::{Value as Json, json};

use super::*;

fn presence(meta: Json) -> DeviceRecord {
    let mut endpoints: Vec<(u8, &[u16], &[u16])> =
        (1..=10).map(|e| (e, &[1030][..], &[][..])).collect();
    endpoints.push((239, &[64513, 64514], &[]));
    let mut dev = with_endpoints(shelly_device("Presence", "0x8c65a3fffe000201"), &endpoints);
    dev.meta = meta.as_object().cloned().unwrap_or_default();
    dev
}

/// The RPC message of a retried send (herdsman `rpcSendWithRetry`: 3 attempts, 1.5 s apart).
fn retried_rpc(actions: &[Action]) -> Json {
    let [
        Action::Retry {
            attempts: 3,
            pause_ms: 1500,
            actions,
            options: None,
        },
    ] = actions
    else {
        panic!("{actions:?}")
    };
    rpc_message(actions)
}

#[test]
fn presence_exposes_match_herdsman_for_a_real_device() {
    let reg = registry();
    let dev = presence(json!({"presence_zone_count": 2}));
    let def = reg.find_device(&dev).expect("Presence Gen4");
    assert_eq!(def.model, "S4SN-0U61X");
    let ours: Vec<Json> = def
        .exposes_for(Some(&dev))
        .iter()
        .map(|e| serde_json::to_value(e).unwrap())
        .filter(|e| e["name"] != "linkquality")
        .collect();
    let herdsman: Json =
        serde_json::from_str(include_str!("fixtures/s4sn_0u61x_exposes.json")).unwrap();
    assert_eq!(Json::Array(ours), herdsman);
}

#[test]
fn presence_occupancy_per_tracked_person() {
    let reg = registry();
    let dev = presence(json!({}));
    let def = reg.find_device(&dev).unwrap();
    let report = |ep: u8, v: i64| {
        cmd(
            "msOccupancySensing",
            "attributeReport",
            ep,
            1,
            json!({"occupancy": v}),
        )
    };
    assert_eq!(
        convert(&reg, &def, &dev, report(3, 1)),
        json!({"occupancy_3": true})
    );
    assert_eq!(
        convert(&reg, &def, &dev, report(10, 2)),
        json!({"occupancy_10": false})
    );
    // not a person's endpoint
    assert_eq!(convert(&reg, &def, &dev, report(239, 1)), json!({}));
    // reporting on all ten endpoints, each failure on its own
    for (i, step) in def.configure[..10].iter().enumerate() {
        let ep = u8::try_from(i + 1).unwrap();
        assert!(
            matches!(step, Action::Optional(a) if matches!(a.as_ref(),
                Action::ForEachEndpoint { endpoints: EndpointSelector::Ids(ids), .. } if ids == &[ep])),
            "{step:?}"
        );
    }
}

#[test]
fn presence_zone_delays_go_to_the_zone_over_rpc() {
    let reg = registry();
    let dev = presence(json!({}));
    let def = reg.find_device(&dev).unwrap();
    let (actions, state) =
        set_routed(&reg, &def, &dev, None, "presence_delay_1", json!(12.5)).unwrap();
    assert_eq!(
        retried_rpc(&actions),
        json!({"id": 1, "method": "PresenceZone.SetConfig",
               "params": {"id": 200, "config": {"presence_thr": 13}}})
    );
    assert_eq!(state, data(json!({"presence_delay_1": 13})));
    // discovered zone ids, clamped to an hour
    let dev = presence(json!({"presence_zone_count": 2, "presence_zone_ids": [200, 207]}));
    let (actions, _) = set_routed(&reg, &def, &dev, None, "absence_delay_2", json!(5000)).unwrap();
    assert_eq!(
        retried_rpc(&actions)["params"],
        json!({"id": 207, "config": {"absence_thr": 3600}})
    );
}

#[test]
fn presence_sensor_settings_write_only_the_given_values() {
    let reg = registry();
    let dev = presence(json!({}));
    let def = reg.find_device(&dev).unwrap();
    let (actions, state) = set_routed(
        &reg,
        &def,
        &dev,
        None,
        "tuning",
        json!({"motion_activation_threshold": 20, "detection_points": 30, "unknown": 1}),
    )
    .unwrap();
    assert_eq!(
        retried_rpc(&actions)["params"],
        json!({"config": {"sensor": {"points": 30, "state": {"det_act_thr": 20}}}})
    );
    assert_eq!(
        state,
        data(json!({"tuning": {"detection_points": 30, "motion_activation_threshold": 20}}))
    );
    let e = set_routed(
        &reg,
        &def,
        &dev,
        None,
        "detection",
        json!({"sensitivity": "custom"}),
    )
    .unwrap_err();
    assert_eq!(
        e.to_string(),
        "Sensitivity 'custom' is reported by the device, not set: adjust the individual detection thresholds instead"
    );
    let e = set_routed(&reg, &def, &dev, None, "leds", json!("x")).unwrap_err();
    assert_eq!(
        e.to_string(),
        "undefined is not a object, got string (\"x\")"
    );
    // nothing known given: nothing sent
    let (actions, state) = set_routed(&reg, &def, &dev, None, "leds", json!({})).unwrap();
    assert!(actions.is_empty() && state.is_empty());

    let (actions, state) = set_routed(&reg, &def, &dev, None, "eco_mode", json!(true)).unwrap();
    assert_eq!(
        retried_rpc(&actions),
        json!({"id": 1, "method": "Sys.SetConfig", "params": {"config": {"device": {"eco_mode": true}}}})
    );
    assert_eq!(state, data(json!({"eco_mode": true})));
}
