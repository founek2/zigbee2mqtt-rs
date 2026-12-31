use super::*;

/// A backup of zigbee-herdsman before 0.14, built with herdsman's own NV structs (`nib`,
/// `nwkKeyDescriptor`, `nwkSecMaterialDescriptorEntry`) in Node.
const LEGACY: &str = include_str!("legacy_backup.json");

/// herdsman `fromLegacyBackup` of [`LEGACY`], run in Node: panId 6754, extendedPanId
/// 0102030405060708, logicalChannel 15, channelList [15], networkKey 07.., sequenceNumber 2,
/// frameCounter 54321, coordinatorIeeeAddress 00124b0011223344, securityLevel 5,
/// networkUpdateId 3, no devices. It is the network of `test_support::znp`.
#[test]
fn a_legacy_backup_is_converted_as_herdsman_converts_it() {
    let json: Json = serde_json::from_str(LEGACY).unwrap();
    let b = from_legacy(&json).unwrap();
    assert_eq!(
        b,
        CoordinatorBackup {
            pan_id: 0x1a62,
            extended_pan_id: [1, 2, 3, 4, 5, 6, 7, 8],
            channel: 15,
            channel_mask: vec![15],
            nwk_update_id: 3,
            security_level: 5,
            network_key: [7; 16],
            network_key_sequence: 2,
            network_key_frame_counter: 54321,
            coordinator_ieee: [0x00, 0x12, 0x4b, 0x00, 0x11, 0x22, 0x33, 0x44],
            stack: StackBackup::Zstack {
                version: None,
                tclk_seed: None,
            },
            devices: vec![],
        }
    );
}

#[test]
fn a_legacy_backup_without_an_item_is_corrupted() {
    let mut json: Json = serde_json::from_str(LEGACY).unwrap();
    json["data"]
        .as_object_mut()
        .unwrap()
        .remove("ZCD_NV_EXTADDR");
    let e = from_legacy(&json).unwrap_err();
    assert_eq!(
        e.to_string(),
        "Backup corrupted - missing adapter IEEE address NV entry"
    );
}

/// herdsman Z-Stack `getStoredBackup`'s texts, without the `[BACKUP]` prefix of the others.
#[test]
fn other_formats_are_refused_in_z_stack_words() {
    let dir = std::env::temp_dir().join(format!("z2m-rs-zstack-stored-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("coordinator_backup.json");
    assert!(load_backup(&path).unwrap().is_none(), "no file, no backup");
    let refused = |text: &str| {
        std::fs::write(&path, text).unwrap();
        load_backup(&path).unwrap_err().to_string()
    };
    assert_eq!(refused(r#"{"some": "thing"}"#), "Unknown backup format");
    assert_eq!(
        refused(r#"{"metadata": {"format": "zigpy/open-coordinator-backup", "version": 2}}"#),
        "Unsupported open coordinator backup version (version=2)"
    );
    std::fs::write(&path, LEGACY).unwrap();
    assert_eq!(load_backup(&path).unwrap().unwrap().pan_id, 0x1a62);
    let _ = std::fs::remove_dir_all(dir);
}
