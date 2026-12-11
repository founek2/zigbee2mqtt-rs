//! Expected values are zigbee-herdsman's own: `GreenPower.encryptSecurityKey` /
//! `decryptPayload` / `processCommand`, `Zcl.Frame.create(..).toBuffer()` of the sink's frames
//! and `Zcl.Frame.fromBuffer(..).payload` of the frames proxies send.

use serde_json::{Map, Value as Json, json};

use super::*;
use crate::zcl::decode_command;
use crate::zcl::specific::ClusterCommand;

const SOURCE: u32 = 0x0155_a1b2;
const COORDINATOR: Ieee = Ieee(0x0012_4b00_1122_3344);

fn key() -> [u8; 16] {
    std::array::from_fn(|i| 0x21 + u8::try_from(i).unwrap())
}

fn hex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

/// The parameters of a greenPower command a proxy sends (`data`: the whole ZCL frame).
fn decoded(data: &[u8]) -> Json {
    let (_, payload) = decode_command(CLUSTER, false, data[2], &data[3..]).expect("decodes");
    Json::Object(payload)
}

#[test]
fn source_ids_are_ieee_addresses() {
    assert_eq!(ieee_of(SOURCE).to_string(), "0x000000000155a1b2");
    assert_eq!(source_id_of(ieee_of(SOURCE)), Some(SOURCE));
    assert_eq!(source_id_of(COORDINATOR), None);
}

#[test]
fn keys_and_payloads_are_encrypted_like_herdsman() {
    let hashed = encrypt_security_key(SOURCE, &key());
    assert_eq!(hashed.to_vec(), hex("dc652544ab3c8d5975d4ac0280b93208"));
    let payload = hex("22aabbccdd00000000");
    let decrypted = decrypt_payload(SOURCE, 0x0102_0304, &hashed, &payload[..5]);
    assert_eq!(decrypted, hex("6c8a0545af"));
}

fn commissioning_options(mode: CommunicationMode) -> PairingOptions {
    PairingOptions {
        app_id: 0,
        add_sink: true,
        remove_gpd: false,
        communication_mode: mode,
        gpd_fixed: true,
        gpd_mac_seq_num_capabilities: true,
        security_level: security_level::FULL,
        security_key_type: security_key_type::PRECONFIGURED_INDIVIDUAL_GPD_KEY,
        gpd_security_frame_counter_present: true,
        gpd_security_key_present: true,
        assigned_alias_present: false,
        groupcast_radius_present: false,
    }
}

#[test]
fn pairings_are_encoded_like_herdsman() {
    let options = commissioning_options(CommunicationMode::LightweightUnicast).encode();
    assert_eq!(options, 58856);
    let fields = PairingFields {
        source_id: SOURCE,
        device_id: Some(2),
        frame_counter: Some(5),
        gpd_key: Some(encrypt_security_key(SOURCE, &key())),
    };
    assert_eq!(
        pairing(options, fields, COORDINATOR).payload(),
        hex("e8e500b2a1550144332211004b120000000205000000dc652544ab3c8d5975d4ac0280b93208")
    );
    let options =
        commissioning_options(CommunicationMode::GroupcastToPrecommissionedGroupId).encode();
    assert_eq!(
        pairing(options, fields, COORDINATOR).payload(),
        hex("c8e500b2a15501840b0205000000dc652544ab3c8d5975d4ac0280b93208")
    );
    // an RxOnCapable device: groupcast to the DGroupID, no security
    let rx = PairingOptions {
        gpd_fixed: false,
        security_level: security_level::NO,
        security_key_type: security_key_type::NO_KEY,
        gpd_security_frame_counter_present: false,
        gpd_security_key_present: false,
        ..commissioning_options(CommunicationMode::GroupcastToDgroupId)
    };
    assert_eq!(
        pairing(rx.encode(), fields, COORDINATOR).payload(),
        hex("280100b2a15501840b02")
    );
    // decommissioning: no sink, no device ID
    let remove = PairingOptions {
        add_sink: false,
        remove_gpd: true,
        gpd_mac_seq_num_capabilities: false,
        ..rx
    };
    assert_eq!(
        pairing(remove.encode(), fields, COORDINATOR).payload(),
        hex("300000b2a15501")
    );
    assert_eq!(remove_pairing(SOURCE).payload(), hex("502500b2a15501"));
}

