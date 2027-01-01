//! The Z-Stack tables of the devices and their link keys (zigbee-herdsman `structs/entries`):
//! the address manager, the security manager, the APS link key data and the trust center link
//! key (TCLK) tables. Pure: reading and writing them is in `startup/tables.rs`.
//!
//! An entry is "unaligned" (packed) or "aligned" (16 and 32-bit members on even offsets, the
//! length padded to even), as herdsman's `Struct` lays it out. Multi-byte numbers are little
//! endian; IEEE addresses are kept big endian here and stored reversed (`uint8array-reversed`).

use super::Alignment;

/// A member of an entry, in the order herdsman's `Struct` declares them.
#[derive(Clone, Copy)]
enum Member {
    U8,
    U16,
    U32,
    Bytes(usize),
}

/// The members of an entry and the byte that fills its alignment gaps.
struct Layout {
    members: &'static [Member],
    padding: u8,
}

impl Layout {
    /// herdsman `Struct.getLength` / `serialize`: the offset of each member, and the length.
    fn offsets(&self, alignment: Alignment) -> (Vec<usize>, usize) {
        let aligned = alignment == Alignment::Aligned;
        let mut offset = 0;
        let mut offsets = Vec::with_capacity(self.members.len());
        for member in self.members {
            if aligned && matches!(member, Member::U16 | Member::U32) {
                offset += offset % 2;
            }
            offsets.push(offset);
            offset += match member {
                Member::U8 => 1,
                Member::U16 => 2,
                Member::U32 => 4,
                Member::Bytes(n) => *n,
            };
        }
        if aligned {
            offset += offset % 2;
        }
        (offsets, offset)
    }

    /// herdsman `Struct.build`: the layout is told by the length.
    fn alignment_of(&self, len: usize) -> Option<Alignment> {
        [Alignment::Unaligned, Alignment::Aligned]
            .into_iter()
            .find(|a| self.offsets(*a).1 == len)
    }

    /// The members of `raw`, each as its bytes.
    fn fields<'a>(&self, raw: &'a [u8]) -> Option<Vec<&'a [u8]>> {
        let (offsets, _) = self.offsets(self.alignment_of(raw.len())?);
        let len = |m: &Member| match m {
            Member::U8 => 1,
            Member::U16 => 2,
            Member::U32 => 4,
            Member::Bytes(n) => *n,
        };
        (self.members.iter().zip(offsets))
            .map(|(m, at)| raw.get(at..at + len(m)))
            .collect()
    }

    /// The entry of `values` (each member's bytes, in order).
    fn serialize(&self, values: &[&[u8]], alignment: Alignment) -> Vec<u8> {
        let (offsets, len) = self.offsets(alignment);
        let mut out = vec![self.padding; len];
        for (value, at) in values.iter().zip(offsets) {
            if let Some(slot) = out.get_mut(at..at + value.len()) {
                slot.copy_from_slice(value);
            }
        }
        out
    }
}

fn u16_of(b: &[u8]) -> u16 {
    u16::from_le_bytes(b.try_into().unwrap_or_default())
}

fn u32_of(b: &[u8]) -> u32 {
    u32::from_le_bytes(b.try_into().unwrap_or_default())
}

/// An IEEE address stored reversed, as big endian.
fn ieee_of(b: &[u8]) -> [u8; 8] {
    let mut ieee: [u8; 8] = b.try_into().unwrap_or_default();
    ieee.reverse();
    ieee
}

fn reversed(ieee: [u8; 8]) -> [u8; 8] {
    let mut r = ieee;
    r.reverse();
    r
}

/// `AddressManagerUser` flags.
pub const ADDRMGR_USER_ASSOC: u8 = 0x01;
pub const ADDRMGR_USER_SECURITY: u8 = 0x02;

const ADDR_MGR: Layout = Layout {
    members: &[Member::U8, Member::U16, Member::Bytes(8)],
    padding: 0xff,
};

/// An address manager entry (`AddrMgrEntry_t`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AddrMgrEntry {
    pub user: u8,
    pub nwk: u16,
    /// Big endian.
    pub ext: [u8; 8],
}

impl AddrMgrEntry {
    pub fn parse(raw: &[u8]) -> Option<Self> {
        let f = ADDR_MGR.fields(raw)?;
        Some(Self {
            user: f[0][0],
            nwk: u16_of(f[1]),
            ext: ieee_of(f[2]),
        })
    }

    pub fn serialize(&self, alignment: Alignment) -> Vec<u8> {
        let values: [&[u8]; 3] = [&[self.user], &self.nwk.to_le_bytes(), &reversed(self.ext)];
        ADDR_MGR.serialize(&values, alignment)
    }

    /// herdsman `isSet`.
    pub fn is_set(&self) -> bool {
        self.user != 0 && self.ext != [0; 8] && self.ext != [0xff; 8]
    }

    pub fn len(alignment: Alignment) -> usize {
        ADDR_MGR.offsets(alignment).1
    }
}

const SEC_MGR: Layout = Layout {
    members: &[Member::U16, Member::U16, Member::U8],
    padding: 0,
};

/// `ZDSecMgr_Authenticated_CBCK`.
pub const AUTHENTICATED_CBCK: u8 = 1;

/// A security manager entry (`ZDSecMgrEntry_t`): the address manager entry `ami` uses the APS
/// link key data entry `key_nv_id`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SecMgrEntry {
    pub ami: u16,
    pub key_nv_id: u16,
    pub authentication: u8,
}

