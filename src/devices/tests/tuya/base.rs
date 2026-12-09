//! `tuya::base()`: time sync, gateway status, queries, device conditions and firmware ids.

use serde_json::{Value as Json, json};

use super::*;

#[test]
fn tuya_base_answers_time_sync_and_gateway_status() {
    let reg = registry();
    let def = reg.find(Some("TS011F"), Some("_TZ3000_2iiimqs9")).unwrap();
    let dev = tuya_device("TS011F", "_TZ3000_2iiimqs9");
    let state = Payload::new();
    let respond = |options: Json, msg_type: &str| {
        let options = options.as_object().cloned().unwrap();
        let dev = Arc::new(dev.test_copy());
        let meta = Meta::new(&def, &dev, reg.store(), &options, &state);
        reg.respond(&def, &msg("manuSpecificTuya", msg_type, json!({})), &meta)
    };
    // default time_start "off": no reply
    assert!(respond(json!({}), "commandMcuSyncTime").is_empty());
    let r = respond(json!({"time_start": "1970"}), "commandMcuSyncTime");
    assert!(
        matches!(&r[..], [Action::Zcl(ZclAction::Command(ZclCommand { command: 0x24, payload, .. }))] if payload.len() == 10 && payload[..2] == [8, 0])
    );
    let r = respond(json!({}), "commandMcuGatewayConnectionStatus");
    assert!(
        matches!(&r[..], [Action::Zcl(ZclAction::Command(ZclCommand { command: 0x25, payload, disable_response: true, .. }))] if payload == &[1, 0, 1])
    );

    // 2024-01-01T00:00:00Z, UTC+1
    let p = protocol::zcl::specific::ClusterCommand::payload(&vendors::tuya::sync_time_command(
        "2000",
        1_704_067_200,
        3600,
    ));
    let utc = u32::try_from(1_704_067_200 - protocol::zcl::UTC_EPOCH).unwrap();
    assert_eq!(p[2..6], utc.to_be_bytes());
    assert_eq!(p[6..10], (utc + 3600).to_be_bytes());
}

/// The device conditions of herdsman's predicates survive the script (TS011F_plug_3's metering
/// poll, TS0001_power's reporting at configure).
#[test]
fn tuya_device_conditions_from_scripts() {
    fn conditions(actions: &[Action], out: &mut Vec<DeviceCondition>) {
        for a in actions {
            match a {
                Action::IfDevice {
                    condition,
                    actions,
                    otherwise,
                } => {
                    out.push(condition.clone());
                    conditions(actions, out);
                    conditions(otherwise, out);
                }
                Action::Optional(a) => conditions(std::slice::from_ref(a), out),
                Action::ForEachEndpoint { actions, .. } => conditions(actions, out),
                _ => {}
            }
        }
    }
    let reg = registry();
    let dev = |m: &str, v: u64, sw: Option<&str>| DeviceRecord {
        manuf_name: Some(m.into()),
        app_version: Some(v),
        sw_build_id: sw.map(Into::into),
        ..device("TS011F")
    };
    let plug = reg.find_device(&dev("_TZ3000_x", 160, None)).unwrap();
    assert_eq!(plug.model, "TS011F_plug_3");
    let mut c = vec![];
    for p in &plug.poll {
        conditions(&p.actions, &mut c);
    }
    let metering = c.first().expect("metering poll condition");
    assert!(metering.matches(&dev("_TZ3000_x", 192, None)));
    assert!(metering.matches(&dev("_TZ3000_x", 1, Some("1.0.5\0"))));
    assert!(!metering.matches(&dev("_TZ3000_x", 1, None)));

    let switch = reg.find(Some("TS0001"), Some("_TZ3000_tgddllx4")).unwrap();
    // a white label of TS0001_power, which shares its configure
    assert_eq!(switch.model, "CR-MNZ1");
    let mut c = vec![];
    conditions(&switch.configure, &mut c);
    let polled = c.first().expect("configure condition");
    let sw = |m: &str, v: u64| DeviceRecord {
        manuf_name: Some(m.into()),
        app_version: Some(v),
        ..device("TS0001")
    };
    assert!(polled.matches(&sw("_TZ3000_xkap8wtb", 100)));
    assert!(!polled.matches(&sw("_TZ3000_xkap8wtb", 74)));
    assert!(polled.matches(&sw("_TZ3000_tgddllx4", 1)));
}

#[test]
fn tuya_query_on_device_announce_and_disable_default_response() {
    let reg = registry();
    // NAS-WV03B / L14: queryOnDeviceAnnounce
    let l14 = reg
        .find(Some("TS0601"), Some("_TZE284_nnhwcvbk"))
        .expect("L14");
    assert!(
        matches!(&l14.on_event[..], [hook] if hook.events == [DeviceEvent::Announce]
            && matches!(&hook.actions[..], [Action::Zcl(ZclAction::Command(ZclCommand { cluster, command: 0x03, .. }))] if cluster == "manuSpecificTuya")),
        "{:?}",
        l14.on_event
    );
    let plain = reg.find(Some("TS011F"), Some("_TZ3000_2iiimqs9")).unwrap();
    assert!(plain.on_event.is_empty());

    // TS0003: meta.disableDefaultResponse applies to the commands of /set
    let dev = tuya_device("TS0003", "_TZ3000_xxxxxxxx");
    let def = reg.find_device(&dev).expect("TS0003");
    assert!(def.disable_default_response);
    let message = data(json!({"state": "ON"}));
    let dev = &Arc::new(dev.test_copy());
    let m = tuya_meta(&reg, &def, dev, &message, Some("left"));
    let r = reg.convert_set(&def, "state", &json!("ON"), &m).unwrap();
    assert!(
        matches!(
            &r.actions[..],
            [Action::Zcl(ZclAction::Command(ZclCommand {
                disable_response: true,
                ..
            }))]
        ),
        "{:?}",
        r.actions
    );
}

