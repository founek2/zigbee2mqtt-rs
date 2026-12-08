//! The device database in memory: devices, groups and the lines kept verbatim, written back
//! as `database.db`.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context, Result};
use serde_json::Value as Json;
use tokio::sync::Notify;

use super::{DeviceRecord, GroupRecord};
use crate::types::DeviceType;
use crate::util::FileWrite;

/// How soon a change must reach `database.db`. zigbee-herdsman writes the file right away
/// (`save()`) after a structural change, and `lastSeen` and the attribute cache only with its
/// periodic `databaseSave()` (every 5 minutes) and at stop.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Change {
    /// `last_seen`, the attribute cache
    Volatile,
    /// Everything else: joins, interviews, bindings, reporting, groups, scenes, converter
    /// changes of the record
    Structural,
}

/// The device database. Each change is marked with its [`Change`]; [`Database::take_dirty`]
/// returns what to write back.
pub struct Database {
    path: PathBuf,
    devices: Vec<DeviceRecord>,
    groups: Vec<GroupRecord>,
    /// Lines we do not model (Green Power devices, ...) are kept verbatim.
    other: Vec<Json>,
    /// The most urgent change not written yet
    dirty: Option<Change>,
    /// Woken by a structural change (the controller's persistence)
    on_structural: Option<Arc<Notify>>,
}

impl Database {
    pub fn load(path: &Path) -> Result<Self> {
        let mut devices = vec![];
        let mut groups = vec![];
        let mut other = vec![];
        if path.exists() {
            let text = std::fs::read_to_string(path)
                .with_context(|| format!("reading {}", path.display()))?;
            for (n, line) in text
                .lines()
                .enumerate()
                .filter(|(_, l)| !l.trim().is_empty())
            {
                let json: Json = serde_json::from_str(line)
                    .with_context(|| format!("{}:{}", path.display(), n + 1))?;
                // devices we model; groups, Green Power devices, ... are kept verbatim
                let is_device = json
                    .get("type")
                    .and_then(Json::as_str)
                    .is_some_and(|t| t.parse::<DeviceType>().is_ok());
                let is_group = json.get("type").and_then(Json::as_str) == Some("Group");
                if is_device {
                    devices.push(
                        serde_json::from_value(json)
                            .with_context(|| format!("{}:{}", path.display(), n + 1))?,
                    );
                } else if is_group {
                    groups.push(
                        serde_json::from_value(json)
                            .with_context(|| format!("{}:{}", path.display(), n + 1))?,
                    );
                } else {
                    other.push(json);
                }
            }
        }
        Ok(Self {
            path: path.to_path_buf(),
            devices,
            groups,
            other,
            dirty: None,
            on_structural: None,
        })
    }

    /// Wakes `notify` on every structural change (the controller's persistence).
    pub fn notify_structural(&mut self, notify: Arc<Notify>) {
        self.on_structural = Some(notify);
    }

    fn changed(&mut self, change: Change) {
        self.dirty = self.dirty.max(Some(change));
        if change == Change::Structural
            && let Some(n) = &self.on_structural
        {
            n.notify_one();
        }
    }

    /// The most urgent change not written yet.
    #[cfg(test)]
    pub fn pending(&self) -> Option<Change> {
        self.dirty
    }

    /// The whole database as `database.db` lines.
    fn snapshot(&self) -> Result<FileWrite> {
        let mut lines = vec![];
        for d in &self.devices {
            lines.push(serde_json::to_string(d)?);
        }
        for g in &self.groups {
            lines.push(serde_json::to_string(g)?);
        }
        for o in &self.other {
            lines.push(serde_json::to_string(o)?);
        }
        Ok(FileWrite::new(self.path.clone(), lines.join("\n")))
    }

    /// The file to write when a change at least as urgent as `at_least` is pending, and clears
    /// the dirty mark. Call [`Database::mark_dirty`] when writing it fails.
    pub fn take_dirty(&mut self, at_least: Change) -> Result<Vec<FileWrite>> {
        if self.dirty < Some(at_least) {
            return Ok(vec![]);
        }
        self.dirty = None;
        Ok(vec![self.snapshot()?])
    }

    /// Marks the database to be written (after a failed write, at startup) without waking the
    /// persistence.
    pub fn mark_dirty(&mut self) {
        self.dirty = Some(Change::Structural);
    }

    pub fn devices(&self) -> &[DeviceRecord] {
        &self.devices
    }

    /// Adds a device; the coordinator goes first, like in herdsman's database.
    pub fn add(&mut self, device: DeviceRecord) {
        self.changed(Change::Structural);
        if device.is_coordinator() {
            self.devices.insert(0, device);
        } else {
            self.devices.push(device);
        }
    }

    pub fn next_id(&self) -> u64 {
        let max_dev = self.devices.iter().map(|d| d.id).max().unwrap_or(0);
        let max_group = self.groups.iter().map(|g| g.id).max().unwrap_or(0);
        let max_other = self
            .other
            .iter()
            .filter_map(|o| o.get("id").and_then(Json::as_u64))
            .max()
            .unwrap_or(0);
        max_dev.max(max_group).max(max_other) + 1
    }

    pub fn by_ieee(&self, ieee: &str) -> Option<&DeviceRecord> {
        self.devices.iter().find(|d| d.ieee_addr == ieee)
    }

    /// Changes a device; `change` says how soon it must be written. Nothing is marked when
    /// the device doesn't exist.
    pub fn update<R>(
        &mut self,
        ieee: &str,
        change: Change,
        f: impl FnOnce(&mut DeviceRecord) -> R,
    ) -> Option<R> {
        let i = self.devices.iter().position(|d| d.ieee_addr == ieee)?;
        self.changed(change);
        self.devices.get_mut(i).map(f)
    }

