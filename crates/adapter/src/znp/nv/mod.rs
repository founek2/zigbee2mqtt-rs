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
pub use zigbee_znp::ids::nv as item;
/// Extended NV (Z-Stack 3.x.0): system id and table ids.
pub use zigbee_znp::ids::nv_ex as ex;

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

pub mod tables;

/// `nwkKeyDesc`: key sequence number + key (17 bytes in both layouts).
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
}
