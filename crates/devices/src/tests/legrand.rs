use serde_json::json;

use super::*;
use crate::DeviceEvent;
use protocol::zcl::dt;
use protocol::zcl::specific::{ClusterCommand, gen_identify};

const LEGRAND: u16 = 0x1021;

/// Legrand's modelID: a leading space and NUL padding.
fn model_id(name: &str, nuls: usize) -> String {
    format!(" {name}{}", "\0".repeat(nuls))
}

/// The definition and a device of a Legrand modelID.
fn legrand(name: &str, nuls: usize) -> (Registry, Arc<Definition>, DeviceRecord) {
    let reg = registry();
    let id = model_id(name, nuls);
    let def = reg.find(Some(&id), None).expect(name);
    (reg, def, device(&id))
}

/// A write to `manuSpecificLegrandDevices` with `legrandOptions`.
/// `legrandOptions` carry `disableDefaultResponse: true`, herdsman's default for a write: the
/// write response is still waited for.
fn legrand_write(attribute: &str, data_type: u8, value: Json) -> Action {
    Action::Zcl(
        ZclAction::write(
            "manuSpecificLegrandDevices",
            vec![(attribute.into(), Some(data_type), value)],
        )
        .manufacturer(LEGRAND),
    )
}

/// `fzLegrand.cluster_fc01` (lib/legrand.ts): read responses only.
#[test]
fn legrand_cluster_fc01() {
    let (reg, def, dev) = legrand("Dimmer switch w/o neutral", 5);
    let data = json!({"deviceMode": 257, "ledInDark": 1, "ledIfOn": 0});
    let read = convert(
        &reg,
        &def,
        &dev,
        msg("manuSpecificLegrandDevices", "readResponse", data.clone()),
    );
    assert_eq!(
        read,
        json!({"device_mode": "dimmer_on", "led_in_dark": "ON", "led_if_on": "OFF"})
    );
    let report = convert(
        &reg,
        &def,
        &dev,
        msg(
            "manuSpecificLegrandDevices",
            "readResponse",
            json!({"deviceMode": 9}),
        ),
    );
    assert_eq!(report, json!({"device_mode": "unknown"}));
}

/// `tzLegrand.led_mode` and `tzLegrand.legrand_device_mode` (lib/legrand.ts).
#[test]
fn legrand_led_and_device_mode() {
    let (reg, def, dev) = legrand("Dimmer switch w/o neutral", 5);
    let set = |message: Json, key: &str| set_with(&reg, &def, &dev, json!({}), message, key);

    let r = set(json!({"led_in_dark": "ON"}), "led_in_dark").unwrap();
    assert_eq!(r.actions, [legrand_write("1", dt::BOOL, json!(true))]);
    assert_eq!(Json::Object(r.state), json!({"led_in_dark": "ON"}));
    let r = set(json!({"led_if_on": "OFF"}), "led_if_on").unwrap();
    assert_eq!(r.actions, [legrand_write("2", dt::BOOL, json!(false))]);

    let r = set(json!({"device_mode": "Dimmer_Off"}), "device_mode").unwrap();
    assert_eq!(
        r.actions,
        [legrand_write("deviceMode", dt::DATA16, json!(0x0100))]
    );
    assert_eq!(Json::Object(r.state), json!({"device_mode": "dimmer_off"}));
    assert_eq!(
        set(json!({"device_mode": "x"}), "device_mode")
            .unwrap_err()
            .to_string(),
        "'x' not allowed, choose between: dimmer_on,dimmer_off,switch,auto,pilot_on,pilot_off"
    );
    assert_eq!(
        set(json!({"device_mode": 1}), "device_mode")
            .unwrap_err()
            .to_string(),
        "'device_mode' is not a string, got number (1)"
    );
}

/// `tzLegrand.identify` (lib/legrand.ts): the `identity_effect` option, then 10 s.
#[test]
fn legrand_identify() {
    let (reg, def, dev) = legrand("Dimmer switch w/o neutral", 5);
    let identify = |options: Json| {
        let options = data(options);
        let message = data(json!({"identify": "identify"}));
        let dev = Arc::new(dev.test_copy());
        let meta = Meta::new(&def, &dev, reg.store(), &options, &EMPTY).for_set(&message);
        let index = reg.find_converter(&def, "identify").expect("converter");
        reg.run_set(&def, index, "identify", &json!("identify"), &meta)
            .unwrap()
            .actions
    };
    let effect = |effectid, effectvariant| {
        Action::Zcl(ZclAction::cluster_command(&gen_identify::TriggerEffect {
            effectid,
            effectvariant,
        }))
    };
    let ten_seconds = Action::Zcl(ZclAction::cluster_command(&gen_identify::Identify {
        identifytime: 10,
    }));
    assert_eq!(identify(json!({})), [effect(0, 0), ten_seconds.clone()]);
    assert_eq!(
        identify(json!({"identity_effect": {"effect": "blink green", "color": "red"}})),
        [effect(2, 1), ten_seconds]
    );
    assert_eq!(gen_identify::Identify::CLUSTER, "genIdentify");
}

