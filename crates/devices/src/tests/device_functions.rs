//! Definitions whose exposes or endpoint names depend on the device (herdsman
//! `exposes: (device, options) => [..]`, `endpoint: (device) => ({..})`), evaluated for zigbee2mqtt's
//! dummy device too, and configure steps that depend on the device.

use serde_json::json;

use super::*;
use crate::DeviceField;
use crate::action::DeviceCondition;

/// The definition of this zigbee2mqtt model.
fn model(reg: &Registry, model: &str) -> Arc<Definition> {
    let i = reg
        .index()
        .iter()
        .position(|e| &*e.model == model)
        .expect("model");
    reg.definition(i).expect("definition")
}

fn expose_names(def: &Definition, dev: Option<&DeviceRecord>) -> Vec<String> {
    let list = serde_json::to_value(def.exposes_for(dev)).unwrap();
    names(&list).into_iter().map(String::from).collect()
}

fn has(def: &Definition, dev: Option<&DeviceRecord>, name: &str) -> bool {
    expose_names(def, dev).iter().any(|n| n == name)
}

#[test]
fn exposes_depend_on_the_manufacturer() {
    // tuya.ts 1-ZB-WSD: humidity only for _TZE21C_i2ij4rb3, not for the dummy device
    // (`device?.manufacturerName === ..`)
    let reg = registry();
    let humid = tuya_device("TS0001", "_TZE21C_i2ij4rb3");
    let def = def_of(&reg, &humid, "1-ZB-WSD");
    assert!(has(&def, Some(&humid), "humidity"));
    assert!(has(&def, Some(&humid), "humidity_calibration"));
    let plain = tuya_device("TS0001", "_TZE21C_dohbhb5k");
    assert!(!has(&def, Some(&plain), "humidity"));
    assert!(!has(&def, None, "humidity"));
    // the exposes shared by both keep their place
    let names = expose_names(&def, Some(&plain));
    assert_eq!(
        names[..3],
        ["switch", "temperature", "temperature_calibration"]
    );
}

#[test]
fn exposes_depend_on_the_model_and_the_dummy_device() {
    // hobeian.ts CS-201Z: `!isDummyDevice(device) && device.modelID !== "AY-302Z"` adds humidity
    let reg = registry();
    let dev = device("ZG-303Z");
    let def = def_of(&reg, &dev, "CS-201Z");
    assert_eq!(
        expose_names(&def, Some(&dev))[..4],
        ["dry", "temperature", "humidity", "soil_moisture"]
    );
    assert!(!has(&def, Some(&device("AY-302Z")), "humidity"));
    assert!(!has(&def, None, "humidity"));
}

#[test]
fn exposes_depend_on_the_application_version() {
    // tuya.ts TS0601_3_phase_clamp_meter: `device.applicationVersion >= 132`
    let reg = registry();
    let mut dev = tuya_device("TS0601", "_TZE200_nslr42tt");
    let def = def_of(&reg, &dev, "TS0601_3_phase_clamp_meter");
    assert!(!has(&def, Some(&dev), "ac_frequency_high_precision"));
    assert!(!has(&def, None, "ac_frequency_high_precision"));
    dev.app_version = Some(132);
    assert!(has(&def, Some(&dev), "ac_frequency_high_precision"));
    dev.app_version = Some(131);
    assert!(!has(&def, Some(&dev), "ac_frequency_high_precision"));
}