impl Default for SecMgrEntry {
    /// herdsman's default `feff000000`.
    fn default() -> Self {
        Self {
            ami: 0xfffe,
            key_nv_id: 0,
            authentication: 0,
        }
    }
}

impl SecMgrEntry {
    pub fn parse(raw: &[u8]) -> Option<Self> {
        let f = SEC_MGR.fields(raw)?;
        Some(Self {
            ami: u16_of(f[0]),
            key_nv_id: u16_of(f[1]),
            authentication: f[2][0],
        })
    }

    pub fn serialize(&self, alignment: Alignment) -> Vec<u8> {
        let values: [&[u8]; 3] = [
            &self.ami.to_le_bytes(),
            &self.key_nv_id.to_le_bytes(),
            &[self.authentication],
        ];
        SEC_MGR.serialize(&values, alignment)
    }

    /// herdsman `securityManagerTable` occupancy.
    pub fn is_used(&self) -> bool {
        !matches!(self.ami, 0xfffe | 0xffff) && !(self.ami == 0 && self.authentication == 0)
    }

    fn len(alignment: Alignment) -> usize {
        SEC_MGR.offsets(alignment).1
    }
}

/// The security manager table, one NV item: the number of used entries (u16), then the
/// entries. `None` when its length doesn't fit `alignment`.
pub fn parse_sec_mgr_table(raw: &[u8], alignment: Alignment) -> Option<Vec<SecMgrEntry>> {
    let entries = raw.get(2..)?;
    let len = SecMgrEntry::len(alignment);
    if entries.len() % len != 0 {
        return None;
    }
    entries.chunks_exact(len).map(SecMgrEntry::parse).collect()
}

pub fn sec_mgr_table(entries: &[SecMgrEntry], alignment: Alignment) -> Vec<u8> {
    let used = entries.iter().filter(|e| e.is_used()).count();
    let mut out = u16::try_from(used)
        .unwrap_or(u16::MAX)
        .to_le_bytes()
        .to_vec();
    for e in entries {
        out.extend(e.serialize(alignment));
    }
    out
}

const APS_KEY_DATA: Layout = Layout {
    members: &[Member::Bytes(16), Member::U32, Member::U32],
    padding: 0,
};

/// An APS link key data entry (`APSME_LinkKeyData_t`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ApsKeyData {
    pub key: [u8; 16],
    pub tx_counter: u32,
    pub rx_counter: u32,
}

impl ApsKeyData {
    pub fn parse(raw: &[u8]) -> Option<Self> {
        let f = APS_KEY_DATA.fields(raw)?;
        Some(Self {
            key: f[0].try_into().ok()?,
            tx_counter: u32_of(f[1]),
            rx_counter: u32_of(f[2]),
        })
    }

    pub fn serialize(&self, alignment: Alignment) -> Vec<u8> {
        let values: [&[u8]; 3] = [
            &self.key,
            &self.tx_counter.to_le_bytes(),
            &self.rx_counter.to_le_bytes(),
        ];
        APS_KEY_DATA.serialize(&values, alignment)
    }

    pub fn is_used(&self) -> bool {
        self.key != [0; 16]
    }
}

const TCLK: Layout = Layout {
    members: &[
        Member::U32,
        Member::U32,
        Member::Bytes(8),
        Member::U8,
        Member::U8,
        Member::U8,
    ],
    padding: 0,
};

/// A trust center link key entry (`APSME_TCLKDevEntry_t`): the device's key is derived from the
/// TCLK seed, rotated by `seed_shift`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TclkEntry {
    pub tx_counter: u32,
    pub rx_counter: u32,
    /// Big endian.
    pub ext: [u8; 8],
    pub key_attributes: u8,
    pub key_type: u8,
    pub seed_shift: u8,
}

impl TclkEntry {
    pub fn parse(raw: &[u8]) -> Option<Self> {
        let f = TCLK.fields(raw)?;
        Some(Self {
            tx_counter: u32_of(f[0]),
            rx_counter: u32_of(f[1]),
            ext: ieee_of(f[2]),
            key_attributes: f[3][0],
            key_type: f[4][0],
            seed_shift: f[5][0],
        })
    }

    pub fn serialize(&self, alignment: Alignment) -> Vec<u8> {
        let values: [&[u8]; 6] = [
            &self.tx_counter.to_le_bytes(),
            &self.rx_counter.to_le_bytes(),
            &reversed(self.ext),
            &[self.key_attributes],
            &[self.key_type],
            &[self.seed_shift],
        ];
        TCLK.serialize(&values, alignment)
    }

    pub fn is_used(&self) -> bool {
        self.ext != [0; 8]
    }
}

/// herdsman `createBackup`: the key of `ieee` (big endian) derived from the TCLK `seed` rotated
/// left by `shift`, XORed with the reversed address repeated.
pub fn derived_key(seed: &[u8; 16], shift: u8, ieee: [u8; 8]) -> [u8; 16] {
    let mut rotated = *seed;
    // `seed.subarray(shift)` is empty beyond the seed: no rotation
    rotated.rotate_left(usize::from(shift).min(16) % 16);
    let ext = reversed(ieee);
    std::array::from_fn(|i| rotated[i] ^ ext[i % 8])
}

/// herdsman `restoreBackup`: the shift of `seed` that derives `key` for `ieee`, if any.
pub fn seed_shift(seed: &[u8; 16], key: &[u8; 16], ieee: [u8; 8]) -> Option<u8> {
    (0..16u8).find(|shift| derived_key(seed, *shift, ieee) == *key)
}

#[cfg(test)]
mod tests;
