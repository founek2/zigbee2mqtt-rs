//! [`EndpointSelector`]: the endpoints an [`Action::ForEachEndpoint`] runs on.

use model::database::DeviceRecord;
use protocol::zcl::Clusters;

#[cfg(doc)]
use crate::Action;
use crate::EndpointNames;

/// Which endpoints an [`Action::ForEachEndpoint`] runs on.
#[derive(Debug, Clone, PartialEq)]
pub enum EndpointSelector {
    /// herdsman `getEndpointsWithCluster(device, cluster, "input")` (fails when there is none)
    InputCluster(String),
    /// `getEndpointsWithCluster(device, cluster, "output")`
    OutputCluster(String),
    /// The first endpoint with the input cluster, none when there is none (herdsman loops over
    /// `device.endpoints` with `supportsInputCluster(..)` and `break`)
    FirstInputCluster(String),
    /// The device's endpoints among the named ones (`endpointNames` of `setupConfigureFor*`).
    Names(Vec<String>),
    /// The device's endpoints among these IDs (`device.getEndpoint(id)` when it exists).
    Ids(Vec<u8>),
}

impl EndpointSelector {
    /// The endpoints of `device` selected, in endpoint order; `clusters` resolves the names of
    /// the definition's custom clusters, `names` its endpoint names.
    pub(crate) fn select(
        &self,
        device: &DeviceRecord,
        names: &EndpointNames,
        clusters: Clusters,
    ) -> Result<Vec<u8>, String> {
        let among = |ids: &[u8]| -> Vec<u8> {
            let eps = device.ep_list.iter().copied();
            eps.filter(|ep| ids.contains(ep)).collect()
        };
        Ok(match self {
            Self::InputCluster(c) => with_cluster(device, clusters, c, true)?,
            Self::FirstInputCluster(c) => with_cluster(device, clusters, c, true)
                .map_or_else(|_| vec![], |eps| eps.into_iter().take(1).collect()),
            Self::OutputCluster(c) => with_cluster(device, clusters, c, false)?,
            Self::Names(wanted) => {
                let ids: Vec<u8> = (wanted.iter())
                    .filter_map(|n| names.id_of(Some(device), n))
                    .collect();
                among(&ids)
            }
            Self::Ids(ids) => among(ids),
        })
    }
}

/// herdsman `getEndpointsWithCluster(device, cluster, input ? "input" : "output")`
fn with_cluster(
    device: &DeviceRecord,
    clusters: Clusters,
    cluster: &str,
    input: bool,
) -> Result<Vec<u8>, String> {
    let id = clusters
        .resolve_cluster(cluster)
        .ok_or_else(|| format!("unknown cluster '{cluster}'"))?;
    let eps: Vec<u8> = (device.ep_list.iter().copied())
        .filter(|ep| {
            device.endpoint(*ep).is_some_and(|e| {
                let list = if input {
                    &e.in_cluster_list
                } else {
                    &e.out_cluster_list
                };
                list.contains(&id)
            })
        })
        .collect();
    if eps.is_empty() {
        let kind = if input { "input" } else { "output" };
        return Err(format!(
            "Device {} has no {kind} cluster {cluster}",
            device.ieee_addr
        ));
    }
    Ok(eps)
}