/// The scene buttons of 067755 (devices/legrand.ts local converter): by group ID.
#[test]
fn legrand_scene_buttons() {
    let (reg, def, dev) = legrand("Pocket remote", 17);
    let recall = |group: u64| {
        convert(
            &reg,
            &def,
            &dev,
            msg("genScenes", "commandRecall", json!({"groupid": group})),
        )
    };
    assert_eq!(
        recall(65516),
        json!({"action": "button_2", "action_group": 65516})
    );
    assert_eq!(
        recall(12),
        json!({"action": "recall_group_12", "action_group": 12})
    );
}

/// 067773: `meta.publishDuplicateTransaction` publishes repeated transaction numbers, and
/// `readInitialBatteryState` reads the battery voltage when the remote announces itself.
#[test]
fn legrand_remote() {
    let (reg, def, dev) = legrand("Remote switch", 17);
    assert!(def.flags.publish_duplicate_transaction);
    let on = || {
        let dev = Arc::new(dev.test_copy());
        let meta = Meta::new(&def, &dev, reg.store(), &EMPTY, &EMPTY);
        Json::Object(reg.convert_from_zigbee(
            &def,
            &cmd("genOnOff", "commandOn", 1, 7, json!({})),
            &meta,
        ))
    };
    assert_eq!(on(), json!({"action": "on"}));
    assert_eq!(on(), json!({"action": "on"}), "the same transaction again");

    let read = Action::Zcl(
        ZclAction::read("genPowerCfg", ["batteryVoltage"])
            .endpoint(1)
            .manufacturer(LEGRAND)
            .disable_default_response(true),
    );
    let announce: Vec<&Action> = def
        .on_event
        .iter()
        .filter(|h| h.events.contains(&DeviceEvent::Announce))
        .flat_map(|h| &h.actions)
        .collect();
    assert_eq!(announce, [&read]);
}

/// legrand.ts 412015: the DIN power consumption module loses its reporting with its power, so
/// every announce configures the recorded reportings again (`m.reconfigureReportingsOnDeviceAnnounce`
/// written out in the definition).
#[test]
fn din_power_module_reconfigures_reporting_on_announce() {
    let (_, def, _) = legrand("DIN power consumption module", 0);
    assert_eq!(def.model, "412015");
    let hooks: Vec<_> = def
        .on_event
        .iter()
        .map(|h| (&h.events, &h.actions))
        .collect();
    assert_eq!(
        hooks,
        [(
            &vec![DeviceEvent::Announce],
            &vec![Action::Restore(Restore::Reporting(None))]
        )]
    );
}

/// `fz.lighting_ballast_configuration` (converters/fromZigbee.ts)
#[test]
fn ballast_configuration() {
    let (reg, def, dev) = legrand("Dimmer switch w/o neutral", 5);
    let out = convert(
        &reg,
        &def,
        &dev,
        msg(
            "lightingBallastCfg",
            "readResponse",
            json!({"ballastStatus": 2, "minLevel": 10, "lampAlarmMode": 1}),
        ),
    );
    assert_eq!(
        out,
        json!({
            "ballast_status_non_operational": false,
            "ballast_status_lamp_failure": true,
            "ballast_minimum_level": 10,
            "ballast_lamp_alarm_lamp_burn_hours": true,
        })
    );
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"ballast_config": {"min_level": 5, "power_on_level": 200}}),
        "ballast_config",
    )
    .unwrap();
    let write = |attribute: &str, value: u64| {
        Action::Zcl(ZclAction::write(
            "lightingBallastCfg",
            vec![(attribute.into(), None, json!(value))],
        ))
    };
    assert_eq!(
        r.actions,
        [write("minLevel", 5), write("powerOnLevel", 200)]
    );
}

/// 067776A (`legrand.getCover`): the cover has a tilt once the device reports calibration mode
/// 4 (venetian / BSO), none for the other modes or before it reports one.
#[test]
fn shutter_tilt_follows_the_cached_calibration_mode() {
    let (_, def, dev) = legrand("Shutter SW with level control", 1);
    let cover_features = |mode: Option<u64>| {
        let mut dev = dev.test_copy();
        dev.ep_list = vec![1];
        if let Some(mode) = mode {
            dev.endpoint_mut(1).cache_attributes(
                "closuresWindowCovering",
                &data(json!({ "calibrationMode": mode })),
            );
        }
        let exposes = serde_json::to_value(def.exposes_for(Some(&dev))).unwrap();
        let cover = (exposes.as_array().unwrap().iter())
            .find(|e| e["type"] == "cover")
            .expect("a cover")
            .clone();
        (cover["features"].as_array().unwrap().iter())
            .map(|f| f["property"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(cover_features(None), ["state", "position"]);
    assert_eq!(cover_features(Some(3)), ["state", "position"]);
    assert_eq!(cover_features(Some(4)), ["state", "position", "tilt"]);
}
