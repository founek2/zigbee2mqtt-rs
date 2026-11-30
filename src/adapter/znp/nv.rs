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

#[derive(Debug, Clone, Copy)]
enum Member {
    U8,
    U16,
    U32,
    Bytes(usize),
}

/// The NIB (`nwkIB_t` of Z-Stack 3.0.2 `nwk.h`), member by member.
const NIB_LAYOUT: &[(&str, Member)] = &[
    ("SequenceNum", Member::U8),
    ("PassiveAckTimeout", Member::U8),
    ("MaxBroadcastRetries", Member::U8),
    ("MaxChildren", Member::U8),
    ("MaxDepth", Member::U8),
    ("MaxRouters", Member::U8),
    ("dummyNeighborTable", Member::U8),
    ("BroadcastDeliveryTime", Member::U8),
    ("ReportConstantCost", Member::U8),
    ("RouteDiscRetries", Member::U8),
    ("dummyRoutingTable", Member::U8),
    ("SecureAllFrames", Member::U8),
    ("SecurityLevel", Member::U8),
    ("SymLink", Member::U8),
    ("CapabilityFlags", Member::U8),
    ("TransactionPersistenceTime", Member::U16),
    ("nwkProtocolVersion", Member::U8),
    ("RouteDiscoveryTime", Member::U8),
    ("RouteExpiryTime", Member::U8),
    ("nwkDevAddress", Member::U16),
    ("nwkLogicalChannel", Member::U8),
    ("nwkCoordAddress", Member::U16),
    ("nwkCoordExtAddress", Member::Bytes(8)),
    ("nwkPanId", Member::U16),
    ("nwkState", Member::U8),
    ("channelList", Member::U32),
    ("beaconOrder", Member::U8),
    ("superFrameOrder", Member::U8),
    ("scanDuration", Member::U8),
    ("battLifeExt", Member::U8),
    ("allocatedRouterAddresses", Member::U32),
    ("allocatedEndDeviceAddresses", Member::U32),
    ("nodeDepth", Member::U8),
    ("extendedPANID", Member::Bytes(8)),
    ("nwkKeyLoaded", Member::U8),
    // two nwkKeyDesc (key sequence number + key)
    ("spare1", Member::Bytes(17)),
    ("spare2", Member::Bytes(17)),
    ("spare3", Member::U8),
    ("spare4", Member::U8),
    ("nwkLinkStatusPeriod", Member::U8),
    ("nwkRouterAgeLimit", Member::U8),
    ("nwkUseMultiCast", Member::U8),
    ("nwkIsConcentrator", Member::U8),
    ("nwkConcentratorDiscoveryTime", Member::U8),
    ("nwkConcentratorRadius", Member::U8),
    ("nwkAllFresh", Member::U8),
    ("nwkManagerAddr", Member::U16),
    ("nwkTotalTransmissions", Member::U16),
    ("nwkUpdateId", Member::U8),
];

/// `(offset, member)` of every member and the total length (herdsman `Struct` serialization).
fn layout(alignment: Alignment) -> (Vec<(&'static str, usize, Member)>, usize) {
    let mut offset = 0;
    let mut out = vec![];
    for (name, member) in NIB_LAYOUT {
        if alignment == Alignment::Aligned && matches!(member, Member::U16 | Member::U32) {
            offset += offset % 2;
        }
        out.push((*name, offset, *member));
        offset += match member {
            Member::U8 => 1,
            Member::U16 => 2,
            Member::U32 => 4,
            Member::Bytes(n) => *n,
        };
    }
    if alignment == Alignment::Aligned {
        offset += offset % 2;
    }
    (out, offset)
}

/// The NIB as raw NV bytes with typed access to the members the startup logic uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Nib {
    raw: Vec<u8>,
    alignment: Alignment,
}

impl Nib {
    /// Wraps the NV item; its length decides the layout (like herdsman's `Struct.build`).
    pub fn parse(raw: Vec<u8>) -> Result<Self> {
        let alignment = if raw.len() == layout(Alignment::Unaligned).1 {
            Alignment::Unaligned
        } else if raw.len() == layout(Alignment::Aligned).1 {
            Alignment::Aligned
        } else {
            bail!(
                "unexpected NIB length {} (expected {} or {})",
                raw.len(),
                layout(Alignment::Unaligned).1,
                layout(Alignment::Aligned).1
            );
        };
        Ok(Self { raw, alignment })
    }

    pub fn raw(&self) -> &[u8] {
        &self.raw
    }

    pub fn alignment(&self) -> Alignment {
        self.alignment
    }

    fn field(&self, name: &str) -> (usize, Member) {
        let (members, _) = layout(self.alignment);
        let (_, offset, member) = members
            .into_iter()
            .find(|(n, ..)| *n == name)
            .expect("NIB member");
        (offset, member)
    }