#[test]
fn an_exposes_function_sees_the_device_and_its_options() {
    let script = r#"
device(#{
    zigbee_model: ["FN1"],
    model: "FN1",
    vendor: "Acme",
    description: "exposes function",
    exposes: |device, options| {
        if is_dummy_device(device) {
            return [e::battery()];
        }
        let exposes = [e::temperature()];
        if device.get_endpoint(2) != () && options.humidity == true {
            exposes += [e::humidity()];
        }
        exposes
    },
});
"#;
    let dir = scripts_dir("exposes-fn", &[("acme/fn1.rhai", script)]);
    let reg = Registry::load_dir(&dir).unwrap();
    let dev = with_endpoints(device("FN1"), &[(1, &[], &[]), (2, &[], &[])]);
    let def = reg.find_device(&dev).unwrap();
    let names = |dev: Option<&DeviceRecord>, options: Json| {
        let list = serde_json::to_value(def.exposes_for_with(dev, &data(options))).unwrap();
        names(&list)
            .into_iter()
            .map(String::from)
            .collect::<Vec<_>>()
    };
    assert_eq!(names(None, json!({})), ["battery"]);
    assert_eq!(names(Some(&dev), json!({})), ["temperature"]);
    assert_eq!(
        names(Some(&dev), json!({"humidity": true})),
        ["temperature", "humidity"]
    );
    let one = with_endpoints(device("FN1"), &[(1, &[], &[])]);
    assert_eq!(
        names(Some(&one), json!({"humidity": true})),
        ["temperature"]
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_failing_exposes_function_exposes_nothing() {
    // herdsman processExtensions: the error is logged, the other exposes stay
    let script = r#"
device(#{
    zigbee_model: ["FN2"],
    model: "FN2",
    vendor: "Acme",
    description: "failing exposes function",
    exposes: |device, options| { throw "no exposes" },
    extend: [battery()],
});
"#;
    let dir = scripts_dir("exposes-fn-fails", &[("acme/fn2.rhai", script)]);
    let reg = Registry::load_dir(&dir).unwrap();
    let dev = device("FN2");
    let def = reg.find_device(&dev).unwrap();
    assert_eq!(expose_names(&def, Some(&dev)), ["battery"]);
    assert_eq!(expose_names(&def, None), ["battery"]);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn endpoint_names_depend_on_the_endpoints() {
    let reg = registry();
    // gledopto.ts GL-S-003Z: `device.getEndpoint(12) ? 12 : 11`
    let old = with_endpoints(device("GL-S-003Z"), &[(11, &[6], &[])]);
    let def = def_of(&reg, &old, "GL-S-003Z");
    assert_eq!(def.endpoints.id_of(Some(&old), "default"), Some(11));
    let new = with_endpoints(device("GL-S-003Z"), &[(11, &[6], &[]), (12, &[6], &[])]);
    assert_eq!(def.endpoints.id_of(Some(&new), "default"), Some(12));

    // moes.ts ZK-EU-2U: l2 is endpoint 2, else 7
    let two = with_endpoints(device("TS0112"), &[(1, &[6], &[]), (2, &[6], &[])]);
    let def = def_of(&reg, &two, "ZK-EU-2U");
    assert_eq!(def.endpoints.id_of(Some(&two), "l2"), Some(2));
    assert_eq!(def.endpoints.name_of(Some(&two), 1).as_deref(), Some("l1"));
    let seven = with_endpoints(device("TS0112"), &[(1, &[6], &[]), (7, &[6], &[])]);
    assert_eq!(def.endpoints.id_of(Some(&seven), "l2"), Some(7));

    // seastar_intelligence.ts 020B0B: the first endpoint with genOnOff, else 1
    let dev = with_endpoints(device("020B0B"), &[(1, &[0], &[]), (3, &[0, 6], &[])]);
    let def = def_of(&reg, &dev, "020B0B");
    assert_eq!(def.endpoints.id_of(Some(&dev), "default"), Some(3));
    let none = with_endpoints(device("020B0B"), &[(2, &[0], &[])]);
    assert_eq!(def.endpoints.id_of(Some(&none), "default"), Some(1));
    // without a device (herdsman never calls it with the dummy device) no names
    assert_eq!(def.endpoints.names(None), Vec::<String>::new());
}

#[test]
fn endpoint_names_of_a_fingerprinted_device() {
    // gledopto.ts GL-C-007-2ID: white is 10 with endpoints 10, 11, 13, 12 with 11, 12, 13, else 15
    let reg = registry();
    let base = || DeviceRecord {
        manuf_name: Some("GLEDOPTO".into()),
        ..device("GL-C-007")
    };
    let dev = with_endpoints(base(), &[(11, &[6], &[]), (13, &[], &[]), (15, &[6], &[])]);
    let def = model(&reg, "GL-C-007-2ID");
    assert_eq!(def.endpoints.id_of(Some(&dev), "white"), Some(15));
    assert_eq!(def.endpoints.id_of(Some(&dev), "rgb"), Some(11));
    let dev = with_endpoints(base(), &[(10, &[6], &[]), (11, &[6], &[]), (13, &[], &[])]);
    assert_eq!(def.endpoints.id_of(Some(&dev), "white"), Some(10));
    let dev = with_endpoints(base(), &[(11, &[6], &[]), (12, &[6], &[]), (13, &[], &[])]);
    assert_eq!(def.endpoints.id_of(Some(&dev), "white"), Some(12));
}

#[test]
fn configure_sets_an_unknown_power_source() {
    // dawon_dns.ts PM-B540-ZB: `if (device.powerSource === "Unknown") { device.powerSource = ..; device.save(); }`
    let reg = registry();
    let def = model(&reg, "PM-B540-ZB");
    let set = flat_configure(&def).into_iter().find_map(|a| match a {
        Action::SetDeviceField {
            field: DeviceField::PowerSource,
            value,
            only_if,
        } => Some((value, only_if)),
        _ => None,
    });
    assert_eq!(
        set,
        Some((json!("Mains (single phase)"), Some(json!("Unknown"))))
    );
}

#[test]
fn configure_branches_on_the_firmware() {
    // vesternet.ts VES-ZB-SWI-015: `if (device && sw === "2.9.2_r3") {..} else if (device && sw === "2.5.3_r2") {..}`
    let reg = registry();
    let def = model(&reg, "VES-ZB-SWI-015");
    let firmware = |c: &DeviceCondition| c.sw_build_ids.clone();
    let Some(Action::IfDevice {
        condition,
        actions,
        otherwise,
    }) = def
        .configure
        .iter()
        .find(|a| matches!(a, Action::IfDevice { .. }))
    else {
        panic!("no firmware branch: {:?}", def.configure);
    };
    assert_eq!(firmware(condition), ["2.9.2_r3"]);
    assert!(!actions.is_empty());
    let [
        Action::IfDevice {
            condition,
            actions,
            otherwise,
        },
    ] = otherwise.as_slice()
    else {
        panic!("no else if: {otherwise:?}");
    };
    assert_eq!(firmware(condition), ["2.5.3_r2"]);
    assert!(!actions.is_empty());
    assert!(otherwise.is_empty());
}

/// SA-T2 (hc 26.139.0): indicator_mode only for the revision with seMetering on endpoint 1, and
/// for the dummy device.
#[test]
fn sa_t2_indicator_mode_by_revision() {
    let reg = registry();
    let plain = with_endpoints(
        tuya_device("TS011F", "_TZ3210_z1kba38n"),
        &[(1, &[0, 6], &[]), (2, &[6], &[])],
    );
    let def = def_of(&reg, &plain, "SA-T2");
    assert!(!has(&def, Some(&plain), "indicator_mode"));
    let metering = with_endpoints(
        tuya_device("TS011F", "_TZ3210_z1kba38n"),
        &[(1, &[0, 6, 0x0702], &[]), (2, &[6], &[])],
    );
    assert!(has(&def, Some(&metering), "indicator_mode"));
    // only endpoint 1 counts
    let other = with_endpoints(
        tuya_device("TS011F", "_TZ3210_z1kba38n"),
        &[(1, &[0, 6], &[]), (2, &[6, 0x0702], &[])],
    );
    assert!(!has(&def, Some(&other), "indicator_mode"));
    assert!(has(&def, None, "indicator_mode"));
}

/// `on_event` with a closure (herdsman's `onEvent(event)`): it gets the event's name and the
/// device's converter context, may use the store, and returns the steps to run; fixed actions
/// of a hook run first. A failing closure gives no steps.
#[test]
fn on_event_closures_return_their_steps() {
    let script = r#"
device(#{
    zigbee_model: ["EV1"],
    model: "EV1",
    vendor: "Acme",
    description: "on_event closure",
    on_event: [
        #{ events: ["start", "deviceAnnounce"], actions: |event, meta| {
            if event == "start" {
                store_put("acme", "last", meta.device.network_address);
                return ();
            }
            zcl::read("genBasic", [store_get("acme", "last")])
        } },
        #{ events: ["deviceInterview"], actions: [zcl::read("genBasic", ["swBuildId"])] },
        #{ events: ["deviceInterview"], actions: |event, meta| [zcl::read("genBasic", [event])] },
        #{ events: ["deviceJoined"], actions: |event, meta| { throw "no" } },
    ],
});
"#;
    let dir = scripts_dir("on-event-fn", &[("acme/ev1.rhai", script)]);
    let reg = Registry::load_dir(&dir).unwrap();
    let mut dev = device("EV1");
    dev.nwk_addr = 0x1234;
    let def = reg.find_device(&dev).unwrap();
    let dev = Arc::new(dev);
    let meta = Meta::new(&def, &dev, reg.store(), &EMPTY, &EMPTY);
    let read = |attr: &str| Action::Zcl(ZclAction::read("genBasic", [attr]));

    assert_eq!(reg.event_actions(&def, DeviceEvent::Start, &meta), []);
    // the address stored at start, as an attribute ID
    assert_eq!(
        reg.event_actions(&def, DeviceEvent::Announce, &meta),
        [read("4660")]
    );
    assert_eq!(
        reg.event_actions(&def, DeviceEvent::InterviewSuccessful, &meta),
        [read("swBuildId"), read("deviceInterview:successful")]
    );
    assert_eq!(reg.event_actions(&def, DeviceEvent::Joined, &meta), []);
    let _ = std::fs::remove_dir_all(dir);
}

