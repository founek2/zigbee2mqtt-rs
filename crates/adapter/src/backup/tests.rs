use super::*;

/// Shape of a backup written by zigbee-herdsman's ember adapter.
const HERDSMAN: &str = r#"{
  "metadata": {"format": "zigpy/open-coordinator-backup", "version": 1, "source": "zigbee-herdsman@11.2.0",
               "internal": {"date": "2026-11-01T10:00:00.000Z", "ezspVersion": 13}},
  "stack_specific": {"ezsp": {"hashed_tclk": "00112233445566778899aabbccddeeff"}},
  "coordinator_ieee": "efcdab8967452301",
  "pan_id": "1a62",
  "extended_pan_id": "dddddddddddddddd",
  "nwk_update_id": 0,
  "security_level": 5,
  "channel": 11,
  "channel_mask": [11],
  "network_key": {"key": "01030507090b0d0f00020406080a0c0d", "sequence_number": 0, "frame_counter": 12345},
  "devices": []
}"#;

#[test]
fn reads_herdsman_backup_and_roundtrips() {
    let dir = std::env::temp_dir().join(format!("z2m-rs-backup-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("coordinator_backup.json");
    std::fs::write(&path, HERDSMAN).unwrap();
    let (b, hashed_tclk) = CoordinatorBackup::load_ezsp(&path).unwrap().unwrap();
    assert_eq!(hashed_tclk[..2], [0x00, 0x11]);
    assert_eq!(
        b.stack,
        StackBackup::Ezsp {
            version: 13,
            hashed_tclk: [
                0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd,
                0xee, 0xff
            ]
        }
    );
    assert_eq!(b.pan_id, 0x1a62);
    assert_eq!(b.extended_pan_id, [0xdd; 8]);
    assert_eq!(b.network_key_frame_counter, 12345);
    assert_eq!(b.coordinator_ieee[0], 0xef);
    let network = crate::NetworkConfig {
        pan_id: 0x1a62,
        ext_pan_id: [0xdd; 8],
        network_key: [1, 3, 5, 7, 9, 11, 13, 15, 0, 2, 4, 6, 8, 10, 12, 13],
        channel: 11,
    };
    assert!(b.matches(&network));
    assert!(!b.matches(&crate::NetworkConfig {
        channel: 15,
        ..network.clone()
    }));

    b.file(&path).unwrap().write().unwrap();
    assert_eq!(CoordinatorBackup::load(&path).unwrap().unwrap(), b);
    std::fs::remove_dir_all(&dir).ok();
}

/// Shape of a backup written by zigbee-herdsman's zstack adapter.
const HERDSMAN_ZSTACK: &str = r#"{
  "metadata": {"format": "zigpy/open-coordinator-backup", "version": 1, "source": "zigbee-herdsman@11.2.0",
               "internal": {"date": "2026-11-01T10:00:00.000Z", "znpVersion": 1}},
  "stack_specific": {"zstack": {"tclk_seed": "0f0e0d0c0b0a09080706050403020100"}},
  "coordinator_ieee": "00124b0012345678",
  "pan_id": "1a62",
  "extended_pan_id": "dddddddddddddddd",
  "nwk_update_id": 0,
  "security_level": 5,
  "channel": 11,
  "channel_mask": [11],
  "network_key": {"key": "01030507090b0d0f00020406080a0c0d", "sequence_number": 0, "frame_counter": 4321},
  "devices": [{"nwk_address": "5678", "ieee_address": "00124b0022222222", "is_child": true,
               "link_key": {"key": "000102030405060708090a0b0c0d0e0f", "rx_counter": 0, "tx_counter": 0}}]
}"#;

#[test]
fn zstack_backup_roundtrips_and_is_refused_by_ember() {
    let dir = std::env::temp_dir().join(format!("z2m-rs-backup-zstack-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("coordinator_backup.json");
    std::fs::write(&path, HERDSMAN_ZSTACK).unwrap();
    let b = CoordinatorBackup::load(&path).unwrap().unwrap();
    let mut seed = [0u8; 16];
    for (i, s) in seed.iter_mut().enumerate() {
        *s = 15 - u8::try_from(i).unwrap();
    }
    assert_eq!(
        b.stack,
        StackBackup::Zstack {
            version: Some(1),
            tclk_seed: Some(seed)
        }
    );
    assert_eq!(
        b.coordinator_ieee,
        [0x00, 0x12, 0x4b, 0x00, 0x12, 0x34, 0x56, 0x78]
    );
    assert_eq!(b.network_key_frame_counter, 4321);
    // devices with their link keys
    assert_eq!(
        b.devices,
        [BackupDevice {
            ieee: [0x00, 0x12, 0x4b, 0x00, 0x22, 0x22, 0x22, 0x22],
            nwk: Some(0x5678),
            is_child: true,
            link_key: Some(LinkKey {
                key: std::array::from_fn(|i| u8::try_from(i).unwrap()),
                rx_counter: 0,
                tx_counter: 0,
            }),
        }]
    );
    assert_eq!(b.devices[0].ieee_addr().to_string(), "0x00124b0022222222");
    // herdsman ember `getStoredBackup` throws at every start
    assert_eq!(
        CoordinatorBackup::load_ezsp(&path).unwrap_err().to_string(),
        "[BACKUP] Current backup file is not for EmberZNet stack."
    );
    b.file(&path).unwrap().write().unwrap();
    assert_eq!(CoordinatorBackup::load(&path).unwrap().unwrap(), b);
    // herdsman's shape of the key, and none without one
    let written: Json = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(
        written["devices"][0]["link_key"],
        serde_json::json!({"key": "000102030405060708090a0b0c0d0e0f", "rx_counter": 0, "tx_counter": 0})
    );
    let mut keyless = b.clone();
    keyless.devices[0].link_key = None;
    keyless.file(&path).unwrap().write().unwrap();
    let written: Json = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert!(written["devices"][0].get("link_key").is_none());
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn channel_mask() {
    assert_eq!(mask_from_channels(&[11, 15]), (1 << 11) | (1 << 15));
    assert_eq!(
        channels_from_mask(0x07fff800),
        (11..=26).collect::<Vec<_>>()
    );
    assert_eq!(channels_from_mask(1 << 15), vec![15]);
}

/// herdsman `readBackup` and ember `getStoredBackup` (S9 of docs/notes/hardening-plan.md):
/// only a missing file is no backup.
#[test]
fn a_backup_that_cant_be_used_stops_the_start_with_herdsman_texts() {
    let dir = std::env::temp_dir().join(format!("z2m-rs-backup-bad-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("coordinator_backup.json");
    assert!(CoordinatorBackup::load_ezsp(&path).unwrap().is_none());
    // a read error other than a missing file (here: a directory, also for root)
    std::fs::create_dir(&path).unwrap();
    let e = CoordinatorBackup::load_ezsp(&path).unwrap_err().to_string();
    let corrupted = format!(
        "[BACKUP] Coordinator backup is corrupted. This can happen due to filesystem corruption. \
         To re-create the backup, delete '{}' and start again. (",
        path.display()
    );
    assert!(e.starts_with(&corrupted), "{e}");
    std::fs::remove_dir(&path).unwrap();
    let refused = |text: &str| {
        std::fs::write(&path, text).unwrap();
        CoordinatorBackup::load_ezsp(&path).unwrap_err().to_string()
    };
    assert!(refused("{not json").starts_with(&corrupted));
    assert_eq!(
        refused(r#"{"some": "thing"}"#),
        "[BACKUP] Unknown backup format."
    );
    let unified = r#"{"metadata": {"format": "zigpy/open-coordinator-backup", "version": "#;
    assert_eq!(
        refused(&format!("{unified}2}}}}")),
        "[BACKUP] Unsupported open coordinator backup version (version=2)."
    );
    let without_version = HERDSMAN.replace(r#", "ezspVersion": 13"#, "");
    assert_eq!(
        refused(&without_version),
        "[BACKUP] Current backup file is not for EmberZNet stack."
    );
    // an EZSP version before 12: renamed and ignored, as before
    std::fs::write(
        &path,
        HERDSMAN.replace(r#""ezspVersion": 13"#, r#""ezspVersion": 11"#),
    )
    .unwrap();
    assert!(CoordinatorBackup::load_ezsp(&path).unwrap().is_none());
    assert!(dir.join("coordinator_backup.json.old").exists() && !path.exists());
    let _ = std::fs::remove_dir_all(dir);
}
