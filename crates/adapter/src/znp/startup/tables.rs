//! The device tables of Z-Stack (zigbee-herdsman `AdapterBackup`): the address manager, the
//! security manager, the APS link key data and the TCLK tables, read for the backup
//! (`createBackup`: each device with its link key) and written on a restore (`restoreBackup`).
//! Extended tables on Z-Stack 3.x.0, items on 3.0.x; Z-Stack 1.2 has only the address manager.

use anyhow::{Context, Result, bail};
use zigbee_znp::client::Znp;
use zigbee_znp::ids::product;

use super::nv::tables::{
    ADDRMGR_USER_ASSOC, ADDRMGR_USER_SECURITY, AUTHENTICATED_CBCK, AddrMgrEntry, ApsKeyData,
    SecMgrEntry, TclkEntry, derived_key, parse_sec_mgr_table, sec_mgr_table, seed_shift,
};
use super::nv::{self, Alignment, item};
use crate::backup::{BackupDevice, LinkKey};

/// herdsman's legacy table sizes: the most items `readTable` looks at.
const LEGACY_APS_KEY_DATA_MAX: u16 = 255;
const LEGACY_TCLK_MAX: u16 = 239;
/// `NULL_NODE_ID`, `INVALID_NODE_ADDR`: no network address.
const NO_NWK: [u16; 2] = [0xffff, 0xfffe];
/// herdsman adds this to the frame counters it restores.
const COUNTER_MARGIN: u32 = 2500;

/// The tables of one adapter, every entry (used or free) in its place.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct DeviceTables {
    pub addr_mgr: Vec<AddrMgrEntry>,
    pub sec_mgr: Vec<SecMgrEntry>,
    pub aps_key_data: Vec<ApsKeyData>,
    pub tclk: Vec<TclkEntry>,
}

/// The entries of an extended table (3.x.0), read until the first missing sub id.
pub(super) async fn ex_table(znp: &Znp, id: u16, what: &str) -> Result<Vec<Vec<u8>>> {
    let mut out = vec![];
    for sub in 0..=u16::MAX {
        match znp.nv_ex_read(nv::ex::SYSID_ZSTACK, id, sub).await {
            Ok(Some(entry)) => out.push(entry),
            Ok(None) => break,
            Err(e) => return Err(e).with_context(|| format!("reading the {what} table")),
        }
    }
    Ok(out)
}

/// The entries of a legacy table (3.0.x): items from `start`, until the first missing one.
pub(super) async fn legacy_table(znp: &Znp, start: u16, max: u16) -> Result<Vec<Vec<u8>>> {
    let mut out = vec![];
    for i in 0..max {
        match nv::read(znp, start + i).await? {
            Some(entry) => out.push(entry),
            None => break,
        }
    }
    Ok(out)
}

fn parsed<T>(raw: &[Vec<u8>], parse: fn(&[u8]) -> Option<T>, what: &str) -> Result<Vec<T>> {
    raw.iter()
        .map(|e| {
            parse(e).with_context(|| format!("an entry of the {what} table of {} bytes", e.len()))
        })
        .collect()
}

impl DeviceTables {
    /// herdsman `getAddressManagerTable`, `getSecurityManagerTable`, `getApsLinkKeyDataTable`,
    /// `getTclkTable`.
    pub(super) async fn read(znp: &Znp, product: u8, alignment: Alignment) -> Result<Self> {
        let addr_mgr = if product == product::ZSTACK_3X0 {
            let raw = ex_table(znp, nv::ex::ADDRMGR, "address manager").await?;
            parsed(&raw, AddrMgrEntry::parse, "address manager")?
        } else {
            let raw = nv::read(znp, item::ADDRMGR).await?.unwrap_or_default();
            let len = AddrMgrEntry::len(alignment);
            if raw.len() % len != 0 {
                bail!(
                    "the address manager table of {} bytes has no {len} byte entries",
                    raw.len()
                );
            }
            let raw: Vec<Vec<u8>> = raw.chunks_exact(len).map(<[u8]>::to_vec).collect();
            parsed(&raw, AddrMgrEntry::parse, "address manager")?
        };
        if product == product::ZSTACK_12 {
            return Ok(Self {
                addr_mgr,
                ..Self::default()
            });
        }
        let sec_mgr = match nv::read(znp, item::APS_LINK_KEY_TABLE).await? {
            Some(raw) => parse_sec_mgr_table(&raw, alignment)
                .context("the security manager table doesn't fit its entries")?,
            None => vec![],
        };
        let (aps_key_data, tclk) = if product == product::ZSTACK_3X0 {
            (
                ex_table(znp, nv::ex::APS_KEY_DATA_TABLE, "APS link key data").await?,
                ex_table(znp, nv::ex::TCLK_TABLE, "TCLK").await?,
            )
        } else {
            (
                legacy_table(znp, item::APS_LINK_KEY_DATA_START, LEGACY_APS_KEY_DATA_MAX).await?,
                legacy_table(znp, item::LEGACY_TCLK_TABLE_START, LEGACY_TCLK_MAX).await?,
            )
        };
        Ok(Self {
            addr_mgr,
            sec_mgr,
            aps_key_data: parsed(&aps_key_data, ApsKeyData::parse, "APS link key data")?,
            tclk: parsed(&tclk, TclkEntry::parse, "TCLK")?,
        })
    }

