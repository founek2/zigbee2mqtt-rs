//! Definitions ported from ZHA's quirks (zha-quirks 2.6.0) for devices zigbee2mqtt doesn't have.
//! Expected values from the quirks and zigpy: the battery percentage of a `MIN_VOLTS` / `MAX_VOLTS`
//! power configuration cluster (`((volts - min) / (max - min)) * 200`, in half percents), IAS zone
//! status bits (`alarm_1` 0x0001, tamper 0x0004, test 0x0100), the attributes of custom clusters.

use serde_json::json;

use super::*;

fn zone(endpoint: u8, tsn: u8, zonestatus: u16) -> ZclMessage {
    cmd(
        "ssIasZone",
        "commandStatusChangeNotification",
        endpoint,
        tsn,
        json!({"zonestatus": zonestatus, "extendedstatus": 0}),
    )
}

/// `{"state_l2": "ON"}`: the cluster and endpoint of the command sent.
fn on_at(reg: &Registry, def: &Definition, dev: &DeviceRecord) -> (String, Option<u8>) {
    let (actions, state) = set_routed(reg, def, dev, None, "state_l2", json!("ON")).unwrap();
    assert_eq!(state, data(json!({"state_l2": "ON"})));
    let Action::Zcl(ZclAction::Command(c)) = &actions[0] else {
        panic!("not a command: {actions:?}")
    };
    (c.cluster.clone(), c.endpoint)
}

fn battery_voltage(decivolts: u8) -> ZclMessage {
    cmd(
        "genPowerCfg",
        "attributeReport",
        1,
        1,
        json!({"batteryVoltage": decivolts}),
    )
}

/// isw_zdl1_wp11g.py: `BoschWP11GPowerConfiguration`, 3.0 to 6.0 V; 4.5 V is 100 half percents.
#[test]
fn bosch_isw_zdl1_wp11g_battery_from_3_to_6_volts() {
    let reg = registry();
    let dev = device("ISW-ZDL1-WP11G");
    let def = def_of(&reg, &dev, "ISW-ZDL1-WP11G");
    let battery = |v| convert(&reg, &def, &dev, battery_voltage(v))["battery"].clone();
    assert_eq!(battery(45), json!(50));
    assert_eq!(battery(60), json!(100));
    assert_eq!(battery(30), json!(0));
    let motion = convert(&reg, &def, &dev, zone(5, 2, 0x0001));
    assert_eq!(motion["occupancy"], json!(true));
}

/// sercomm/__init__.py: `SercommPowerConfiguration`, 2.1 to 3.2 V; the flood sensor's IAS zone.
#[test]
fn sercomm_sz_wtd02n_water_leak_and_battery() {
    let reg = registry();
    let dev = device("SZ-WTD02N_SF");
    let def = def_of(&reg, &dev, "SZ-WTD02N");
    let battery = |v| convert(&reg, &def, &dev, battery_voltage(v))["battery"].clone();
    assert_eq!(battery(32), json!(100));
    assert_eq!(battery(21), json!(0));
    let leak = convert(&reg, &def, &dev, zone(1, 2, 0x0005));
    assert_eq!(
        (&leak["water_leak"], &leak["tamper"]),
        (&json!(true), &json!(true))
    );
}

/// smoke_alarm_us.py: smoke is endpoint 35's zone (with the tamper and test bits), carbon
/// monoxide endpoint 46's; neither sets the other.
#[test]
fn develco_scazb_141_smoke_and_carbon_monoxide_by_endpoint() {
    let reg = registry();
    let dev = tuya_device("SCAZB-141", "frient A/S");
    let def = def_of(&reg, &dev, "SCAZB-141");
    let smoke = convert(&reg, &def, &dev, zone(35, 1, 0x0105));
    assert_eq!(
        (&smoke["smoke"], &smoke["tamper"], &smoke["test"]),
        (&json!(true), &json!(true), &json!(true))
    );
    assert!(smoke.get("carbon_monoxide").is_none(), "{smoke}");
    let co = convert(&reg, &def, &dev, zone(46, 2, 0x0001));
    assert_eq!(co, json!({"carbon_monoxide": true}));
}

/// pst03a.py: motion is endpoint 1's zone, the door / window contact endpoint 2's (an alarm is
/// open); temperature and illuminance arrive on endpoint 1.
#[test]
fn philio_pst03a_motion_contact_temperature_illuminance() {
    let reg = registry();
    let dev = device("PST03A-v2.2.5");
    let def = def_of(&reg, &dev, "PST03A");
    let motion = convert(&reg, &def, &dev, zone(1, 1, 0x0001));
    assert_eq!(motion["occupancy"], json!(true));
    assert!(motion.get("contact").is_none(), "{motion}");
    let open = convert(&reg, &def, &dev, zone(2, 2, 0x0001));
    assert_eq!(open, json!({"contact": false}));
    let closed = convert(&reg, &def, &dev, zone(2, 3, 0x0000));
    assert_eq!(closed, json!({"contact": true}));
    let temperature = msg(
        "msTemperatureMeasurement",
        "attributeReport",
        json!({"measuredValue": 2150}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, temperature),
        json!({"temperature": 21.5})
    );
    // 10 ^ ((value - 1) / 10000) lux, as zigpy's IlluminanceMeasurement
    let illuminance = msg(
        "msIlluminanceMeasurement",
        "attributeReport",
        json!({"measuredValue": 20001}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, illuminance)["illuminance"],
        json!(100)
    );
}

