//! The NIB (`nwkIB_t`): its layout and typed access to the members the startup logic uses.

use std::marker::PhantomData;

use anyhow::{Result, bail};

use super::Alignment;

#[derive(Debug, Clone, Copy)]
enum Member {
    U8,
    U16,
    U32,
    Bytes(usize),
}

impl Member {
    const fn size(self) -> usize {
        match self {
            Self::U8 => 1,
            Self::U16 => 2,
            Self::U32 => 4,
            Self::Bytes(n) => n,
        }
    }

    const fn same(self, other: Self) -> bool {
        match (self, other) {
            (Self::U8, Self::U8) | (Self::U16, Self::U16) | (Self::U32, Self::U32) => true,
            (Self::Bytes(a), Self::Bytes(b)) => a == b,
            _ => false,
        }
    }

    /// 16 and 32 bit members start on even offsets in the aligned layout.
    const fn aligned(self) -> bool {
        matches!(self, Self::U16 | Self::U32)
    }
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

/// The offset of member `index` (`NIB_LAYOUT.len()`: the total length; herdsman `Struct`
/// serialization).
const fn offset(index: usize, alignment: Alignment) -> usize {
    let aligned = matches!(alignment, Alignment::Aligned);
    let mut offset = 0;
    let mut i = 0;
    while i < index {
        offset += NIB_LAYOUT[i].1.size();
        i += 1;
        let next_aligned = if i < NIB_LAYOUT.len() {
            NIB_LAYOUT[i].1.aligned()
        } else {
            // the length is padded to even
            true
        };
        if aligned && next_aligned {
            offset += offset % 2;
        }
    }
    offset
}

/// The length of the NIB in a layout.
const fn nib_len(alignment: Alignment) -> usize {
    offset(NIB_LAYOUT.len(), alignment)
}

const fn str_eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

/// A value type of NIB members (little endian).
trait NibValue: Sized {
    const MEMBER: Member;
    fn read(raw: &[u8]) -> Self;
    fn write(&self, raw: &mut [u8]);
}

macro_rules! nib_int {
    ($($t:ty => $member:ident),*) => {$(
        impl NibValue for $t {
            const MEMBER: Member = Member::$member;
            fn read(raw: &[u8]) -> Self {
                let mut b = [0; size_of::<$t>()];
                b.copy_from_slice(&raw[..size_of::<$t>()]);
                Self::from_le_bytes(b)
            }
            fn write(&self, raw: &mut [u8]) {
                raw[..size_of::<$t>()].copy_from_slice(&self.to_le_bytes());
            }
        }
    )*};
}
nib_int!(u8 => U8, u16 => U16, u32 => U32);

impl NibValue for [u8; 8] {
    const MEMBER: Member = Member::Bytes(8);
    fn read(raw: &[u8]) -> Self {
        let mut b = [0; 8];
        b.copy_from_slice(&raw[..8]);
        b
    }
    fn write(&self, raw: &mut [u8]) {
        raw[..8].copy_from_slice(self);
    }
}

/// A NIB member of type `T`, found by its herdsman name. Used in `const` items, so an unknown
/// name or a type that does not match [`NIB_LAYOUT`] is a compile error.
#[derive(Clone, Copy)]
struct Field<T> {
    index: usize,
    value: PhantomData<T>,
}

impl<T: NibValue> Field<T> {
    const fn named(name: &str) -> Self {
        let mut i = 0;
        while i < NIB_LAYOUT.len() {
            if str_eq(NIB_LAYOUT[i].0, name) {
                assert!(
                    NIB_LAYOUT[i].1.same(T::MEMBER),
                    "the NIB member has another type"
                );
                return Self {
                    index: i,
                    value: PhantomData,
                };
            }
            i += 1;
        }
        panic!("no such NIB member");
    }
}

const PAN_ID: Field<u16> = Field::named("nwkPanId");
const LOGICAL_CHANNEL: Field<u8> = Field::named("nwkLogicalChannel");
const CHANNEL_LIST: Field<u32> = Field::named("channelList");
const SECURITY_LEVEL: Field<u8> = Field::named("SecurityLevel");
const NWK_UPDATE_ID: Field<u8> = Field::named("nwkUpdateId");
const EXTENDED_PAN_ID: Field<[u8; 8]> = Field::named("extendedPANID");

/// The NIB as raw NV bytes with typed access to the members the startup logic uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Nib {
    raw: Vec<u8>,
    alignment: Alignment,
}