/// busch_jaeger.ts 6735/6736/6737: the relay light only with endpoint 18 (and for the dummy
/// device); configure binds genLevelCtrl of rows 2..4 that exist, of row 1 only without the relay.
#[test]
fn busch_jaeger_rows_and_relay() {
    fn bound(actions: &[Action], dev: &DeviceRecord, out: &mut Vec<u8>) {
        for a in actions {
            match a {
                Action::IfDevice {
                    condition,
                    actions,
                    otherwise,
                } => {
                    let branch = if condition.matches(dev) {
                        actions
                    } else {
                        otherwise
                    };
                    bound(branch, dev, out);
                }
                Action::Zcl(ZclAction::Bind {
                    endpoint: Some(ep),
                    cluster,
                    ..
                }) if cluster == "genLevelCtrl" => out.push(*ep),
                _ => {}
            }
        }
    }
    let reg = registry();
    let def = model(&reg, "6735/6736/6737");
    let rows = |ids: &[u8]| {
        let eps: Vec<(u8, &[u16], &[u16])> = ids.iter().map(|id| (*id, &[][..], &[][..])).collect();
        with_endpoints(device("RM01"), &eps)
    };
    let properties = |dev: Option<&DeviceRecord>| -> Vec<String> {
        (def.exposes_for(dev).iter())
            .map(|e| e.property.clone().unwrap_or_else(|| e.kind.clone()))
            .collect()
    };
    let configure = |dev: &DeviceRecord| {
        let mut out = vec![];
        bound(&def.configure, dev, &mut out);
        out
    };

    let switch = rows(&[10, 11, 12, 13]);
    assert_eq!(configure(&switch), [10, 11, 12, 13]);
    assert_eq!(properties(Some(&switch)), ["action"]);
    let relay = rows(&[10, 11, 18]);
    assert_eq!(configure(&relay), [11]);
    assert_eq!(properties(Some(&relay)), ["light", "action"]);
    assert_eq!(properties(None), ["light", "action"]);
}

