//! Z-Stack non-volatile memory: item ids and the few structures the startup logic reads and
//! patches (port of zigbee-herdsman's `AdapterNvMemory` and `structs`).
//!
//! Structures are kept as raw NV bytes and accessed by field offset. Like herdsman, the layout
//! is "unaligned" (packed) or "aligned" (16-bit members on even offsets, length padded to even)
//! depending on the platform; [`Nib::parse`] tells them apart by the item's length.

use anyhow::{Context, Result, bail};
use zigbee_znp::client::Znp;
use zigbee_znp::ids::status;

/// NV item ids (herdsman `NvItemsIds`).
pub mod item {
    pub const EXTADDR: u16 = 0x0001;
    pub const STARTUP_OPTION: u16 = 0x0003;
    pub const NIB: u16 = 0x0021;
    pub const EXTENDED_PAN_ID: u16 = 0x002d;
    pub const NWK_ACTIVE_KEY_INFO: u16 = 0x003a;
    pub const NWK_ALTERN_KEY_INFO: u16 = 0x003b;
    pub const APS_USE_EXT_PANID: u16 = 0x0047;
    /// zigbee-herdsman's "has configured" flag for Z-Stack 3 (0x55 when set)
    pub const HAS_CONFIGURED_ZSTACK3: u16 = 0x0060;
    pub const PRECFGKEY: u16 = 0x0062;
    pub const PRECFGKEYS_ENABLE: u16 = 0x0063;
    /// Z-Stack 3.0.x: first of the network security material table items
    pub const LEGACY_NWK_SEC_MATERIAL_TABLE_START: u16 = 0x0075;
    pub const PANID: u16 = 0x0083;
    pub const CHANLIST: u16 = 0x0084;
    pub const LOGICAL_TYPE: u16 = 0x0087;
    pub const ZDO_DIRECT_CB: u16 = 0x008f;
    pub const TCLK_SEED: u16 = 0x0101;
    /// Address manager table (Z-Stack 1.2 / 3.0.x)
    pub const ADDRMGR: u16 = 0x0023;
}

/// Extended NV (Z-Stack 3.x.0): system id and table ids.
pub mod ex {
    pub const SYSID_ZSTACK: u8 = 1;
    pub const NWK_SEC_MATERIAL_TABLE: u16 = 0x0007;
    /// `ZCD_NV_EX_ADDRMGR`: the address manager table, one entry per sub id
    pub const ADDRMGR: u16 = 0x0001;
}

/// Size of the network security material table on Z-Stack 3.0.x (legacy items).
pub const LEGACY_SEC_MATERIAL_TABLE_SIZE: u16 = 12;

/// Memory layout of NV structures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alignment {
    Unaligned,
    Aligned,
}

mod nib;
pub use nib::Nib;

/// `nwkKeyDesc`: key sequence number + key (17 bytes in both layouts).
/// `AddressManagerUser.Assoc` / `Security`
pub const ADDRMGR_USER_ASSOC: u8 = 0x01;
pub const ADDRMGR_USER_SECURITY: u8 = 0x02;

/// Size of an address manager entry (`user`, `nwkAddr`, `extAddr`; the 16-bit address on an even
/// offset when aligned).
pub fn addr_mgr_entry_len(alignment: Alignment) -> usize {
    match alignment {
        Alignment::Unaligned => 11,
        Alignment::Aligned => 12,
    }
}

/// An address manager entry that is set (herdsman `isSet`): `(user, nwk, IEEE big-endian)`.
pub fn parse_addr_mgr_entry(raw: &[u8], alignment: Alignment) -> Option<(u8, u16, [u8; 8])> {
    let nwk_at = match alignment {
        Alignment::Unaligned => 1,
        Alignment::Aligned => 2,
    };
    let user = *raw.first()?;
    let nwk = u16::from_le_bytes(raw.get(nwk_at..nwk_at + 2)?.try_into().ok()?);
    // stored little-endian ("uint8array-reversed")
    let mut ieee: [u8; 8] = raw.get(nwk_at + 2..nwk_at + 10)?.try_into().ok()?;
    ieee.reverse();
    (user != 0 && ieee != [0; 8] && ieee != [0xff; 8]).then_some((user, nwk, ieee))
}

