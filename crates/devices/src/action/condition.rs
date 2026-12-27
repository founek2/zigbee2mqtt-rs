//! [`DeviceCondition`]: herdsman `(device) => ...` predicates.

/// A device predicate of [`super::Action::IfDevice`] and of definition flags: true when any
/// listed manufacturer name, application version, software build ID, endpoint or input cluster
/// is the device's (nest them for "and").
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DeviceCondition {
    pub manufacturer_names: Vec<String>,
    pub app_versions: Vec<u64>,
    pub sw_build_ids: Vec<String>,
    /// The device has one of these endpoints (herdsman `!!device.getEndpoint(id)`).
    pub endpoints: Vec<u8>,
    /// `(endpoint, cluster)`: the endpoint has the input cluster
    /// (`device.getEndpoint(id).inputClusters.includes(cluster)`).
    pub input_clusters: Vec<(u8, u16)>,
    /// One of the device's endpoints has one of these input clusters (herdsman
    /// `device.endpoints.some((e) => e.supportsInputCluster(cluster))`).
    pub any_input_clusters: Vec<u16>,
    /// `device.powerSource` is one of these (a missing one is `"Unknown"`, which herdsman's
    /// `powerSource === "Unknown" || powerSource == null` tests together).
    pub power_sources: Vec<String>,
    /// `device.type` is one of these.
    pub device_types: Vec<protocol::types::DeviceType>,
    /// Every listed field must match (herdsman `a && b`), instead of any of them.
    pub all: bool,
    /// Alternatives: the condition also holds when one of them does (herdsman `||`).
    pub any: Vec<DeviceCondition>,
    /// The opposite of the rest (herdsman `!(..)`).
    pub not: bool,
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
            (
                self.endpoints.is_empty(),
                self.endpoints.iter().any(|id| d.endpoint(*id).is_some()),
            ),
            (
                self.power_sources.is_empty(),
                (self.power_sources.iter())
                    .any(|p| *p == d.power_source.as_deref().unwrap_or("Unknown")),
            ),
            (
                self.device_types.is_empty(),
                self.device_types.contains(&d.device_type),
            ),
            (
                self.input_clusters.is_empty(),
                self.input_clusters.iter().any(|(id, cluster)| {
                    d.endpoint(*id)
                        .is_some_and(|e| e.in_cluster_list.contains(cluster))
                }),
            ),
            (
                self.any_input_clusters.is_empty(),
                (self.any_input_clusters.iter()).any(|c| d.has_input_cluster(*c)),
            ),
        ];
        let own = if self.all {
            checks.iter().any(|(empty, _)| !empty)
                && checks.iter().all(|(empty, hit)| *empty || *hit)
        } else {
            checks.iter().any(|(_, hit)| *hit)
        };
        (own || self.any.iter().any(|c| c.matches(d))) != self.not
    }
}
