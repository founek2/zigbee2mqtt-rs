//! `philips.m.light` (9290012573A). Expected frames and states from herdsman-converters 26.125.0
//! run against a recording endpoint.

use serde_json::{Value as Json, json};

use super::*;

const PHILIPS2: u16 = 0xfc03;

fn hue_device(philips2: bool) -> DeviceRecord {
    let mut dev = device("LCT015");
    dev.ep_list = vec![11];
    let ep = dev.endpoint_mut(11);
    ep.in_cluster_list = vec![0x0006, 0x0008, 0x0300];
    if philips2 {
        ep.in_cluster_list.push(PHILIPS2);
    }
    ep.cache_attributes(
        "lightingColorCtrl",
        &data(json!({"colorCapabilities": 0x1f})),
    );
    dev
}

fn set(
    reg: &Registry,
    def: &Definition,
    dev: &DeviceRecord,
    options: Json,
    state: Json,
    message: Json,
    key: &str,
) -> anyhow::Result<SetResult> {
    let (options, state, message) = (data(options), data(state), data(message));
    let meta = Meta {
        store: reg.store(),
        target: ConvertTarget::None,
        endpoint_name: None,
        endpoints: &def.endpoints,
        model: &def.model,
        device: dev,
        options: &options,
        state: &state,
        message: &message,
    };
    let index = reg.find_converter(def, key).expect("converter");
    reg.run_set(def, index, key, &message[key], &meta)
}

/// `(cluster, command, payload as hex, manufacturer code)` of the commands
fn commands(actions: &[Action]) -> Vec<(String, u8, String, Option<u16>)> {
    actions
        .iter()
        .filter_map(|a| match a {
            Action::Zcl(ZclAction::Command {
                cluster,
                command,
                payload,
                manufacturer_code,
                ..
            }) => Some((
                cluster.clone(),
                *command,
                payload.iter().map(|b| format!("{b:02x}")).collect(),
                *manufacturer_code,
            )),
            _ => None,
        })
        .collect()
}

fn multi_color(hex: &str) -> (String, u8, String, Option<u16>) {
    (
        "manuSpecificPhilips2".into(),
        0x00,
        hex.into(),
        Some(0x100b),
    )
}

#[test]
fn hue_native_control_sends_one_multi_color() {
    let reg = registry();
    let def = reg.find(Some("LCT015"), None).expect("9290012573A");
    let dev = hue_device(true);
    let native = json!({"hue_native_control": true});
    let r = set(
        &reg,
        &def,
        &dev,
        native.clone(),
        json!({}),
        json!({"state": "ON", "brightness": 100, "transition": 1}),
        "state",
    )
    .unwrap();
    assert_eq!(commands(&r.actions), [multi_color("130001640a00")]);
    assert_eq!(
        Json::Object(r.state),
        json!({"state": "ON", "brightness": 100})
    );
    // a color change stops the running effect
    let r = set(
        &reg,
        &def,
        &dev,
        native,
        json!({"effect": "candle"}),
        json!({"color": {"hex": "#ff0000"}, "effect_speed": 0.5}),
        "color",
    )
    .unwrap();
    assert_eq!(commands(&r.actions), [multi_color("880059b39e4c7f")]);
    assert_eq!(
        Json::Object(r.state),
        json!({"color_mode": "xy", "color": {"x": 0.7006, "y": 0.2993}, "effect": "none"})
    );
}

#[test]
fn hue_default_uses_standard_converters() {
    let reg = registry();
    let def = reg.find(Some("LCT015"), None).expect("9290012573A");
    // without the option (and for lights without the Philips2 cluster) the standard converters
    for dev in [hue_device(true), hue_device(false)] {
        let r = set(
            &reg,
            &def,
            &dev,
            json!({"hue_native_control": true}),
            json!({}),
            json!({"state": "OFF"}),
            "state",
        );
        let r = r.unwrap();
        let expected = if dev
            .endpoint(11)
            .unwrap()
            .in_cluster_list
            .contains(&PHILIPS2)
        {
            vec![multi_color("010000")]
        } else {
            vec![("genOnOff".to_string(), 0x00, String::new(), None)]
        };
        assert_eq!(commands(&r.actions), expected);
    }
    // standard converters for the core keys, effect_color natively (keeping the effect)
    let r = set(
        &reg,
        &def,
        &hue_device(true),
        json!({}),
        json!({"effect": "fireplace"}),
        json!({"effect_color": "#00ff00", "brightness": 50}),
        "effect_color",
    )
    .unwrap();
    assert_eq!(
        commands(&r.actions),
        [
            (
                "genLevelCtrl".to_string(),
                0x04,
                "3200000000".to_string(),
                None
            ),
            multi_color("2800222c2dbf02"),
        ]
    );
    assert_eq!(
        Json::Object(r.state),
        json!({"color_mode": "xy", "color": {"x": 0.1724, "y": 0.7468}, "effect": "fireplace"})
    );
}

