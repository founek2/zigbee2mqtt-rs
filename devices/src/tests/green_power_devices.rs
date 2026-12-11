//! The vendor definitions of Green Power devices (EnOcean, Hue Tap, Legrand, LED-Trading,
//! Sunricher, the PowerTags): matched by model and address, their actions, the PowerTag's
//! reports and acknowledgement. Expected values from herdsman-converters 26.125.0's converters
//! (`fzLocal.enocean_ptm215z`, `fzLegrand.greenpower`, `fzLocal.schneider_powertag`, ..).

use serde_json::{Value as Json, json};

use super::*;
use protocol::zcl::specific::GpdFrame;

fn gp(model_id: &str, ieee: u64) -> DeviceRecord {
    DeviceRecord {
        device_type: DeviceType::GreenPower,
        ieee_addr: protocol::types::Ieee(ieee),
        nwk_addr: u16::try_from(ieee & 0xffff).unwrap(),
        ep_list: vec![242],
        interview_completed: true,
        ..device(model_id)
    }
}

/// A notification of the GPD command `command_id` with frame counter `counter`.
fn notification(command_id: u8, counter: u32, options: u32, frame: Json) -> ZclMessage {
    ZclMessage {
        endpoint: 242,
        ..msg(
            "greenPower",
            "commandNotification",
            json!({"options": options, "srcID": 0x0157_1234, "frameCounter": counter,
                "commandID": command_id, "payloadSize": 1, "commandFrame": frame,
                "gppNwkAddr": 0x4a5b}),
        )
    }
}

fn model_of(reg: &Registry, model_id: &str, ieee: u64) -> String {
    let dev = gp(model_id, ieee);
    reg.find_or_generate(&dev)
        .expect("a definition")
        .model
        .clone()
}

/// herdsman `findByDevice`: the definition whose fingerprint matches model ID and address; a
/// Green Power device no vendor claims gets the generated one.
#[test]
fn green_power_definitions_match_by_model_and_address() {
    let reg = registry();
    let cases = [
        ("GreenPower_2", 0x0000_0000_0171_2345, "PTM 215Z"),
        ("GreenPower_2", 0x0000_0000_01a4_1234, "PTM 215Z"),
        ("GreenPower_2", 0x0000_0000_0151_2345, "PTM 215ZE"),
        ("GreenPower_7", 0x0000_0000_0151_2345, "PTM 216Z"),
        ("GreenPower_2", 0x0000_0000_4271_2345, "9133"),
        (
            "GreenPower_254",
            0x0000_0000_0051_2345,
            "ZLGP14/ZLGP15/ZLGP16",
        ),
        ("GreenPower_2", 0x0000_0000_0051_2345, "ZLGP17/ZLGP18"),
        ("GreenPower_3", 0x0000_0000_0051_2345, "600087L"),
        ("GreenPower_2", 0x0000_0000_0041_2345, "8718696743133"),
        ("GreenPower_2", 0x0000_0000_01b1_2345, "SR-ZGP2801K2-DIM"),
        ("GreenPower_2", 0x0000_0000_f121_2345, "SR-ZGP2801K4-DIM"),
        ("GreenPower_2", 0x0000_0000_aaf1_2345, "SR-ZGP2801K-5C"),
        ("GreenPower_254", 0x0000_0000_e123_4567, "A9MEM1570"),
        // also A9MEM1570's address: herdsman lists EKO01825 first
        ("GreenPower_254", 0x0000_0000_e205_567e, "EKO01825"),
        // no vendor's address
        ("GreenPower_2", 0x0000_0000_0c0f_fee1, "GreenPower_2"),
    ];
    for (model_id, ieee, model) in cases {
        assert_eq!(
            model_of(&reg, model_id, ieee),
            model,
            "{model_id} {ieee:#x}"
        );
    }
}

fn actions(model_id: &str, ieee: u64, commands: &[(u8, Json)]) -> Vec<Json> {
    let reg = registry();
    let dev = gp(model_id, ieee);
    let def = reg
        .find_device(&dev)
        .unwrap_or_else(|| panic!("{model_id} {ieee:#x}"));
    (commands.iter().zip(1..))
        .map(|((id, frame), counter)| {
            let state = convert(
                &reg,
                &def,
                &dev,
                notification(*id, counter, 0, frame.clone()),
            );
            state.get("action").cloned().unwrap_or(Json::Null)
        })
        .collect()
}

