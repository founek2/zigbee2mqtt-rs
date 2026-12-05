//! The Shelly RPC / WiFi setup cluster.

use serde_json::{Value as Json, json};

use super::*;

#[test]
fn shelly_wifi_setup_cluster() {
    let reg = registry();
    let def = reg
        .find(Some("Plug US"), Some("Shelly"))
        .expect("S4PL-00116US");
    let dev = shelly_device("Plug US", "0x8c65a3fffe000010");
    assert_eq!(
        def.clusters().cluster_name(0xfc02),
        "shellyWiFiSetupCluster"
    );
    // reports come manufacturer specific (0x1490) from endpoint 239
    assert_eq!(
        Json::Object(def.clusters().named_data(
            0xfc02,
            Some(0x1490),
            [(0x0000, json!("got ip")), (0x0003, json!(1))]
        )),
        json!({"status": "got ip", "dhcp": 1})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg(
                "shellyWiFiSetupCluster",
                "readResponse",
                json!({"status": "got ip", "ip": "192.168.1.20", "enabled": 1, "dhcp": 1, "ssid": "Home"})
            )
        ),
        json!({"wifi_status": "got ip", "ip_address": "192.168.1.20", "dhcp_enabled": true,
               "wifi_config": {"enabled": true, "ssid": "Home"}})
    );
    // a shortened SSID is completed from the shelly_wifi_ssid option
    let options = data(json!({"shelly_wifi_ssid": "HomeNetwork5G"}));
    let meta = Meta {
        store: reg.store(),
        target: ConvertTarget::None,
        endpoint_name: None,
        endpoints: &NO_ENDPOINTS,
        model: &def.model,
        device: &dev,
        options: &options,
        state: &Payload::new(),
        message: &Payload::new(),
    };
    let out = reg.convert_from_zigbee(
        &def,
        &msg(
            "shellyWiFiSetupCluster",
            "attributeReport",
            json!({"ssid": "HomeNet", "staticIp": ""}),
        ),
        &meta,
    );
    assert_eq!(
        Json::Object(out),
        json!({"wifi_config": {"ssid": "HomeNetwork5G", "static_ip": null}})
    );

    // set: only the given fields, herdsman's write groups, then actionCode 1
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"wifi_config": {"ssid": "Home", "password": "secret", "gateway": "192.168.1.1", "enabled": true}}),
        "wifi_config",
    )
    .unwrap();
    let writes: Vec<Vec<(String, Json)>> = r
        .actions
        .iter()
        .map(|a| match shelly_zcl(a) {
            ZclAction::Write {
                endpoint,
                cluster,
                attributes,
                ..
            } => {
                assert_eq!(
                    (*endpoint, cluster.as_str()),
                    (Some(239), "shellyWiFiSetupCluster")
                );
                attributes
                    .iter()
                    .map(|(n, _, v)| (n.clone(), v.clone()))
                    .collect()
            }
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(
        writes,
        vec![
            vec![
                ("enabled".into(), json!(true)),
                ("ssid".into(), json!("Home"))
            ],
            vec![("password".into(), json!("secret"))],
            vec![("gateway".into(), json!("192.168.1.1"))],
            vec![("actionCode".into(), json!(1))],
        ]
    );
    assert_eq!(
        Json::Object(r.state),
        json!({"wifi_config": {"enabled": true, "ssid": "Home", "gateway": "192.168.1.1"}}),
        "the password is not published"
    );
    // get: actionCode 0, then the three reads on the Shelly endpoint
    let meta = Meta {
        store: reg.store(),
        target: ConvertTarget::None,
        endpoint_name: None,
        endpoints: &NO_ENDPOINTS,
        model: &def.model,
        device: &dev,
        options: &Payload::new(),
        state: &Payload::new(),
        message: &Payload::new(),
    };
    let reads = reg.convert_get(&def, "wifi_status", &meta).unwrap();
    assert_eq!(reads.len(), 4);
    assert!(
        matches!(shelly_zcl(&reads[0]), ZclAction::Write { attributes, .. } if attributes[0].0 == "actionCode" && attributes[0].2 == json!(0))
    );
    assert!(
        matches!(shelly_zcl(&reads[1]), ZclAction::Read { attributes, .. } if attributes.len() == 5)
    );
}

#[test]
fn shelly_rpc_messages_are_chunked() {
    let actions = vendors::shelly::rpc_send(
        "Input.SetConfig",
        &json!({"id": 0, "config": {"type": "button"}}),
    );
    let message =
        r#"{"id":1,"method":"Input.SetConfig","params":{"id":0,"config":{"type":"button"}}}"#;
    let mut writes = actions.iter().map(|a| match shelly_zcl(a) {
        ZclAction::Write {
            endpoint,
            cluster,
            attributes,
            ..
        } => {
            assert_eq!(
                (*endpoint, cluster.as_str()),
                (Some(239), "shellyRPCCluster")
            );
            (attributes[0].0.clone(), attributes[0].2.clone())
        }
        other => panic!("{other:?}"),
    });
    assert_eq!(
        writes.next().unwrap(),
        ("txCtl".to_string(), json!(message.len()))
    );
    let data: String = writes
        .map(|(name, v)| {
            assert_eq!(name, "data");
            let s = v.as_str().unwrap().to_string();
            assert!(s.len() <= 40);
            s
        })
        .collect();
    assert_eq!(data, message);
    assert_eq!(actions.len(), 1 + message.len().div_ceil(40));
}