#[test]
fn sink_frames_are_server_to_client_commands() {
    const { assert!(Pairing::SERVER_TO_CLIENT) };
    assert_eq!((Pairing::ID, CommisioningMode::ID, Response::ID), (1, 2, 6));
    assert_eq!(commissioning_mode(254, false).payload(), hex("0bfe00"));
    assert_eq!(commissioning_mode(0, true).payload(), hex("2a0000"));
    let reply = GpdFrame::CommissioningReply {
        options: 0,
        pan_id: 0,
        security_key: [0; 16],
        key_mic: 0,
        frame_counter: 0,
    };
    assert_eq!(
        response(0x1234, 4, SOURCE, reply).payload(),
        hex("00341204b2a15501f00100")
    );
    let channel = GpdFrame::ChannelConfiguration {
        operational_channel: 4,
        basic: true,
    };
    assert_eq!(
        response(0x1234, 3, SOURCE, channel).payload(),
        hex("00341203b2a15501f30114")
    );
}

#[test]
fn commissioning_notifications_decode_like_herdsman() {
    let data = hex(
        "1105040008b2a1550100000000e01b0281f22122232425262728292a2b2c2d2e2f3011223344050000003412d5",
    );
    let key: Vec<u8> = key().to_vec();
    assert_eq!(
        decoded(&data),
        json!({"options": 2048, "srcID": 22_389_170, "frameCounter": 0, "commandID": 224,
            "payloadSize": 27, "commandFrame": {"deviceID": 2, "options": 129,
            "extendedOptions": 242, "securityKey": key, "keyMic": 1_144_201_745,
            "outgoingCounter": 5, "applicationInfo": 0, "manufacturerID": 0, "modelID": 0,
            "numGpdCommands": 0, "gpdCommandIdList": [], "numServerClusters": 0,
            "numClientClusters": 0, "gpdServerClusters": [], "gpdClientClusters": [],
            "genericSwitchConfig": 0, "currentContactStatus": 0},
            "gppNwkAddr": 4660, "gppGpdLink": 213})
    );
    let n: Notification = serde_json::from_value(decoded(&data)).unwrap();
    let c = n.commission().unwrap();
    assert_eq!((c.device_id, c.options, c.outgoing_counter), (2, 0x81, 5));
    assert_eq!(c.key().to_vec(), key);
    assert_eq!(n.gpp_nwk_addr, Some(0x1234));

    let data = hex("1105040008b2a1550100000000e301853412d5");
    assert_eq!(
        decoded(&data)["commandFrame"],
        json!({"nextChannel": 5, "nextNextChannel": 8})
    );
}

#[test]
fn notifications_decode_like_herdsman() {
    let data = hex("1106000040b2a155010a00000022003412c9");
    assert_eq!(
        decoded(&data),
        json!({"options": 16384, "srcID": 22_389_170, "frameCounter": 10, "commandID": 34,
            "payloadSize": 0, "commandFrame": {}, "gppNwkAddr": 4660, "gppGpdLink": 201})
    );
    let data = hex("1106000040b2a155010a0000006902abcd3412c9");
    assert_eq!(decoded(&data)["commandFrame"], json!({"raw": [171, 205]}));
    assert_eq!(decoded(&data)["gppNwkAddr"], json!(4660));
    let data = hex("1106000000b2a155010a000000a00a0204000029d0070100290000");
    assert_eq!(
        decoded(&data)["commandFrame"],
        json!({"clusterID": 1026, "clusterName": "msTemperatureMeasurement",
            "attributes": {"measuredValue": 2000, "minMeasuredValue": 0}})
    );
}

#[test]
fn encrypted_notifications_are_decrypted_like_herdsman() {
    let data = hex("110600c040b2a15501040302012204aabbccdd3412c9");
    let n: Notification = serde_json::from_value(decoded(&data)).unwrap();
    assert!(n.is_encrypted(false));
    assert!(
        !n.is_encrypted(true),
        "a commissioning notification needs the failed bit"
    );
    let frame = n.decrypted(&data, false, &key()).unwrap();
    assert_eq!(
        decoded(&frame),
        json!({"options": 16384, "srcID": 22_389_170, "frameCounter": 16_909_060,
            "commandID": 108, "payloadSize": 4, "commandFrame": {"raw": [138, 5, 69, 175]},
            "gppNwkAddr": 4660, "gppGpdLink": 201})
    );
}

#[test]
fn a_missing_payload_size_is_not_decoded() {
    // a notification cut before its payload size: herdsman can't parse it (`raw`)
    let data = hex("1106000000b2a155010a00000022");
    assert!(decode_command(CLUSTER, false, data[2], &data[3..]).is_none());
    // the non-value 0xff: an empty frame, the reader stays in place
    let data = hex("1106000040b2a155010a00000022ff3412c9");
    let d: Map<String, Json> = decoded(&data).as_object().unwrap().clone();
    assert_eq!(
        (d["payloadSize"].clone(), d["commandFrame"].clone()),
        (Json::Null, json!({}))
    );
    assert_eq!(d["gppNwkAddr"], json!(4660));
}