/// bega/light.py: `switchable_white` is genLevelCtrl 0x4001, a boolean with BEGA's manufacturer
/// code 0x1105; ZHA's select: 0 warm white, 1 cool white.
#[test]
fn bega_switchable_white() {
    let reg = registry();
    let dev = tuya_device("Smart Dimmable Light Boost", "BEGA Gantenbrink-Leuchten KG");
    let def = def_of(&reg, &dev, "Smart Dimmable Light");
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"switchable_white": "cool_white"}),
        "switchable_white",
    )
    .unwrap();
    let (cluster, (attribute, _, value), manufacturer) = write_of(&r.actions[0]);
    assert_eq!(
        (cluster, attribute.as_str(), value, manufacturer),
        ("genLevelCtrl", "16385", &json!(1), Some(0x1105))
    );
    assert_eq!(
        Json::Object(r.state),
        json!({"switchable_white": "cool_white"})
    );
    let report = msg("genLevelCtrl", "attributeReport", json!({"16385": 0}));
    assert_eq!(
        convert(&reg, &def, &dev, report)["switchable_white"],
        json!("warm_white")
    );
}

/// sinope/switch.py (`SinopeTechnologiesMultiController`): a relay, an input and a temperature on
/// each of endpoints 1 and 2.
#[test]
fn sinope_mc3100zb_relays_inputs_and_temperatures() {
    let reg = registry();
    let dev = with_endpoints(
        device("MC3100ZB"),
        &[
            (1, &[0x0006, 0x000f, 0x0402], &[]),
            (2, &[0x0006, 0x000f, 0x0402], &[]),
        ],
    );
    let def = def_of(&reg, &dev, "MC3100ZB");
    let temperature = cmd(
        "msTemperatureMeasurement",
        "attributeReport",
        2,
        1,
        json!({"measuredValue": -150}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, temperature),
        json!({"temperature_l2": -1.5})
    );
    let input = cmd(
        "genBinaryInput",
        "attributeReport",
        2,
        2,
        json!({"presentValue": 1}),
    );
    assert_eq!(convert(&reg, &def, &dev, input), json!({"input_l2": "ON"}));
    assert_eq!(on_at(&reg, &def, &dev), ("genOnOff".into(), Some(2)));
}

/// envilar_555853.py: the channels are endpoints 1 and 2.
#[test]
fn envilar_555853_two_channels() {
    let reg = registry();
    let dev = with_endpoints(
        tuya_device("555853", "ENVILAR"),
        &[(1, &[0x0006, 0x0008], &[]), (2, &[0x0006, 0x0008], &[])],
    );
    let def = def_of(&reg, &dev, "555853");
    assert_eq!(on_at(&reg, &def, &dev), ("genOnOff".into(), Some(2)));
}

/// wirelessswitch.py: three buttons on endpoints 1 to 3; the modelID matches padded with NULs
/// too (Legrand's firmware pads it), as herdsman's lookup cuts and trims it.
#[test]
fn legrand_nlwo_three_buttons() {
    let reg = registry();
    let padded = device(" NLWO - Triple remote switch\u{0}\u{0}\u{0}\u{0}\u{0}");
    let def = def_of(&reg, &padded, "NLWO");
    let on = |endpoint| {
        let m = cmd("genOnOff", "commandOn", endpoint, endpoint, json!({}));
        convert(&reg, &def, &padded, m)["action"].clone()
    };
    assert_eq!(
        [on(1), on(2), on(3)],
        [json!("on_left"), json!("on_center"), json!("on_right")]
    );
}

/// leviton/dimmer.py: `NoReplyMixin` on every level command, zigbee2mqtt's
/// `disableDefaultResponse`; the LU107 gets the definition too.
#[test]
fn leviton_zk700_d0w_asks_for_no_default_response() {
    let reg = registry();
    for (model_id, model) in [("ZK700-D0W", "ZK700-D0W"), ("LU107", "LU107")] {
        let dev = device(model_id);
        let def = def_of(&reg, &dev, model);
        assert!(def.flags_for(&dev).disable_default_response, "{model_id}");
    }
}

/// The definitions whose IDs come from ZHA's quirks of lights zigbee2mqtt has.
#[test]
fn zha_light_ids_match_their_definitions() {
    let reg = registry();
    for (model_id, manufacturer, model) in [
        ("929003528702", "Signify Netherlands B.V.", "929003528702"),
        ("Smart+ AC05347", "OSRAM", "AC05347"),
        ("3RCB1106Z", "Third Reality, Inc", "3RCB01057Z"),
    ] {
        def_of(&reg, &tuya_device(model_id, manufacturer), model);
    }
}

/// bega/light.py and envilar_555853.py apply to their maker only: the same model IDs of another
/// manufacturer get no definition (one is generated from the clusters).
#[test]
fn bega_and_envilar_match_their_manufacturer_only() {
    let reg = registry();
    for model_id in [
        "Smart Dimmable Light",
        "Smart Dimmable Light Boost",
        "555853",
    ] {
        let other = tuya_device(model_id, "_TZ3000_abcdefgh");
        assert!(reg.find_device(&other).is_none(), "{model_id}");
        assert!(reg.find_device(&device(model_id)).is_none(), "{model_id}");
    }
    def_of(
        &reg,
        &tuya_device("Smart Dimmable Light", "BEGA Gantenbrink-Leuchten KG"),
        "Smart Dimmable Light",
    );
}
