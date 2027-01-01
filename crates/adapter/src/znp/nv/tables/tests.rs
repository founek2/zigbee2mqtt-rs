use super::*;

const IEEE: [u8; 8] = [0x00, 0x12, 0x4b, 0x00, 0x12, 0x34, 0x56, 0x78];
/// `IEEE` as stored
const STORED: [u8; 8] = [0x78, 0x56, 0x34, 0x12, 0x00, 0x4b, 0x12, 0x00];

/// herdsman `Struct`: 16 and 32-bit members on even offsets when aligned, padded with the
/// entry's padding byte, the length padded to even.
#[test]
fn entries_in_both_layouts() {
    let ame = AddrMgrEntry {
        user: 3,
        nwk: 0x1234,
        ext: IEEE,
    };
    let mut unaligned = vec![0x03, 0x34, 0x12];
    unaligned.extend(STORED);
    let mut aligned = vec![0x03, 0xff, 0x34, 0x12];
    aligned.extend(STORED);
    assert_eq!(ame.serialize(Alignment::Unaligned), unaligned);
    assert_eq!(ame.serialize(Alignment::Aligned), aligned);
    assert_eq!(AddrMgrEntry::parse(&unaligned), Some(ame.clone()));
    assert_eq!(AddrMgrEntry::parse(&aligned), Some(ame));

    let sme = SecMgrEntry {
        ami: 2,
        key_nv_id: 0x0201,
        authentication: AUTHENTICATED_CBCK,
    };
    assert_eq!(sme.serialize(Alignment::Unaligned), [2, 0, 1, 2, 1]);
    assert_eq!(sme.serialize(Alignment::Aligned), [2, 0, 1, 2, 1, 0]);
    assert_eq!(SecMgrEntry::parse(&[2, 0, 1, 2, 1, 0]), Some(sme));
    // herdsman's default `feff000000`
    let empty = SecMgrEntry::default().serialize(Alignment::Unaligned);
    assert_eq!(empty, [0xfe, 0xff, 0, 0, 0]);

    let key = ApsKeyData {
        key: [0xab; 16],
        tx_counter: 1,
        rx_counter: 2,
    };
    let raw = key.serialize(Alignment::Aligned);
    assert_eq!(raw.len(), 24);
    assert_eq!(raw[16..], [1, 0, 0, 0, 2, 0, 0, 0]);
    assert_eq!(key.serialize(Alignment::Unaligned), raw);

    let tclk = TclkEntry {
        tx_counter: 1,
        rx_counter: 2,
        ext: IEEE,
        key_attributes: 2,
        key_type: 0,
        seed_shift: 5,
    };
    let mut unaligned = vec![1, 0, 0, 0, 2, 0, 0, 0];
    unaligned.extend(STORED);
    unaligned.extend([2, 0, 5]);
    assert_eq!(tclk.serialize(Alignment::Unaligned), unaligned);
    let mut aligned = unaligned.clone();
    aligned.push(0);
    assert_eq!(tclk.serialize(Alignment::Aligned), aligned);
    assert_eq!(TclkEntry::parse(&aligned), Some(tclk));
    // a length of neither layout
    assert_eq!(TclkEntry::parse(&aligned[..18]), None);
}

/// herdsman's occupancy functions.
#[test]
fn used_entries() {
    assert!(!AddrMgrEntry::default().is_set());
    let ame = |user, ext| AddrMgrEntry { user, nwk: 0, ext };
    assert!(!ame(1, [0xff; 8]).is_set());
    assert!(!ame(0, IEEE).is_set());
    assert!(ame(1, IEEE).is_set());
    assert!(!SecMgrEntry::default().is_used());
    let sme = |ami, authentication| SecMgrEntry {
        ami,
        key_nv_id: 0,
        authentication,
    };
    assert!(!sme(0xffff, 1).is_used());
    assert!(!sme(0, 0).is_used());
    assert!(sme(0, 1).is_used());
    assert!(!ApsKeyData::default().is_used());
    assert!(!TclkEntry::default().is_used());
}

/// The security manager table item: the count of used entries, then every entry.
#[test]
fn security_manager_table_has_a_count() {
    let used = SecMgrEntry {
        ami: 0,
        key_nv_id: 0,
        authentication: AUTHENTICATED_CBCK,
    };
    let table = [used.clone(), SecMgrEntry::default()];
    let raw = sec_mgr_table(&table, Alignment::Unaligned);
    assert_eq!(raw, [1, 0, 0, 0, 0, 0, 1, 0xfe, 0xff, 0, 0, 0]);
    assert_eq!(
        parse_sec_mgr_table(&raw, Alignment::Unaligned),
        Some(table.to_vec())
    );
    assert_eq!(parse_sec_mgr_table(&raw, Alignment::Aligned), None);
}

/// herdsman `createBackup`: the seed rotated left by the shift, XORed with the reversed IEEE
/// address repeated; `restoreBackup` finds the shift again.
#[test]
fn link_keys_derive_from_the_seed() {
    let seed: [u8; 16] = std::array::from_fn(|i| u8::try_from(i).unwrap());
    let key = derived_key(&seed, 0, IEEE);
    let expected: [u8; 16] = std::array::from_fn(|i| seed[i] ^ STORED[i % 8]);
    assert_eq!(key, expected);
    // shift 3: the seed starts at byte 3
    let key = derived_key(&seed, 3, IEEE);
    assert_eq!(key[0], 3 ^ 0x78);
    assert_eq!(key[15], 2, "seed byte 2 XOR address byte 0x00");
    assert_eq!(seed_shift(&seed, &key, IEEE), Some(3));
    assert_eq!(seed_shift(&seed, &[0x55; 16], IEEE), None);
    // a shift beyond the seed takes it as it is
    assert_eq!(derived_key(&seed, 20, IEEE), derived_key(&seed, 0, IEEE));
}