    /// herdsman `writeTable` / `writeItem` of each table, every entry.
    pub(super) async fn write(&self, znp: &Znp, product: u8, alignment: Alignment) -> Result<()> {
        let ex = product == product::ZSTACK_3X0;
        let addr_mgr: Vec<Vec<u8>> = self
            .addr_mgr
            .iter()
            .map(|e| e.serialize(alignment))
            .collect();
        if ex {
            write_ex_table(znp, nv::ex::ADDRMGR, &addr_mgr, "address manager").await?;
        } else {
            nv::write(znp, item::ADDRMGR, &addr_mgr.concat()).await?;
        }
        let sec_mgr = sec_mgr_table(&self.sec_mgr, alignment);
        nv::write(znp, item::APS_LINK_KEY_TABLE, &sec_mgr).await?;
        let keys: Vec<Vec<u8>> = self
            .aps_key_data
            .iter()
            .map(|e| e.serialize(alignment))
            .collect();
        let tclk: Vec<Vec<u8>> = self.tclk.iter().map(|e| e.serialize(alignment)).collect();
        if ex {
            write_ex_table(znp, nv::ex::APS_KEY_DATA_TABLE, &keys, "APS link key data").await?;
            write_ex_table(znp, nv::ex::TCLK_TABLE, &tclk, "TCLK").await
        } else {
            write_legacy_table(znp, item::APS_LINK_KEY_DATA_START, &keys).await?;
            write_legacy_table(znp, item::LEGACY_TCLK_TABLE_START, &tclk).await
        }
    }

    /// herdsman `createBackup` `devices`: the address manager entries of associated or secured
    /// devices, with the link key of their security manager entry or derived from `seed`.
    pub(super) fn devices(&self, product: u8, seed: Option<&[u8; 16]>) -> Vec<BackupDevice> {
        let used = |ame: &&AddrMgrEntry| {
            ame.is_set() && ame.user & (ADDRMGR_USER_ASSOC | ADDRMGR_USER_SECURITY) != 0
        };
        (self.addr_mgr.iter().enumerate())
            .filter(|(_, ame)| used(ame))
            .map(|(ami, ame)| BackupDevice {
                ieee: ame.ext,
                nwk: (!NO_NWK.contains(&ame.nwk)).then_some(ame.nwk),
                is_child: ame.user & ADDRMGR_USER_ASSOC != 0,
                link_key: self.link_key(ami, ame, product, seed),
            })
            .collect()
    }

    fn link_key(
        &self,
        ami: usize,
        ame: &AddrMgrEntry,
        product: u8,
        seed: Option<&[u8; 16]>,
    ) -> Option<LinkKey> {
        let sme = (self.sec_mgr.iter()).find(|e| e.is_used() && usize::from(e.ami) == ami);
        if let Some(sme) = sme {
            let index = if product == product::ZSTACK_30X {
                sme.key_nv_id.checked_sub(item::APS_LINK_KEY_DATA_START)?
            } else {
                sme.key_nv_id
            };
            let data = self
                .aps_key_data
                .get(usize::from(index))
                .filter(|d| d.is_used())?;
            return Some(LinkKey {
                key: data.key,
                rx_counter: data.rx_counter,
                tx_counter: data.tx_counter,
            });
        }
        let tclk = self.tclk.iter().find(|e| e.is_used() && e.ext == ame.ext)?;
        Some(LinkKey {
            key: derived_key(seed?, tclk.seed_shift, ame.ext),
            rx_counter: tclk.rx_counter,
            tx_counter: tclk.tx_counter,
        })
    }