pub fn parse_key_descriptor(raw: &[u8]) -> Option<(u8, [u8; 16])> {
    Some((*raw.first()?, raw.get(1..17)?.try_into().ok()?))
}

pub fn key_descriptor(sequence: u8, key: [u8; 16]) -> Vec<u8> {
    let mut v = vec![sequence];
    v.extend_from_slice(&key);
    v
}

/// A network security material entry: frame counter (u32) + extended PAN id (reversed).
pub fn parse_sec_material(raw: &[u8]) -> Option<(u32, [u8; 8])> {
    let fc = u32::from_le_bytes(raw.get(..4)?.try_into().ok()?);
    let mut epid: [u8; 8] = raw.get(4..12)?.try_into().ok()?;
    epid.reverse();
    Some((fc, epid))
}

pub fn sec_material(frame_counter: u32, extended_pan_id: [u8; 8]) -> Vec<u8> {
    let mut v = frame_counter.to_le_bytes().to_vec();
    let mut r = extended_pan_id;
    r.reverse();
    v.extend_from_slice(&r);
    v
}

/// Reads an NV item (`None` when it does not exist).
pub async fn read(znp: &Znp, id: u16) -> Result<Option<Vec<u8>>> {
    znp.nv_read(id)
        .await
        .with_context(|| format!("reading NV item {id:#06x}"))
}

/// herdsman `writeItem`: creates the item if needed, then writes it.
pub async fn write(znp: &Znp, id: u16, value: &[u8]) -> Result<()> {
    znp.nv_write(id, value)
        .await
        .with_context(|| format!("writing NV item {id:#06x}"))
}

/// herdsman `updateItem`: writes only when the value differs.
pub async fn update(znp: &Znp, id: u16, value: &[u8]) -> Result<()> {
    if read(znp, id).await?.as_deref() != Some(value) {
        write(znp, id, value).await?;
    }
    Ok(())
}

/// herdsman `deleteItem`.
pub async fn delete(znp: &Znp, id: u16) -> Result<()> {
    let Some(current) = read(znp, id).await? else {
        return Ok(());
    };
    let rsp = znp
        .request(zigbee_znp::Request::OsalNvDelete {
            id,
            len: u16::try_from(current.len()).context("NV item too long")?,
        })
        .await
        .with_context(|| format!("deleting NV item {id:#06x}"))?;
    match rsp.first() {
        Some(&status::SUCCESS) | Some(&status::NV_ITEM_UNINIT) | None => Ok(()),
        Some(s) => bail!("deleting NV item {id:#06x} failed with status {s:#04x}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_structures() {
        assert_eq!(
            parse_key_descriptor(&key_descriptor(2, [9; 16])),
            Some((2, [9; 16]))
        );
        let entry = sec_material(1250, [0xdd; 8]);
        assert_eq!(entry.len(), 12);
        assert_eq!(parse_sec_material(&entry), Some((1250, [0xdd; 8])));
    }

    #[test]
    fn address_manager_entries_in_both_layouts() {
        // user Assoc | Security, nwk 0x1234, extAddr 0x00124b0012345678 stored reversed
        let ext = [0x78, 0x56, 0x34, 0x12, 0x00, 0x4b, 0x12, 0x00];
        let mut unaligned = vec![0x03, 0x34, 0x12];
        unaligned.extend(ext);
        let mut aligned = vec![0x03, 0xff, 0x34, 0x12];
        aligned.extend(ext);
        let expected = Some((
            0x03,
            0x1234,
            [0x00, 0x12, 0x4b, 0x00, 0x12, 0x34, 0x56, 0x78],
        ));
        assert_eq!(addr_mgr_entry_len(Alignment::Unaligned), unaligned.len());
        assert_eq!(addr_mgr_entry_len(Alignment::Aligned), aligned.len());
        assert_eq!(
            parse_addr_mgr_entry(&unaligned, Alignment::Unaligned),
            expected
        );
        assert_eq!(parse_addr_mgr_entry(&aligned, Alignment::Aligned), expected);
        // unused entries (herdsman `isSet`)
        assert_eq!(
            parse_addr_mgr_entry(&[0xff; 11], Alignment::Unaligned),
            None
        );
        let mut empty_user = unaligned.clone();
        empty_user[0] = 0;
        assert_eq!(
            parse_addr_mgr_entry(&empty_user, Alignment::Unaligned),
            None
        );
    }
}