#[test]
fn button_commands_are_actions() {
    let none = || json!({});
    // PTM 215Z: unknown commands are `unknown_<id>`, commissioning commands nothing
    let ptm215z = [
        (0x10, none()),
        (0x22, none()),
        (0x7f, none()),
        (0xe0, none()),
    ];
    assert_eq!(
        actions("GreenPower_2", 0x0171_2345, &ptm215z),
        [
            json!("press_1"),
            json!("press_energy_bar"),
            json!("unknown_127"),
            Json::Null
        ]
    );
    // PTM 215ZE: an unknown command is logged, no action
    let ptm215ze = [
        (0x22, none()),
        (0x00, none()),
        (0x53, none()),
        (0x7f, none()),
    ];
    assert_eq!(
        actions("GreenPower_2", 0x0151_2345, &ptm215ze),
        [
            json!("press_1"),
            json!("press_or_release_all"),
            json!("tilt"),
            Json::Null
        ]
    );
    // PTM 216Z: the buttons of an 8 bit vector press
    let ptm216z = [
        (0x69, json!({"raw": [5]})),
        (0x6a, json!({"raw": [0]})),
        (0x68, none()),
        (0x69, json!({"raw": [17]})),
    ];
    assert_eq!(
        actions("GreenPower_7", 0x0151_2345, &ptm216z),
        [
            json!("press_1_and_3"),
            json!("release"),
            json!("short_press_2_of_2"),
            Json::Null
        ]
    );
    let legrand = [(0x10, none()), (0x13, none()), (0x30, none())];
    assert_eq!(
        actions("GreenPower_254", 0x0051_2345, &legrand),
        [json!("home_arrival"), json!("daytime_night"), Json::Null]
    );
    let hue_tap = [(0x22, none()), (0x64, none())];
    assert_eq!(
        actions("GreenPower_2", 0x0041_2345, &hue_tap),
        [json!("press_1"), json!("press_1_and_2")]
    );
    let k2 = [(0x21, none()), (0x34, none()), (0x37, none())];
    assert_eq!(
        actions("GreenPower_2", 0x0101_2345, &k2),
        [json!("press_on"), json!("release"), Json::Null]
    );
    let k4 = [(0x37, none()), (0x34, none())];
    assert_eq!(
        actions("GreenPower_2", 0x5d51_2345, &k4),
        [json!("press_high"), json!("release")]
    );
    // getFromLookup: an unknown command throws (no state)
    let k5c = [(0x64, none()), (0x40, none()), (0x10, none())];
    assert_eq!(
        actions("GreenPower_2", 0xaaf1_2345, &k5c),
        [json!("ww_inc_cw_dec"), json!("rgb_release"), Json::Null]
    );
    let led_trading = [(0x1e, none()), (0x13, none())];
    assert_eq!(
        actions("GreenPower_2", 0x4271_2345, &led_trading),
        [json!("hold_4"), json!("press_1")]
    );
}

#[test]
fn repeated_frames_are_dropped() {
    let reg = registry();
    let dev = gp("GreenPower_2", 0x0041_2345);
    let def = reg.find_device(&dev).unwrap();
    let press = || notification(0x22, 7, 0, json!({}));
    assert_eq!(
        convert(&reg, &def, &dev, press()),
        json!({"action": "press_1"})
    );
    assert_eq!(convert(&reg, &def, &dev, press()), json!({}));
    // another command with the same frame counter is new
    let other = notification(0x10, 7, 0, json!({}));
    assert_eq!(
        convert(&reg, &def, &dev, other),
        json!({"action": "press_2"})
    );
}

fn report(cluster: u16, attributes: Json) -> Json {
    json!({"manufacturerCode": 0x105e, "clusterID": cluster, "attributes": attributes})
}

#[test]
fn powertag_reports_are_scaled_by_their_divisors() {
    let reg = registry();
    let dev = gp("GreenPower_254", 0xe123_4567);
    let def = reg.find_device(&dev).unwrap();
    let electrical = report(
        0x0b04,
        json!({"rmsVoltage": 2301, "rmsVoltagePhB": 2297, "19200": 3990, "acVoltageDivisor": 10,
            "rmsCurrent": 1520, "acCurrentDivisor": 1000, "totalActivePower": 2, "activePower": 1,
            "totalApparentPower": 3, "powerDivisor": 1000, "acFrequency": 5001,
            "acFrequencyDivisor": 100}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, notification(0xa1, 1, 0, electrical)),
        json!({"voltage_phase_a": 230.1, "voltage_phase_b": 229.7, "voltage_phase_ab": 399,
            "current_phase_a": 1.52, "power": 2, "power_phase_a": 1, "power_apparent": 3,
            "ac_frequency": 50.01})
    );
    let metering = report(
        0x0702,
        json!({"currentSummDelivered": 123_456, "16652": 1000, "divisor": 1000, "powerFactor": 98}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, notification(0xa1, 2, 0, metering)),
        // herdsman rounds `energy` to 2 decimals (calibrateAndPrecisionRoundOptionsDefaultPrecision)
        json!({"energy": 123.46, "energy_phase_a": 1, "power_factor": 98})
    );
    // a report without its divisor: `value / undefined` is NaN, published as null
    let undivided = report(0x0b04, json!({"rmsCurrent": 5}));
    assert_eq!(
        convert(&reg, &def, &dev, notification(0xa1, 3, 0, undivided)),
        json!({"current_phase_a": null})
    );
    // 0xa0 isn't handled
    let a0 = json!({"clusterID": 0x0b04, "attributes": {"rmsVoltage": 2301}});
    assert_eq!(
        convert(&reg, &def, &dev, notification(0xa0, 4, 0, a0)),
        json!({})
    );
}

#[test]
fn powertag_asking_for_an_answer_is_acknowledged_once() {
    let reg = registry();
    let dev = Arc::new(gp("GreenPower_254", 0xe123_4567));
    let def = reg.find_device(&dev).unwrap();
    let meta = Meta::new(&def, &dev, reg.store(), &EMPTY, &EMPTY);
    let frame = || report(0x0702, json!({"powerFactor": 98}));
    let ack = Action::GreenPowerResponse {
        temp_master: 0x4a5b,
        source_id: 0x0157_1234,
        frame: GpdFrame::Other {
            command_id: 0xfe,
            buffer: vec![0],
        },
    };
    let rx_after_tx = 1 << 11;
    let asking = notification(0xa1, 9, rx_after_tx, frame());
    reg.convert_from_zigbee(&def, &asking, &meta);
    assert_eq!(reg.respond(&def, &asking, &meta), [ack]);
    // the repeat of the frame through another proxy isn't answered again
    reg.convert_from_zigbee(&def, &asking, &meta);
    assert_eq!(reg.respond(&def, &asking, &meta), []);
    // nor a frame that doesn't ask
    let quiet = notification(0xa1, 10, 0, frame());
    reg.convert_from_zigbee(&def, &quiet, &meta);
    assert_eq!(reg.respond(&def, &quiet, &meta), []);
}
