//! SNZB-09P: alerts, alarm status, power supply mode and battery. Expected values follow
//! herdsman's `fzLocal.snzb_09p_*`, `tzLocal.snzb_09p_alert` and
//! `sonoffExtend.powerSupplyModeWithChangeBatteryState`.

use serde_json::json;

use super::*;
use crate::devices::DeviceEvent;

fn siren(firmware: &str) -> DeviceRecord {
    DeviceRecord {
        sw_build_id: Some(firmware.into()),
        ..sonoff_device("SNZB-09P", "0x00124b0000009091")
    }
}

#[test]
fn snzb_09p_alerts_and_status() {
    let reg = registry();
    let dev = siren("1.1.9");
    let def = reg.find_device(&dev).expect("SNZB-09P");

    // alertCommand [4, 1]: manual alarm; [4, 0]: none; other first bytes are not alerts
    assert_eq!(
        convert(&reg, &def, &dev, raw(&[0x19, 0x05, 0x0f, 0x04, 0x01])),
        json!({"alarm_type": "manual", "siren_on": "ON"})
    );
    assert_eq!(
        convert(&reg, &def, &dev, raw(&[0x19, 0x06, 0x0f, 0x04, 0x00])),
        json!({"alarm_type": "none", "siren_on": "OFF"})
    );
    assert_eq!(
        convert(&reg, &def, &dev, raw(&[0x19, 0x07, 0x0f, 0x03, 0x01])),
        json!({})
    );
    assert_eq!(
        convert(&reg, &def, &dev, raw(&[0x19, 0x08, 0x0e, 0x04, 0x01])),
        json!({})
    );
    let status = |s: u8| {
        msg(
            "customClusterEwelink",
            "readResponse",
            json!({"alarmStatus": s}),
        )
    };
    assert_eq!(
        convert(&reg, &def, &dev, status(2)),
        json!({"alarm_type": "scene", "siren_on": "ON"})
    );
    assert_eq!(convert(&reg, &def, &dev, status(3)), json!({}));

    // ON sends 0, anything else 1, without default response
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"siren_on": "ON"}),
        "siren_on",
    )
    .unwrap();
    assert_eq!(
        command_of(&r.actions[0]),
        ("customClusterEwelink", 0x0f, &[0][..])
    );
    assert!(matches!(
        &r.actions[0],
        Action::Zcl(ZclAction::Command(ZclCommand {
            disable_response: true,
            ..
        }))
    ));
    assert_eq!(r.state, data(json!({"siren_on": "ON"})));
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"siren_on": "OFF"}),
        "siren_on",
    )
    .unwrap();
    assert_eq!(
        command_of(&r.actions[0]),
        ("customClusterEwelink", 0x0f, &[1][..])
    );

    // alarmStatus is read on start, join, announce and interview
    let hook = &def.on_event[0];
    assert_eq!(
        hook.events,
        [
            DeviceEvent::Start,
            DeviceEvent::Joined,
            DeviceEvent::Announce,
            DeviceEvent::Interview
        ]
    );
    assert!(matches!(&hook.actions[..], [Action::IfFirmware { .. }]));
}

#[test]
fn snzb_09p_power_supply_and_battery() {
    let reg = registry();
    let dev = siren("1.1.9");
    let def = reg.find_device(&dev).expect("SNZB-09P");
    let mode = |m: u8| {
        msg(
            "customClusterEwelink",
            "attributeReport",
            json!({"powerSupplyMode": m}),
        )
    };
    let battery = |b: u8| {
        msg(
            "genPowerCfg",
            "attributeReport",
            json!({"batteryPercentageRemaining": b}),
        )
    };

    assert_eq!(
        convert_in(&reg, &def, &dev, json!({"battery": 80}), mode(1)),
        json!({"power_supply_mode": "external", "battery": null})
    );
    assert_eq!(
        convert_in(&reg, &def, &dev, json!({"battery": 100}), mode(1)),
        json!({"power_supply_mode": "external"})
    );
    assert_eq!(
        convert(&reg, &def, &dev, mode(0)),
        json!({"power_supply_mode": "battery"})
    );
    // the battery is read on external power
    let state = Payload::new();
    let dev = &Arc::new(dev.test_copy());
    let actions = reg.respond(&def, &mode(1), &meta(&reg, &def, dev, &state));
    assert!(
        matches!(&actions[..], [Action::Optional(a)]
            if **a == native_read("genPowerCfg", &["batteryPercentageRemaining"])),
        "{actions:?}"
    );
    let dev = &Arc::new(dev.test_copy());
    assert!(
        reg.respond(&def, &mode(0), &meta(&reg, &def, dev, &state))
            .is_empty()
    );

    assert_eq!(
        convert(&reg, &def, dev, battery(171)),
        json!({"battery": 85.5})
    );
    assert_eq!(convert(&reg, &def, dev, battery(255)), json!({}));
    let external = json!({"power_supply_mode": "external"});
    assert_eq!(
        convert_in(&reg, &def, dev, external.clone(), battery(171)),
        json!({})
    );
    assert_eq!(
        convert_in(&reg, &def, dev, external, battery(200)),
        json!({"battery": 100})
    );
}

#[test]
fn snzb_09p_chimes_from_1_1_9() {
    let reg = registry();
    let sound_types = |firmware: &str| {
        let dev = siren(firmware);
        let def = reg.find_device(&dev).unwrap();
        let e = def
            .exposes_for(Some(&dev))
            .into_iter()
            .find(|e| e.name.as_deref() == Some("alarm_sound_type"))
            .unwrap();
        serde_json::to_value(e).unwrap()["values"]
            .as_array()
            .unwrap()
            .len()
    };
    assert_eq!(sound_types("1.1.8"), 10);
    assert_eq!(sound_types("1.1.9"), 15);
}