#[test]
fn hue_effects_and_power_on_behavior() {
    let reg = registry();
    let def = reg.find(Some("LCT015"), None).expect("9290012573A");
    let dev = hue_device(true);
    let r = set(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({}),
        json!({"effect": "candle", "effect_speed": 0.25}),
        "effect",
    )
    .unwrap();
    assert_eq!(commands(&r.actions), [multi_color("a10001013f")]);
    assert_eq!(
        Json::Object(r.state),
        json!({"effect": "candle", "effect_speed": 0.25})
    );
    let r = set(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({}),
        json!({"effect": "stop_effect"}),
        "effect",
    )
    .unwrap();
    assert_eq!(
        commands(&r.actions),
        [
            multi_color("200000"),
            ("genIdentify".to_string(), 0x40, "ff00".to_string(), None)
        ]
    );

    let r = set(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({}),
        json!({"hue_power_on_behavior": "on", "hue_power_on_brightness": 255,
               "hue_power_on_color_temperature": 300}),
        "hue_power_on_behavior",
    )
    .unwrap();
    let writes: Vec<(String, String, Json, Option<u16>)> = r
        .actions
        .iter()
        .filter_map(|a| match a {
            Action::Zcl(ZclAction::Write {
                cluster,
                attributes,
                manufacturer_code,
                ..
            }) => Some((
                cluster.clone(),
                attributes[0].0.clone(),
                attributes[0].2.clone(),
                *manufacturer_code,
            )),
            _ => None,
        })
        .collect();
    let w = |c: &str, a: &str, v: Json, m: Option<u16>| (c.to_string(), a.to_string(), v, m);
    assert_eq!(
        writes,
        [
            w("genOnOff", "16387", json!(1), None),
            w("genLevelCtrl", "16384", json!(254), None),
            w("lightingColorCtrl", "16400", json!(300), None),
            w("lightingColorCtrl", "3", json!(65535), Some(0x100b)),
            w("lightingColorCtrl", "4", json!(65535), Some(0x100b)),
        ]
    );
    let err = set(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({}),
        json!({"hue_power_on_brightness": 10}),
        "hue_power_on_brightness",
    )
    .unwrap_err();
    assert_eq!(
        err.to_string(),
        "Provide a value for 'hue_power_on_behavior'"
    );
}

#[test]
fn hue_state_reports_decode() {
    let reg = registry();
    let def = reg.find(Some("LCT015"), None).expect("9290012573A");
    let dev = hue_device(true);
    // on, brightness 254, xy, fade 4, candle, speed 127
    let blob: Vec<u8> = vec![
        0xbb, 0x00, 0x01, 0xfe, 0xff, 0x7f, 0xff, 0x3f, 0x04, 0x00, 0x01, 0x7f,
    ];
    let p = convert(
        &reg,
        &def,
        &dev,
        msg(
            "manuSpecificPhilips2",
            "attributeReport",
            json!({"state": blob}),
        ),
    );
    assert_eq!(p["philips_raw"], json!("bb0001feff7fff3f0400017f"));
    assert_eq!(
        (
            &p["state"],
            &p["brightness"],
            &p["effect"],
            &p["transition"],
            &p["color_mode"]
        ),
        (
            &json!("ON"),
            &json!(254),
            &json!("candle"),
            &json!(0.4),
            &json!("xy")
        )
    );
}

#[test]
fn hue_gradients() {
    let reg = registry();
    let def = reg.find(Some("LCX027"), None).expect("929004582001");
    let mut dev = hue_device(true);
    dev.model_id = Some("LCX027".into());
    let r = set(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({}),
        json!({"gradient": ["#ff0000", "#00ff00", "#0000ff"], "gradient_style": "mirrored",
               "transition": 2}),
        "gradient",
    )
    .unwrap();
    assert_eq!(
        commands(&r.actions),
        [multi_color("500114000d30040000f3620cc153e741bf5c1800")]
    );
    assert_eq!(Json::Object(r.state), json!({"gradient_style": "mirrored"}));
    let r = set(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({}),
        json!({"gradient_scene": "blossom"}),
        "gradient_scene",
    )
    .unwrap();
    assert_eq!(
        commands(&r.actions),
        [multi_color(
            "50010400135000000039d553d2955ba5287a9f697e25fb802800"
        )]
    );
}

/// `m.identify({endpointNames: ["top", "bottom"]})` (046677585235): one identify per endpoint,
/// sent to the addressed endpoint.
#[test]
fn identify_per_endpoint_name() {
    let reg = registry();
    let def = reg.find(Some("LCW004"), None).expect("046677585235");
    let dev = with_endpoints(
        device("LCW004"),
        &[(11, &[0x0003, 0x0006], &[]), (12, &[0x0003, 0x0006], &[])],
    );
    let identify: Vec<_> = def.payload(Some(&dev))["exposes"]
        .as_array()
        .expect("exposes")
        .iter()
        .filter(|e| e["name"] == "identify")
        .map(|e| e["property"].as_str().unwrap_or_default().to_string())
        .collect();
    assert_eq!(identify, ["identify_top", "identify_bottom"]);
    let (actions, _) =
        set_routed(&reg, &def, &dev, None, "identify_bottom", json!("identify")).unwrap();
    let Action::Zcl(ZclAction::Command {
        endpoint,
        cluster,
        payload,
        ..
    }) = &actions[0]
    else {
        panic!("command expected: {actions:?}");
    };
    // identifytime: identify_timeout (default 3)
    assert_eq!(
        (*endpoint, cluster.as_str(), payload.as_slice()),
        (Some(12), "genIdentify", &[3u8, 0][..])
    );
}
