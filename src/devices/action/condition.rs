//! [`DeviceCondition`]: herdsman `(device) => ...` predicates.

/// A device predicate of [`super::Action::IfDevice`]: true when any listed manufacturer name,
/// application version or software build ID is the device's (nest them for "and").
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DeviceCondition {
    pub manufacturer_names: Vec<String>,
    pub app_versions: Vec<u64>,
    pub sw_build_ids: Vec<String>,
    /// Every listed field must match (herdsman `a && b`), instead of any of them.
    pub all: bool,
    /// Alternatives: the condition also holds when one of them does (herdsman `||`).
    pub any: Vec<DeviceCondition>,
}

impl DeviceCondition {
    pub fn matches(&self, d: &model::database::DeviceRecord) -> bool {
        let listed = |list: &[String], v: Option<&String>| v.is_some_and(|v| list.contains(v));
        let checks = [
            (
                self.manufacturer_names.is_empty(),
                listed(&self.manufacturer_names, d.manuf_name.as_ref()),
            ),
            (
                self.app_versions.is_empty(),
                d.app_version
                    .is_some_and(|v| self.app_versions.contains(&v)),
            ),
            (
                self.sw_build_ids.is_empty(),
                listed(&self.sw_build_ids, d.sw_build_id.as_ref()),
            ),
        ];
        let own = if self.all {
            checks.iter().any(|(empty, _)| !empty)
                && checks.iter().all(|(empty, hit)| *empty || *hit)
        } else {
            checks.iter().any(|(_, hit)| *hit)
        };
        own || self.any.iter().any(|c| c.matches(d))
    }
}
