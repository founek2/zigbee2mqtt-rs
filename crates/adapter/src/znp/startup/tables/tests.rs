use super::*;

const SEED: [u8; 16] = [
    0x0f, 0x0e, 0x0d, 0x0c, 0x0b, 0x0a, 0x09, 0x08, 0x07, 0x06, 0x05, 0x04, 0x03, 0x02, 0x01, 0x00,
];

fn empty(capacity: usize) -> DeviceTables {
    DeviceTables {
        addr_mgr: vec![AddrMgrEntry::default(); capacity],
        sec_mgr: vec![SecMgrEntry::default(); capacity],
        aps_key_data: vec![ApsKeyData::default(); capacity],
        tclk: vec![TclkEntry::default(); capacity],
    }
}

fn device(last: u8, is_child: bool, key: Option<[u8; 16]>) -> BackupDevice {
    let ieee = [0x00, 0x12, 0x4b, 0x00, 0x22, 0x22, 0x22, last];
    BackupDevice {
        ieee,
        nwk: Some(0x1000 + u16::from(last)),
        is_child,
        link_key: key.map(|key| LinkKey {
            key,
            rx_counter: 7,
            tx_counter: 100,
        }),
    }
}

/// herdsman `restoreBackup` then `createBackup`: the devices come back with their keys (and
/// the transmit counter 2500 higher); a key derived from the seed goes to the TCLK table, any
/// other to the APS link key data and security manager tables; a router without a key isn't
/// kept.
#[test]
fn restored_tables_give_the_devices_back() {
    let seeded = device(1, false, None).ieee;
    let seeded = derived_key(&SEED, 4, seeded);
    let devices = [
        device(1, false, Some(seeded)),
        device(2, true, Some([0x42; 16])),
        device(3, true, None),
        device(4, false, None),
    ];
    for product in [product::ZSTACK_3X0, product::ZSTACK_30X] {
        let t = DeviceTables::restored(&empty(4), &devices, Some(&SEED), product).unwrap();
        assert_eq!(t.tclk[0].seed_shift, 4);
        assert_eq!(t.tclk[0].tx_counter, 2600);
        assert_eq!(t.aps_key_data[0].key, [0x42; 16]);
        let key_nv_id = if product == product::ZSTACK_3X0 {
            0
        } else {
            0x0201
        };
        assert_eq!(
            t.sec_mgr[0],
            SecMgrEntry {
                ami: 1,
                key_nv_id,
                authentication: AUTHENTICATED_CBCK
            }
        );
        assert_eq!(t.addr_mgr[0].user, ADDRMGR_USER_SECURITY);
        assert_eq!(
            t.addr_mgr[1].user,
            ADDRMGR_USER_ASSOC | ADDRMGR_USER_SECURITY
        );
        assert_eq!(t.addr_mgr[2].user, ADDRMGR_USER_ASSOC);
        assert!(!t.addr_mgr[3].is_set());

        let mut expected = devices[..3].to_vec();
        for d in &mut expected {
            if let Some(k) = &mut d.link_key {
                k.tx_counter += 2500;
            }
        }
        assert_eq!(t.devices(product, Some(&SEED)), expected);
    }
}

/// Without the seed the TCLK table's keys can't be derived: those devices have no key.
#[test]
fn a_tclk_key_needs_the_seed() {
    let key = derived_key(&SEED, 0, device(1, false, None).ieee);
    let devices = [device(1, false, Some(key))];
    let t = DeviceTables::restored(&empty(2), &devices, Some(&SEED), product::ZSTACK_3X0).unwrap();
    assert_eq!(t.devices(product::ZSTACK_3X0, None)[0].link_key, None);
}

/// herdsman's errors for a target adapter whose tables are too small.
#[test]
fn a_full_table_fails_the_restore() {
    let devices = [
        device(1, true, Some([1; 16])),
        device(2, true, Some([2; 16])),
    ];
    let mut current = empty(2);
    current.aps_key_data.truncate(1);
    let e = DeviceTables::restored(&current, &devices, None, product::ZSTACK_3X0).unwrap_err();
    assert_eq!(
        e.to_string(),
        "target adapter aps link key data table size insufficient (size=1)"
    );
}
