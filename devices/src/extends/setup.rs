//! herdsman-converters' configure helpers of modern extends: `setupAttributes` and
//! `setupConfigureForReporting` / `ForReading` / `ForBinding`.

use super::ReportingConfig;
use crate::converters::read;
use crate::exposes::access;
use crate::{Action, ClusterSide, EndpointSelector, ZclAction};

/// `setupAttributes` of one attribute: bind, configure its reporting, read it when
/// `read_after` (a read failure is ignored).
pub(crate) fn setup_reporting(
    cluster: &str,
    attribute: &str,
    cfg: ReportingConfig,
    read_after: bool,
) -> Vec<Action> {
    setup_attributes(cluster, &[(attribute, cfg)], read_after)
}

/// `setupAttributes(endpoint, ..)`: bind, configure reporting of `attributes`, read them in
/// chunks of 4 when `read_after` (a read failure is ignored); the requests go to the endpoint
/// the caller selects.
pub(crate) fn setup_attributes(
    cluster: &str,
    attributes: &[(&str, ReportingConfig)],
    read_after: bool,
) -> Vec<Action> {
    let mut actions = vec![Action::Zcl(ZclAction::Bind {
        endpoint: None,
        cluster: cluster.into(),
        to: None,
    })];
    actions.extend(attributes.iter().map(|(attribute, cfg)| {
        Action::Zcl(ZclAction::ConfigureReporting {
            endpoint: None,
            cluster: cluster.into(),
            attribute: (*attribute).into(),
            min: cfg.min,
            max: cfg.max,
            change: crate::number_json(cfg.change),
        })
    }));
    if read_after {
        let names: Vec<&str> = attributes.iter().map(|(a, _)| *a).collect();
        actions.extend(optional_reads(cluster, &names));
    }
    actions
}

/// Reads of `attributes` in chunks of 4 whose failures are ignored.
fn optional_reads(cluster: &str, attributes: &[&str]) -> Vec<Action> {
    attributes
        .chunks(4)
        .map(|chunk| Action::Optional(Box::new(read(cluster, chunk))))
        .collect()
}

impl EndpointSelector {
    /// The endpoints of herdsman's `setupConfigureFor*`: the named ones (`endpointNames`),
    /// else every endpoint with the cluster on `side` (`getEndpointsWithCluster`).
    pub(crate) fn named_or_cluster(
        names: Option<&[String]>,
        cluster: &str,
        side: ClusterSide,
    ) -> Self {
        match (names, side) {
            (Some(names), _) => Self::Names(names.to_vec()),
            (None, ClusterSide::Input) => Self::InputCluster(cluster.into()),
            (None, ClusterSide::Output) => Self::OutputCluster(cluster.into()),
        }
    }
}

/// `setupConfigureForReporting(cluster, attribute, {config, access, endpointNames})`: on each
/// endpoint, bind and configure reporting with a `config`, read when `access` has GET; `None`
/// when it does neither.
pub(crate) fn configure_for_reporting(
    cluster: &str,
    attribute: &str,
    config: Option<ReportingConfig>,
    access: i64,
    endpoint_names: Option<&[String]>,
) -> Option<Action> {
    let read_back = access & access::GET != 0;
    let actions = match config {
        Some(cfg) => setup_reporting(cluster, attribute, cfg, read_back),
        None if read_back => optional_reads(cluster, &[attribute]),
        None => return None,
    };
    Some(Action::ForEachEndpoint {
        endpoints: EndpointSelector::named_or_cluster(endpoint_names, cluster, ClusterSide::Input),
        actions,
    })
}

/// `setupConfigureForReading(cluster, attributes, endpointNames)`
pub(crate) fn configure_for_reading(
    cluster: &str,
    attributes: &[&str],
    endpoint_names: Option<&[String]>,
    manufacturer_code: Option<u16>,
) -> Action {
    let read = ZclAction::read(cluster, attributes.iter().copied()).manufacturer(manufacturer_code);
    Action::ForEachEndpoint {
        endpoints: EndpointSelector::named_or_cluster(endpoint_names, cluster, ClusterSide::Input),
        actions: vec![Action::Zcl(read)],
    }
}

/// `setupConfigureForBinding(cluster, clusterType, endpointNames)`
pub(crate) fn configure_for_binding(
    cluster: &str,
    side: ClusterSide,
    endpoint_names: Option<&[String]>,
) -> Action {
    Action::ForEachEndpoint {
        endpoints: EndpointSelector::named_or_cluster(endpoint_names, cluster, side),
        actions: vec![Action::Zcl(ZclAction::Bind {
            endpoint: None,
            cluster: cluster.into(),
            to: None,
        })],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CFG: ReportingConfig = ReportingConfig {
        min: 10,
        max: 3600,
        change: 1.0,
    };

    /// herdsman `setupConfigureForReporting`: every endpoint with the input cluster (not only
    /// the first) unless `endpointNames` are given; a read only without a config; nothing
    /// without a config and without GET.
    #[test]
    fn configure_for_reporting_like_herdsman() {
        let names = ["l1".to_string(), "l2".to_string()];
        let on = |endpoints, actions| Some(Action::ForEachEndpoint { endpoints, actions });
        assert_eq!(
            configure_for_reporting(
                "msTemperatureMeasurement",
                "measuredValue",
                Some(CFG),
                access::STATE_GET,
                None
            ),
            on(
                EndpointSelector::InputCluster("msTemperatureMeasurement".into()),
                setup_reporting("msTemperatureMeasurement", "measuredValue", CFG, true),
            )
        );
        assert_eq!(
            configure_for_reporting("genOnOff", "onOff", None, access::STATE_GET, Some(&names)),
            on(
                EndpointSelector::Names(names.to_vec()),
                vec![Action::Optional(Box::new(read("genOnOff", &["onOff"])))],
            )
        );
        assert_eq!(
            configure_for_reporting("genOnOff", "onOff", Some(CFG), access::STATE, None),
            on(
                EndpointSelector::InputCluster("genOnOff".into()),
                setup_reporting("genOnOff", "onOff", CFG, false),
            )
        );
        assert_eq!(
            configure_for_reporting("genOnOff", "onOff", None, access::STATE, None),
            None
        );
    }

    /// `setupAttributes` reads the attributes in chunks of 4, each allowed to fail.
    #[test]
    fn setup_attributes_reads_in_chunks_of_four() {
        let attributes: Vec<(&str, ReportingConfig)> = ["a", "b", "c", "d", "e"]
            .iter()
            .map(|a| (*a, CFG))
            .collect();
        let actions = setup_attributes("lightingColorCtrl", &attributes, true);
        assert_eq!(
            actions[actions.len() - 2..],
            [
                Action::Optional(Box::new(read("lightingColorCtrl", &["a", "b", "c", "d"]))),
                Action::Optional(Box::new(read("lightingColorCtrl", &["e"]))),
            ]
        );
    }

    /// `setupConfigureForBinding(cluster, "output")` binds every endpoint with the output
    /// cluster.
    #[test]
    fn configure_for_binding_by_side() {
        assert_eq!(
            configure_for_binding("genOnOff", ClusterSide::Output, None),
            Action::ForEachEndpoint {
                endpoints: EndpointSelector::OutputCluster("genOnOff".into()),
                actions: vec![Action::Zcl(ZclAction::Bind {
                    endpoint: None,
                    cluster: "genOnOff".into(),
                    to: None,
                })],
            }
        );
    }
}
