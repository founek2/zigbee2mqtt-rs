//! Non-volatile memory. The items behave as Z-Stack's do where the host relies on them:
//! configuration items are inputs to formation, `EXTADDR` takes effect at the next reset, and
//! the NIB and the network key, link key seed and frame counter items read and write the stored
//! network.

use zigbee_primitives::wire::Writer;
use zigbee_primitives::{ExtPanId, Ieee, Key};
use zigbee_znp::ids::{nv, nv_ex, product, startup_option, state, status};

use super::ZnpFront;
use crate::mesh::{Mesh, SimNetwork};

/// Extended items are read by (system, item, sub-item).
pub(super) type ExId = (u8, u16, u16);

const SEC_MATERIAL: ExId = (nv_ex::SYSID_ZSTACK, nv_ex::NWK_SEC_MATERIAL_TABLE, 0);

/// Entries of the device tables of a new stick (Z-Stack builds choose their own; the host reads
/// the sizes): the address manager, and the security manager, APS link key data and TCLK tables.
const ADDRESS_ENTRIES: u16 = 16;
const KEY_ENTRIES: u16 = 8;
/// An unused security manager entry: no address manager entry (0xfffe).
const FREE_SEC_MGR: [u8; 5] = [0xfe, 0xff, 0, 0, 0];

/// Where the network information base (`nwkIB_t`) keeps what the simulator knows. The compiler
/// for the CC2652 aligns 16 and 32 bit members to even offsets, the one for the CC2531 doesn't.
struct NibLayout {
    size: usize,
    /// nwkDevAddress, nwkLogicalChannel, nwkCoordAddress
    channel: usize,
    /// nwkCoordExtAddress, followed by nwkPanId and nwkState
    coordinator: usize,
    channel_list: usize,
    extended_pan_id: usize,
    update_id: usize,
}

const ALIGNED: NibLayout = NibLayout {
    size: 116,
    channel: 24,
    coordinator: 28,
    channel_list: 40,
    extended_pan_id: 57,
    update_id: 114,
};
const PACKED: NibLayout = NibLayout {
    size: 110,
    channel: 22,
    coordinator: 25,
    channel_list: 36,
    extended_pan_id: 53,
    update_id: 109,
};
/// SecurityLevel: encryption with a 32 bit integrity code.
const SECURITY_LEVEL: (usize, u8) = (12, 5);

fn put(item: &mut [u8], at: usize, value: &[u8]) {
    if let Some(slot) = item.get_mut(at..at + value.len()) {
        slot.copy_from_slice(value);
    }
}

pub(super) fn array<const N: usize>(item: &[u8], at: usize) -> Option<[u8; N]> {
    item.get(at..at + N)?.try_into().ok()
}

/// `item` with `value` written at `offset`.
fn written(mut item: Vec<u8>, offset: usize, value: &[u8]) -> Vec<u8> {
    let size = item.len().max(offset + value.len());
    item.resize(size, 0);
    put(&mut item, offset, value);
    item
}

impl NibLayout {
    fn write(&self, n: &SimNetwork, coordinator: Ieee) -> Vec<u8> {
        let mut nib = vec![0; self.size];
        put(&mut nib, SECURITY_LEVEL.0, &[SECURITY_LEVEL.1]);
        put(&mut nib, self.channel, &[n.channel]);
        put(&mut nib, self.coordinator, &coordinator.to_le_bytes());
        put(&mut nib, self.coordinator + 8, &n.pan_id.to_le_bytes());
        put(&mut nib, self.coordinator + 10, &[state::ZB_COORD]);
        put(&mut nib, self.channel_list, &n.channel_mask.to_le_bytes());
        let extended = n.extended_pan_id.to_le_bytes();
        put(&mut nib, self.extended_pan_id, &extended);
        put(&mut nib, self.update_id, &[n.nwk_update_id]);
        nib
    }