#[test]
fn tuya_firmware_id_from_app_version_and_mcu_version() {
    let reg = registry();
    let def = reg.find(Some("TS011F"), Some("_TZ3000_2iiimqs9")).unwrap();
    let step = def
        .configure
        .iter()
        .find_map(|a| match a {
            Action::ForDevice(f) => Some(f.clone()),
            _ => None,
        })
        .expect("tuyaFirmwareId configure step");
    let field = |actions: &[Action]| -> Vec<(DeviceField, Json)> {
        actions
            .iter()
            .filter_map(|a| match a {
                Action::SetDeviceField { field, value, .. } => Some((field.clone(), value.clone())),
                _ => None,
            })
            .collect()
    };
    // appVersion 70 = 0b01_00_0110: 1.0.6
    let mut dev = tuya_device("TS011F", "_TZ3000_2iiimqs9");
    dev.app_version = Some(70);
    assert_eq!(
        field(&(step.0)(&dev, &DeviceStore::default(), &Payload::new())),
        vec![
            (DeviceField::SwBuildId, json!("1.0.6")),
            (DeviceField::Meta("hasCustomFirmwareId".into()), json!(true))
        ]
    );
    // a build ID of the device itself stays
    dev.sw_build_id = Some("0122052017".into());
    assert!((step.0)(&dev, &DeviceStore::default(), &Payload::new()).is_empty());
    // ... unless it was set by tuyaFirmwareId before
    dev.meta.insert("hasCustomFirmwareId".into(), json!(true));
    assert_eq!(
        field(&(step.0)(&dev, &DeviceStore::default(), &Payload::new()))[0].1,
        json!("1.0.6")
    );

    // TS0601: asks the MCU version, the reply sets both
    let l14 = reg.find(Some("TS0601"), Some("_TZE284_nnhwcvbk")).unwrap();
    let mut dev = tuya_device("TS0601", "_TZE284_nnhwcvbk");
    dev.app_version = Some(70);
    let step = l14
        .configure
        .iter()
        .find_map(|a| match a {
            Action::ForDevice(f) => Some(f.clone()),
            _ => None,
        })
        .unwrap();
    assert!(matches!(
        &(step.0)(&dev, &DeviceStore::default(), &Payload::new())[..],
        [Action::Zcl(ZclAction::Command(ZclCommand { cluster, command: 0x10, payload, .. }))] if cluster == "manuSpecificTuya" && payload == &[2, 0]
    ));
    let state = Payload::new();
    let dev = &Arc::new(dev.test_copy());
    let m = tuya_meta(&reg, &l14, dev, &state, None);
    let reply = msg(
        "manuSpecificTuya",
        "commandMcuVersionResponse",
        json!({"seq": 2, "version": 147}),
    );
    assert_eq!(
        field(&reg.respond(&l14, &reply, &m.meta))[0].1,
        json!("Zigbee module: 1.0.6, MCU module: 2.1.3")
    );
}

/// TS0001_fingerbot firmware 1.3.3 reports its datapoints with command 0x05
/// (`commandActiveStatusReportAlt`), which `tuya_datapoints` converts like a data report. Its
/// datapoint 105 is 1 with a good battery and 0 with an empty one (zigbee2mqtt issue #33793,
/// frame `..6902000400000001`): published as `battery_low` on that firmware (a deliberate
/// difference from herdsman), as herdsman's `battery` on the others.
#[test]
fn fingerbot_alt_status_reports() {
    let reg = registry();
    let mut dev = tuya_device("TS0001", "_TZ3210_7vgttna6");
    let def = def_of(&reg, &dev, "TS0001_fingerbot");
    // each with its own ZCL transaction number: herdsman skips a repeated one
    // (`hasAlreadyProcessedMessage`)
    let alt = |dev: &DeviceRecord, tsn: u8, dps: Json| {
        let m = cmd(
            "manuSpecificTuya",
            "commandActiveStatusReportAlt",
            1,
            tsn,
            json!({"seq": 1792, "dpValues": dps}),
        );
        convert(&reg, &def, dev, m)
    };
    let exposed = |dev: &DeviceRecord| {
        let exposes = serde_json::to_value(def.exposes_for(Some(dev))).unwrap();
        names(&exposes)[..3]
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
    };

    dev.sw_build_id = Some("1.2.2".into());
    assert_eq!(
        alt(&dev, 160, json!([value_dp(105, 100)])),
        json!({"battery": 100})
    );
    assert_eq!(exposed(&dev), ["switch", "battery", "mode"]);

    dev.sw_build_id = Some("1.3.3".into());
    assert_eq!(
        alt(&dev, 166, json!([value_dp(105, 1)])),
        json!({"battery_low": false})
    );
    assert_eq!(
        alt(&dev, 167, json!([value_dp(105, 0)])),
        json!({"battery_low": true})
    );
    assert_eq!(exposed(&dev), ["switch", "battery_low", "mode"]);
    assert_eq!(
        alt(&dev, 172, json!([value_dp(102, 85)])),
        json!({"lower": 85})
    );
    assert_eq!(
        alt(&dev, 174, json!([{"dp": 104, "datatype": 4, "data": [1]}])),
        json!({"reverse": "ON"})
    );
}