impl Nib {
    /// Wraps the NV item; its length decides the layout (like herdsman's `Struct.build`).
    pub fn parse(raw: Vec<u8>) -> Result<Self> {
        let alignment = [Alignment::Unaligned, Alignment::Aligned]
            .into_iter()
            .find(|a| raw.len() == nib_len(*a));
        let Some(alignment) = alignment else {
            bail!(
                "unexpected NIB length {} (expected {} or {})",
                raw.len(),
                nib_len(Alignment::Unaligned),
                nib_len(Alignment::Aligned)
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

    fn offset<T>(&self, field: Field<T>) -> usize {
        offset(field.index, self.alignment)
    }

    /// In bounds: [`Nib::parse`] checked the length against the layout.
    fn get<T: NibValue>(&self, field: Field<T>) -> T {
        T::read(&self.raw[self.offset(field)..])
    }

    fn set<T: NibValue>(&mut self, field: Field<T>, value: &T) {
        let o = self.offset(field);
        value.write(&mut self.raw[o..]);
    }

    pub fn pan_id(&self) -> u16 {
        self.get(PAN_ID)
    }
    pub fn set_pan_id(&mut self, v: u16) {
        self.set(PAN_ID, &v);
    }
    pub fn logical_channel(&self) -> u8 {
        self.get(LOGICAL_CHANNEL)
    }
    pub fn set_logical_channel(&mut self, v: u8) {
        self.set(LOGICAL_CHANNEL, &v);
    }
    pub fn channel_list(&self) -> u32 {
        self.get(CHANNEL_LIST)
    }
    pub fn set_channel_list(&mut self, v: u32) {
        self.set(CHANNEL_LIST, &v);
    }
    pub fn security_level(&self) -> u8 {
        self.get(SECURITY_LEVEL)
    }
    pub fn set_security_level(&mut self, v: u8) {
        self.set(SECURITY_LEVEL, &v);
    }
    pub fn nwk_update_id(&self) -> u8 {
        self.get(NWK_UPDATE_ID)
    }
    pub fn set_nwk_update_id(&mut self, v: u8) {
        self.set(NWK_UPDATE_ID, &v);
    }

    /// Extended PAN id in configuration order (NV stores it reversed, `uint8array-reversed`).
    pub fn extended_pan_id(&self) -> [u8; 8] {
        let mut v = self.get(EXTENDED_PAN_ID);
        v.reverse();
        v
    }
    pub fn set_extended_pan_id(&mut self, mut v: [u8; 8]) {
        v.reverse();
        self.set(EXTENDED_PAN_ID, &v);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nib_lengths_match_herdsman() {
        assert_eq!(nib_len(Alignment::Unaligned), 110);
        assert_eq!(nib_len(Alignment::Aligned), 116);
    }

    #[test]
    fn nib_fields_in_both_layouts() {
        for alignment in [Alignment::Unaligned, Alignment::Aligned] {
            let mut nib = Nib::parse(vec![0; nib_len(alignment)]).unwrap();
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
            let o = nib.offset(EXTENDED_PAN_ID);
            assert_eq!(nib.raw()[o..o + 8], [8, 7, 6, 5, 4, 3, 2, 1]);
        }
        // aligned: 16-bit members on even offsets
        const PERSISTENCE: Field<u16> = Field::named("TransactionPersistenceTime");
        assert_eq!(offset(PERSISTENCE.index, Alignment::Aligned), 16);
        assert_eq!(offset(PERSISTENCE.index, Alignment::Unaligned), 15);
        assert!(Nib::parse(vec![0; 50]).is_err());
    }
}