    /// herdsman `restoreBackup`: tables as large as `current`'s holding `devices` (the
    /// children, and the devices with a link key): a key that derives from `seed` goes to the
    /// TCLK table, any other to the APS link key data and security manager tables.
    pub(super) fn restored(
        current: &Self,
        devices: &[BackupDevice],
        seed: Option<&[u8; 16]>,
        product: u8,
    ) -> Result<Self> {
        let mut t = Self {
            addr_mgr: vec![AddrMgrEntry::default(); current.addr_mgr.len()],
            sec_mgr: vec![SecMgrEntry::default(); current.sec_mgr.len()],
            aps_key_data: vec![ApsKeyData::default(); current.aps_key_data.len()],
            tclk: vec![TclkEntry::default(); current.tclk.len()],
        };
        for device in devices
            .iter()
            .filter(|d| d.is_child || d.link_key.is_some())
        {
            let ami = free(&t.addr_mgr, |e| !e.is_set(), "address manager")?;
            let mut user = if device.is_child {
                ADDRMGR_USER_ASSOC
            } else {
                0
            };
            if let Some(key) = &device.link_key {
                user |= ADDRMGR_USER_SECURITY;
                t.restore_key(ami, device.ieee, key, seed, product)?;
            }
            t.addr_mgr[ami] = AddrMgrEntry {
                user,
                nwk: device.nwk.unwrap_or(0xffff),
                ext: device.ieee,
            };
        }
        Ok(t)
    }

    fn restore_key(
        &mut self,
        ami: usize,
        ieee: [u8; 8],
        key: &LinkKey,
        seed: Option<&[u8; 16]>,
        product: u8,
    ) -> Result<()> {
        let tx_counter = key.tx_counter.saturating_add(COUNTER_MARGIN);
        if let Some(shift) = seed.and_then(|s| seed_shift(s, &key.key, ieee)) {
            let i = free(&self.tclk, |e| !e.is_used(), "tclk")?;
            self.tclk[i] = TclkEntry {
                tx_counter,
                rx_counter: key.rx_counter,
                ext: ieee,
                key_attributes: 2,
                key_type: 0,
                seed_shift: shift,
            };
            tracing::debug!(
                "recovered the link key of {} using the tclk seed",
                hex::encode(ieee)
            );
            return Ok(());
        }
        let data = free(&self.aps_key_data, |e| !e.is_used(), "aps link key data")?;
        self.aps_key_data[data] = ApsKeyData {
            key: key.key,
            tx_counter,
            rx_counter: key.rx_counter,
        };
        let sme = free(&self.sec_mgr, |e| !e.is_used(), "security manager")?;
        let data = u16::try_from(data).context("APS link key data index")?;
        self.sec_mgr[sme] = SecMgrEntry {
            ami: u16::try_from(ami).context("address manager index")?,
            key_nv_id: if product == product::ZSTACK_3X0 {
                data
            } else {
                item::APS_LINK_KEY_DATA_START + data
            },
            authentication: AUTHENTICATED_CBCK,
        };
        tracing::debug!(
            "recovered the link key of {} using the aps key data table",
            hex::encode(ieee)
        );
        Ok(())
    }
}

/// herdsman `getNextFree`, with its error for a full table.
fn free<T>(table: &[T], is_free: impl Fn(&T) -> bool, what: &str) -> Result<usize> {
    table.iter().position(is_free).with_context(|| {
        format!(
            "target adapter {what} table size insufficient (size={})",
            table.len()
        )
    })
}

async fn write_ex_table(znp: &Znp, id: u16, entries: &[Vec<u8>], what: &str) -> Result<()> {
    for (sub, entry) in entries.iter().enumerate() {
        let sub = u16::try_from(sub).context("table index")?;
        znp.nv_ex_write(nv::ex::SYSID_ZSTACK, id, sub, entry)
            .await
            .with_context(|| format!("writing the {what} table"))?;
    }
    Ok(())
}

async fn write_legacy_table(znp: &Znp, start: u16, entries: &[Vec<u8>]) -> Result<()> {
    for (i, entry) in entries.iter().enumerate() {
        nv::write(znp, start + u16::try_from(i).context("table index")?, entry).await?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
