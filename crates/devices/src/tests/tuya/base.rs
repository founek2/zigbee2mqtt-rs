//! `tuya::base()`: time sync, gateway status, queries, device conditions and firmware ids.

use serde_json::{Value as Json, json};

use super::*;
use crate::CommandKey;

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
        matches!(&r[..], [Action::Zcl(ZclAction::Command(ZclCommand { command: CommandKey::Id(0x24), payload, .. }))] if payload.as_bytes().is_some_and(|p| p.len() == 10 && p[..2] == [8, 0]))
    );
    let r = respond(json!({}), "commandMcuGatewayConnectionStatus");
    assert!(
        matches!(&r[..], [Action::Zcl(ZclAction::Command(ZclCommand { command: CommandKey::Id(0x25), payload, disable_response: true, .. }))] if payload == &[1, 0, 1])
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
            && matches!(&hook.actions[..], [Action::Zcl(ZclAction::Command(ZclCommand { cluster, command: CommandKey::Id(0x03), .. }))] if cluster == "manuSpecificTuya")),
        "{:?}",
        l14.on_event
    );
    let plain = reg.find(Some("TS011F"), Some("_TZ3000_2iiimqs9")).unwrap();
    assert!(plain.on_event.is_empty());

    // TS0003: meta.disableDefaultResponse applies to the commands of /set
    let dev = tuya_device("TS0003", "_TZ3000_xxxxxxxx");
    let def = reg.find_device(&dev).expect("TS0003");
    assert!(def.flags.disable_default_response);
    let message = data(json!({"state": "ON"}));
    let dev = &Arc::new(dev.test_copy());
    let m = tuya_meta(&reg, &def, dev, &message, Some("left"));
    let r = reg.convert_set(&def, "state", &json!("ON"), &m).unwrap();
    assert!(
        matches!(
            &r.actions[..],
            [Action::Zcl(ZclAction::Command(ZclCommand {
                disable_default_response: true,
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
        .find(|a| is_for_device(a))
        .expect("tuyaFirmwareId configure step");
    let run = |dev: &DeviceRecord| device_actions(&reg, &def, dev, &Payload::new(), step);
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
        field(&run(&dev)),
        vec![
            (DeviceField::SwBuildId, json!("1.0.6")),
            (DeviceField::Meta("hasCustomFirmwareId".into()), json!(true))
        ]
    );
    // a build ID of the device itself stays
    dev.sw_build_id = Some("0122052017".into());
    assert!(run(&dev).is_empty());
    // ... unless it was set by tuyaFirmwareId before
    dev.meta.insert("hasCustomFirmwareId".into(), json!(true));
    assert_eq!(field(&run(&dev))[0].1, json!("1.0.6"));

    // TS0601: asks the MCU version, the reply sets both
    let l14 = reg.find(Some("TS0601"), Some("_TZE284_nnhwcvbk")).unwrap();
    let mut dev = tuya_device("TS0601", "_TZE284_nnhwcvbk");
    dev.app_version = Some(70);
    let step = l14.configure.iter().find(|a| is_for_device(a)).unwrap();
    assert!(matches!(
        &device_actions(&reg, &l14, &dev, &Payload::new(), step)[..],
        [Action::Zcl(ZclAction::Command(ZclCommand { cluster, command: CommandKey::Id(0x10), payload, .. }))] if cluster == "manuSpecificTuya" && payload == &[2, 0]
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

    // herdsman's `[0x69, "battery", raw]` sets the datapoint as well (sendData, a value)
    let set = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"battery": 50}),
        "battery",
    )
    .unwrap();
    let (cluster, id, payload) = command_of(&set.actions[0]);
    assert_eq!((cluster, id), ("manuSpecificTuya", 0x04));
    assert_eq!(payload[2..], [105, 2, 0, 4, 0, 0, 0, 50]);
}

/// `tuya.modernExtend.tuyaWeatherForecast()` (M8Pro: the current weather and 3 days,
/// temperatures below 1 sent one lower): a set sends the weather from the state with the new
/// value, and the device's `tuyaWeatherRequest` gets it for the days it asks.
#[test]
fn tuya_weather_forecast() {
    use protocol::zcl::specific::manu_specific_tuya::TuyaWeatherSync;
    let reg = registry();
    let def = reg
        .find(Some("TS0601"), Some("_TZE284_atuj3i0w"))
        .expect("M8Pro");
    let dev = tuya_device("TS0601", "_TZE284_atuj3i0w");
    let sync = |payload: Vec<u8>| {
        Action::Optional(Box::new(Action::Zcl(ZclAction::cluster_command(
            &TuyaWeatherSync { payload },
        ))))
    };
    let state = json!({"temperature_0": 0, "humidity_1": 60});
    let r = set_with(
        &reg,
        &def,
        &dev,
        state,
        json!({"condition_1": "rain"}),
        "condition_1",
    );
    let r = r.unwrap();
    assert_eq!(Json::Object(r.state), json!({"condition_1": "rain"}));
    #[rustfmt::skip]
    let payload = vec![0x11, 0, 0x12, 3, 0x13, 1,
        1, 0xff, 0xff, 0, 0, 0, 0, 0, 0,
        2, 0, 0, 0, 60, 0, 0, 0, 0,
        3, 0, 118, 0, 0,
        0];
    assert_eq!(r.actions, [sync(payload)]);

    let dev = Arc::new(dev);
    let state = data(json!({"temperature_1": 5}));
    let meta = Meta::new(&def, &dev, reg.store(), &EMPTY, &state);
    // no current weather, 3 days
    let request = json!({"payload": [9, 0, 1, 0, 1, 2, 3, 0x12, 3, 0x13, 0]});
    let request = msg("manuSpecificTuya", "commandTuyaWeatherRequest", request);
    #[rustfmt::skip]
    let payload = vec![0x11, 0, 0x12, 3, 0x13, 0,
        1, 0, 5, 0, 0, 0, 0,
        2, 0, 0, 0, 0, 0, 0,
        3, 0, 0, 0,
        0];
    assert_eq!(reg.respond(&def, &request, &meta), [sync(payload)]);
}

/// `tuyaWeatherForecast({replyFormat: "requestSequence"})` (07P4, hc 26.139.0): a reply starts
/// with the first two bytes of the device's request, without the trailing 0, and a set sends
/// nothing before the device has asked once.
#[test]
fn tuya_weather_forecast_request_sequence() {
    use protocol::zcl::specific::manu_specific_tuya::TuyaWeatherSync;
    let reg = registry();
    let dev = tuya_device("TS0601", "_TZE284_0or4eirj");
    let def = reg.find_device(&dev).expect("07P4");
    let sync = |payload: Vec<u8>| {
        Action::Optional(Box::new(Action::Zcl(ZclAction::cluster_command(
            &TuyaWeatherSync { payload },
        ))))
    };
    let set = |reg: &Registry| {
        set_with(
            reg,
            &def,
            &dev,
            json!({}),
            json!({"humidity_0": 40}),
            "humidity_0",
        )
        .unwrap()
    };
    let r = set(&reg);
    assert_eq!(Json::Object(r.state), json!({"humidity_0": 40}));
    assert!(r.actions.is_empty());

    let shared = Arc::new(dev.test_copy());
    let state = data(json!({"temperature_0": 21, "condition_0": "sunny"}));
    let meta = Meta::new(&def, &shared, reg.store(), &EMPTY, &state);
    let request = json!({"payload": [0x0b, 0, 0x11, 1, 0x12, 1, 0x13, 1]});
    let request = msg("manuSpecificTuya", "commandTuyaWeatherRequest", request);
    #[rustfmt::skip]
    let payload = vec![0x0b, 0, 0x12, 1, 0x13, 1,
        1, 0, 21, 0, 0,
        2, 0, 0, 0, 0,
        3, 120, 0];
    assert_eq!(reg.respond(&def, &request, &meta), [sync(payload)]);
    // the prefix is kept for a set: the current weather and 3 days
    #[rustfmt::skip]
    let payload = vec![0x0b, 0, 0x12, 3, 0x13, 1,
        1, 0, 0, 0, 0, 0, 0, 0, 0,
        2, 0, 40, 0, 0, 0, 0, 0, 0,
        3, 0, 0, 0, 0];
    assert_eq!(set(&reg).actions, [sync(payload)]);
}

/// herdsman `tuya.configureMagicPacket`: the genBasic read in `utils.ignoreUnsupportedAttribute`,
/// which ignores only `UNSUPPORTED_ATTRIBUTE` and `UNREPORTABLE_ATTRIBUTE` (a timeout fails
/// configure); `tuyaBase`'s configure has it, as do the scripts.
#[test]
fn the_magic_packet_ignores_only_unsupported_attributes() {
    let magic = crate::tuya::configure_magic_packet();
    let Action::OnStatus { actions, on_status } = &magic else {
        panic!("{magic:?}");
    };
    let statuses: Vec<(u8, usize)> = on_status.iter().map(|(s, a)| (*s, a.len())).collect();
    assert_eq!(statuses, [(0x86, 0), (0x8c, 0)]);
    let read = ZclAction::read(
        "genBasic",
        [
            "manufacturerName",
            "zclVersion",
            "appVersion",
            "modelId",
            "powerSource",
            "65534",
        ],
    );
    assert_eq!(actions, &[Action::Zcl(read)]);
    let reg = registry();
    let def = reg.find(Some("TS011F"), Some("_TZ3000_2iiimqs9")).unwrap();
    assert!(def.configure.contains(&magic), "{:?}", def.configure);
}