/// herdsman's `read` message (a device reads attributes of the coordinator) reaches a converter
/// of that type, with the attribute names; a toZigbee converter without `key` takes every key
/// (zigbee2mqtt `publish.ts`: `!c.key || c.key.includes(key)`) that no converter before it takes.
#[test]
fn read_messages_and_converters_without_key() {
    let script = r#"
device(#{
    zigbee_model: ["RD1"], model: "RD1", vendor: "Acme", description: "Test",
    from_zigbee: [#{ cluster: "genTime", types: ["read"],
        convert: |msg, meta| #{ local_time_read: "localTime" in msg.data, type: msg.type } }],
    to_zigbee: [
        #{ key: ["a"], convert_set: |key, value, meta| #{ state: #{ a: value } } },
        #{ convert_set: |key, value, meta| #{ state: #{ any: key } } },
    ],
    exposes: [],
});
"#;
    let dir = scripts_dir("read-any-key", &[("acme/rd1.rhai", script)]);
    let reg = Registry::load_dir(&dir).unwrap();
    let dev = device("RD1");
    let def = reg.find_device(&dev).unwrap();
    let read = msg("genTime", "read", json!({"localTime": null}));
    assert_eq!(
        convert(&reg, &def, &dev, read),
        json!({"local_time_read": true, "type": "read"})
    );
    // after herdsman's generic converters (`read`, `write`, the scenes, ..), which come first
    let own = def.to_zigbee.len() - 2;
    assert_eq!(reg.find_converter(&def, "a"), Some(own));
    assert_eq!(reg.find_converter(&def, "b"), Some(own + 1));
    assert_eq!(reg.find_converter(&def, "read"), Some(6));
    let set = set_with(&reg, &def, &dev, json!({}), json!({"b": 1}), "b").unwrap();
    assert_eq!(Json::Object(set.state), json!({"any": "b"}));
    let _ = std::fs::remove_dir_all(dir);
}

/// herdsman `utils.getOptions(meta.mapped, entity)`: the definition's `meta.timeout` (T000R_ZG:
/// 30 s) goes with the requests of the converters that call it (the generic `write`), not with
/// the others (`tz.thermostat_occupied_heating_setpoint`); a `write`'s own options win.
#[test]
fn the_definition_timeout_goes_with_its_requests() {
    let reg = registry();
    let dev = device("T000R_ZG");
    let def = model(&reg, "T000R_ZG");
    let timeout = |message: Json, key: &str| {
        let set = set_with(&reg, &def, &dev, json!({}), message, key).unwrap();
        match set.actions.as_slice() {
            [Action::WithOptions { options, .. }] => options.timeout_ms,
            [Action::Zcl(_)] => None,
            other => panic!("{other:?}"),
        }
    };
    let write = |options: Json| json!({"write": {"cluster": "hvacThermostat", "payload": {"occupiedHeatingSetpoint": 2100}, "options": options}});
    assert_eq!(timeout(write(json!(null)), "write"), Some(30_000));
    assert_eq!(
        timeout(write(json!({"timeout": 5000})), "write"),
        Some(5_000)
    );
    let setpoint = json!({"occupied_heating_setpoint": 21});
    assert_eq!(timeout(setpoint, "occupied_heating_setpoint"), None);
}