    fn get_u(&self, name: &str) -> u32 {
        let (o, member) = self.field(name);
        match member {
            Member::U8 => u32::from(self.raw[o]),
            Member::U16 => u32::from(u16::from_le_bytes([self.raw[o], self.raw[o + 1]])),
            Member::U32 => u32::from_le_bytes(self.raw[o..o + 4].try_into().expect("4 bytes")),
            Member::Bytes(_) => unreachable!("not a number"),
        }
    }

    fn set_u(&mut self, name: &str, value: u32) {
        let (o, member) = self.field(name);
        match member {
            Member::U8 => self.raw[o] = u8::try_from(value).expect("8 bit member set from a u8"),
            Member::U16 => {
                let v = u16::try_from(value).expect("16 bit member set from a u16");
                self.raw[o..o + 2].copy_from_slice(&v.to_le_bytes());
            }
            Member::U32 => self.raw[o..o + 4].copy_from_slice(&value.to_le_bytes()),
            Member::Bytes(_) => unreachable!("not a number"),
        }
    }

    pub fn pan_id(&self) -> u16 {
        u16::try_from(self.get_u("nwkPanId")).expect("16 bit member")
    }
    pub fn set_pan_id(&mut self, v: u16) {
        self.set_u("nwkPanId", u32::from(v));
    }
    pub fn logical_channel(&self) -> u8 {
        u8::try_from(self.get_u("nwkLogicalChannel")).expect("8 bit member")
    }
    pub fn set_logical_channel(&mut self, v: u8) {
        self.set_u("nwkLogicalChannel", u32::from(v));
    }
    pub fn channel_list(&self) -> u32 {
        self.get_u("channelList")
    }
    pub fn set_channel_list(&mut self, v: u32) {
        self.set_u("channelList", v);
    }
    pub fn security_level(&self) -> u8 {
        u8::try_from(self.get_u("SecurityLevel")).expect("8 bit member")
    }
    pub fn set_security_level(&mut self, v: u8) {
        self.set_u("SecurityLevel", u32::from(v));
    }
    pub fn nwk_update_id(&self) -> u8 {
        u8::try_from(self.get_u("nwkUpdateId")).expect("8 bit member")
    }
    pub fn set_nwk_update_id(&mut self, v: u8) {
        self.set_u("nwkUpdateId", u32::from(v));
    }

    /// Extended PAN id in configuration order (NV stores it reversed, `uint8array-reversed`).
    pub fn extended_pan_id(&self) -> [u8; 8] {
        let (o, _) = self.field("extendedPANID");
        let mut v: [u8; 8] = self.raw[o..o + 8].try_into().expect("8 bytes");
        v.reverse();
        v
    }
    pub fn set_extended_pan_id(&mut self, v: [u8; 8]) {
        let (o, _) = self.field("extendedPANID");
        let mut r = v;
        r.reverse();
        self.raw[o..o + 8].copy_from_slice(&r);
    }
}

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
    fn nib_lengths_match_herdsman() {
        assert_eq!(layout(Alignment::Unaligned).1, 110);
        assert_eq!(layout(Alignment::Aligned).1, 116);
    }

    #[test]
    fn nib_fields_in_both_layouts() {
        for alignment in [Alignment::Unaligned, Alignment::Aligned] {
            let mut nib = Nib::parse(vec![0; layout(alignment).1]).unwrap();
            assert_eq!(nib.alignment(), alignment);
            nib.set_pan_id(0x1a62);
            nib.set_logical_channel(15);
            nib.set_channel_list(1 << 15);
            nib.set_extended_pan_id([1, 2, 3, 4, 5, 6, 7, 8]);
            nib.set_nwk_update_id(3);
            nib.set_security_level(5);
            assert_eq!(nib.pan_id(), 0x1a62);
            assert_eq!(nib.logical_channel(), 15);
            assert_eq!(nib.channel_list(), 1 << 15);
            assert_eq!(nib.extended_pan_id(), [1, 2, 3, 4, 5, 6, 7, 8]);
            assert_eq!((nib.nwk_update_id(), nib.security_level()), (3, 5));
            // stored reversed, as Z-Stack expects
            let (o, _) = nib.field("extendedPANID");
            assert_eq!(nib.raw()[o..o + 8], [8, 7, 6, 5, 4, 3, 2, 1]);
        }
        // aligned: 16-bit members on even offsets
        let aligned = Nib::parse(vec![0; 116]).unwrap();
        assert_eq!(aligned.field("TransactionPersistenceTime").0, 16);
        assert_eq!(
            Nib::parse(vec![0; 110])
                .unwrap()
                .field("TransactionPersistenceTime")
                .0,
            15
        );
        assert!(Nib::parse(vec![0; 50]).is_err());
    }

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