    fn apply(&self, n: &mut SimNetwork, nib: &[u8]) -> Option<()> {
        [n.channel] = array(nib, self.channel)?;
        n.pan_id = u16::from_le_bytes(array(nib, self.coordinator + 8)?);
        n.channel_mask = u32::from_le_bytes(array(nib, self.channel_list)?);
        n.extended_pan_id = ExtPanId::from_le_bytes(array(nib, self.extended_pan_id)?);
        [n.nwk_update_id] = array(nib, self.update_id)?;
        Some(())
    }
}

fn sec_material(n: &SimNetwork) -> Vec<u8> {
    let mut v = Vec::new();
    v.put_u32(n.frame_counter);
    v.put_ext_pan_id(n.extended_pan_id);
    v
}

fn apply_sec_material(n: &mut SimNetwork, item: &[u8]) {
    if let Some(counter) = array(item, 0) {
        n.frame_counter = u32::from_le_bytes(counter);
    }
}

fn key_info(n: &SimNetwork) -> Vec<u8> {
    let mut v = vec![n.key_sequence];
    v.put_key(&n.network_key);
    v
}

impl ZnpFront {
    fn nib_layout(&self) -> &'static NibLayout {
        if self.product == product::ZSTACK_3X0 {
            &ALIGNED
        } else {
            &PACKED
        }
    }

    /// The network's frame counter is an item of its own in Z-Stack 3.0.x.
    fn is_sec_material(&self, id: u16) -> bool {
        id == nv::LEGACY_NWK_SEC_MATERIAL_TABLE_START && self.product == product::ZSTACK_30X
    }

    pub(super) fn item(&self, mesh: &Mesh, id: u16) -> Option<Vec<u8>> {
        match (id, &mesh.network) {
            (nv::EXTADDR, _) => {
                let ieee = self.extaddr_pending.unwrap_or_else(|| mesh.ieee());
                Some(ieee.to_le_bytes().to_vec())
            }
            (nv::NIB, Some(n)) => Some(self.nib_layout().write(n, mesh.ieee())),
            (nv::NWK_ACTIVE_KEY_INFO, Some(n)) => Some(key_info(n)),
            // the stack stores the key twice when it forms a network
            (nv::NWK_ALTERN_KEY_INFO, Some(n)) => {
                Some(self.nv.get(&id).cloned().unwrap_or_else(|| key_info(n)))
            }
            (nv::TCLK_SEED, Some(n)) => Some(n.tc_root.0.to_vec()),
            (_, Some(n)) if self.is_sec_material(id) => Some(sec_material(n)),
            _ => self.nv.get(&id).cloned(),
        }
    }

    pub(super) fn write_item(&mut self, mesh: &mut Mesh, id: u16, offset: usize, value: &[u8]) {
        let item = written(self.item(mesh, id).unwrap_or_default(), offset, value);
        let layout = self.nib_layout();
        let is_sec_material = self.is_sec_material(id);
        match (id, mesh.network.as_mut()) {
            (nv::EXTADDR, _) => {
                let ieee = array(&item, 0).map(Ieee::from_le_bytes);
                self.extaddr_pending = ieee.or(self.extaddr_pending);
            }
            (nv::NIB, Some(n)) => {
                if layout.apply(n, &item).is_none() {
                    tracing::debug!("sim: the NIB is too short");
                }
            }
            (nv::NWK_ACTIVE_KEY_INFO, Some(n)) => {
                if let (Some(sequence), Some(key)) = (item.first(), array(&item, 1)) {
                    n.key_sequence = *sequence;
                    n.network_key = Key(key);
                }
            }
            (nv::TCLK_SEED, Some(n)) => {
                n.tc_root = array(&item, 0).map_or(n.tc_root, Key);
            }
            (_, Some(n)) if is_sec_material => apply_sec_material(n, &item),
            _ => {
                self.nv.insert(id, item);
            }
        }
    }

    pub(super) fn ex_item(&self, mesh: &Mesh, id: ExId) -> Option<Vec<u8>> {
        match &mesh.network {
            Some(n) if id == SEC_MATERIAL && self.product == product::ZSTACK_3X0 => {
                Some(sec_material(n))
            }
            _ => self.nv_ex.get(&id).cloned(),
        }
    }

    pub(super) fn write_ex_item(
        &mut self,
        mesh: &mut Mesh,
        id: ExId,
        offset: usize,
        value: &[u8],
    ) -> u8 {
        let Some(item) = self.ex_item(mesh, id) else {
            return status::NV_OPER_FAILED;
        };
        let item = written(item, offset, value);
        match mesh.network.as_mut() {
            Some(n) if id == SEC_MATERIAL && self.product == product::ZSTACK_3X0 => {
                apply_sec_material(n, &item);
            }
            _ => {
                self.nv_ex.insert(id, item);
            }
        }
        status::SUCCESS
    }

    /// The device tables of a new stick, empty, in the platform's layout (see [`NibLayout`]):
    /// extended tables in 3.x.0, items in 3.0.x. The host reads and writes them as they are.
    pub(super) fn empty_device_tables(&mut self) {
        let aligned = self.product == product::ZSTACK_3X0;
        let (address, sec_mgr, tclk) = if aligned { (12, 6, 20) } else { (11, 5, 19) };
        // the security manager table: the count of used entries, then the entries
        let mut table = vec![0, 0];
        for _ in 0..KEY_ENTRIES {
            table.extend(&FREE_SEC_MGR);
            table.resize(table.len() + sec_mgr - FREE_SEC_MGR.len(), 0);
        }
        self.nv.insert(nv::APS_LINK_KEY_TABLE, table);
        if aligned {
            let ex = |item, sub| (nv_ex::SYSID_ZSTACK, item, sub);
            for sub in 0..ADDRESS_ENTRIES {
                self.nv_ex.insert(ex(nv_ex::ADDRMGR, sub), vec![0; address]);
            }
            for sub in 0..KEY_ENTRIES {
                self.nv_ex
                    .insert(ex(nv_ex::APS_KEY_DATA_TABLE, sub), vec![0; 24]);
                self.nv_ex.insert(ex(nv_ex::TCLK_TABLE, sub), vec![0; tclk]);
            }
        } else {
            let entries = usize::from(ADDRESS_ENTRIES) * address;
            self.nv.insert(nv::ADDRMGR, vec![0; entries]);
            for i in 0..KEY_ENTRIES {
                self.nv.insert(nv::APS_LINK_KEY_DATA_START + i, vec![0; 24]);
                self.nv
                    .insert(nv::LEGACY_TCLK_TABLE_START + i, vec![0; tclk]);
            }
        }
    }

    /// Z-Stack restarts, clearing what the startup option asks for.
    pub(super) fn reset(&mut self, mesh: &mut Mesh) {
        mesh.reset();
        self.zdo_callbacks = false;
        self.state = state::HOLD;
        if let Some(ieee) = self.extaddr_pending.take() {
            mesh.ieee_override = (ieee != mesh.factory_ieee).then_some(ieee);
        }
        let option = self.nv.get(&nv::STARTUP_OPTION);
        let option = option.and_then(|v| v.first().copied()).unwrap_or(0);
        if option & startup_option::CLEAR_STATE != 0 {
            mesh.leave();
            self.link_keys.clear();
            self.nv_ex.clear();
            self.nv.remove(&nv::NWK_ALTERN_KEY_INFO);
            self.empty_device_tables();
        }
        if option & startup_option::CLEAR_CONFIG != 0 {
            for id in [
                nv::PANID,
                nv::EXTENDED_PAN_ID,
                nv::APS_USE_EXT_PANID,
                nv::CHANLIST,
                nv::PRECFGKEY,
                nv::TCLK_SEED,
            ] {
                self.nv.remove(&id);
            }
        }
        self.nv.insert(nv::STARTUP_OPTION, vec![0]);
    }
}