    pub fn by_nwk(&self, nwk: u16) -> Option<&DeviceRecord> {
        self.devices.iter().find(|d| d.nwk_addr == nwk)
    }

    /// zigbee-herdsman `database.clear()` (after the network was reset).
    pub fn clear(&mut self) {
        self.changed(Change::Structural);
        self.devices.clear();
        self.groups.clear();
        self.other.clear();
    }

    /// Removes a device and its group memberships.
    pub fn remove(&mut self, ieee: &str) {
        self.changed(Change::Structural);
        self.devices.retain(|d| d.ieee_addr != ieee);
        for g in &mut self.groups {
            g.members.retain(|m| m.device_ieee_addr != ieee);
        }
    }

    #[cfg(test)]
    pub fn groups(&self) -> &[GroupRecord] {
        &self.groups
    }

    pub fn group(&self, group_id: u16) -> Option<&GroupRecord> {
        self.groups.iter().find(|g| g.group_id == group_id)
    }

    /// Changes a group: always [`Change::Structural`] (herdsman `group.save()`).
    pub fn update_group<R>(
        &mut self,
        group_id: u16,
        f: impl FnOnce(&mut GroupRecord) -> R,
    ) -> Option<R> {
        let i = self.groups.iter().position(|g| g.group_id == group_id)?;
        self.changed(Change::Structural);
        self.groups.get_mut(i).map(f)
    }

    /// Adds an empty group (no-op when it exists).
    pub fn add_group(&mut self, group_id: u16) {
        if self.group(group_id).is_some() {
            return;
        }
        let id = self.next_id();
        self.changed(Change::Structural);
        self.groups.push(GroupRecord {
            id,
            group_id,
            ..Default::default()
        });
    }

    pub fn remove_group(&mut self, group_id: u16) {
        self.changed(Change::Structural);
        self.groups.retain(|g| g.group_id != group_id);
    }

    /// Groups the endpoint of a device is a member of.
    pub fn groups_of(&self, ieee: &str, endpoint: Option<u8>) -> Vec<u16> {
        self.groups
            .iter()
            .filter(|g| {
                g.members.iter().any(|m| {
                    m.device_ieee_addr == ieee && endpoint.is_none_or(|e| e == m.endpoint_id)
                })
            })
            .map(|g| g.group_id)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::tests::LINE;

    #[test]
    fn groups_roundtrip() {
        let line = r#"{"id":5,"type":"Group","groupID":3,"members":[{"deviceIeeeAddr":"0x00124b0012345678","endpointID":1}],"meta":{},"future":1}"#;
        let g: GroupRecord = serde_json::from_str(line).unwrap();
        assert_eq!((g.group_id, g.members.len()), (3, 1));
        let back: Json = serde_json::to_value(&g).unwrap();
        assert_eq!(back, serde_json::from_str::<Json>(line).unwrap());

        let dir = std::env::temp_dir().join(format!("z2m-rs-db-groups-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("database.db");
        std::fs::write(&path, format!("{LINE}\n{line}")).unwrap();
        let mut db = Database::load(&path).unwrap();
        assert_eq!(db.groups_of("0x00124b0012345678", Some(1)), [3]);
        db.add_group(7);
        assert_eq!(db.group(7).unwrap().id, 6);
        db.remove("0x00124b0012345678");
        assert!(db.group(3).unwrap().members.is_empty());
        db.snapshot().unwrap().write().unwrap();
        let db = Database::load(&path).unwrap();
        assert_eq!(db.groups().len(), 2);
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Only an explicit change marks the database, with its class; a structural one wakes
    /// the persistence, a volatile one doesn't.
    #[test]
    fn changes_are_marked_with_their_class() {
        const IEEE: &str = "0x00124b0012345678";
        let dir = std::env::temp_dir().join(format!("z2m-rs-db-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("database.db");
        std::fs::write(&path, LINE).unwrap();
        let mut db = Database::load(&path).unwrap();
        let notify = Arc::new(Notify::new());
        db.notify_structural(notify.clone());
        let woken = || futures::FutureExt::now_or_never(notify.notified()).is_some();
        assert_eq!(db.pending(), None);
        let _ = db.by_ieee(IEEE);
        assert_eq!(db.update("0x01", Change::Structural, |_| ()), None);
        assert_eq!(db.pending(), None, "reads and unknown devices mark nothing");

        db.update(IEEE, Change::Volatile, |d| d.last_seen = Some(1));
        assert_eq!(db.pending(), Some(Change::Volatile));
        assert!(!woken(), "a volatile change doesn't wake the persistence");
        db.update(IEEE, Change::Structural, |d| {
            d.sw_build_id = Some("3.0".into());
        });
        db.update(IEEE, Change::Volatile, |d| d.last_seen = Some(2));
        assert_eq!(
            db.pending(),
            Some(Change::Structural),
            "the most urgent wins"
        );
        assert!(woken());

        for f in db.take_dirty(Change::Structural).unwrap() {
            f.write().unwrap();
        }
        assert_eq!(db.pending(), None);
        assert!(db.take_dirty(Change::Volatile).unwrap().is_empty());

        // a structural write leaves volatile changes for the interval
        db.update(IEEE, Change::Volatile, |d| d.last_seen = Some(3));
        assert!(db.take_dirty(Change::Structural).unwrap().is_empty());
        assert_eq!(db.pending(), Some(Change::Volatile));
        assert_eq!(db.take_dirty(Change::Volatile).unwrap().len(), 1);
        let d = Database::load(&path).unwrap();
        let d = d.by_ieee(IEEE).unwrap();
        assert_eq!(
            (d.sw_build_id.as_deref(), d.last_seen),
            (Some("3.0"), Some(2))
        );
        let _ = std::fs::remove_dir_all(dir);
    }
}
