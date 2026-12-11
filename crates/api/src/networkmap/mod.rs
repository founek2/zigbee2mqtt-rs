//! `bridge/request/networkmap` (zigbee2mqtt's networkmap extension): the neighbor (and routing)
//! tables of the coordinator and all routers, as raw topology, graphviz or plantuml.

use std::collections::HashMap;

use anyhow::Result;
use serde::Serialize;
use serde_json::Value as Json;

mod relative;
mod render;

use super::Bridge;
use super::error::ApiError;
use devices::Fields;
use model::util::now_ms;
use protocol::types::{DeviceType, Ieee};
use protocol::zdo::Route;
use zigbee::Scan;

/// The format of a network map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MapType {
    Raw,
    Graphviz,
    Plantuml,
}

impl MapType {
    fn as_str(self) -> &'static str {
        match self {
            Self::Raw => "raw",
            Self::Graphviz => "graphviz",
            Self::Plantuml => "plantuml",
        }
    }
}

impl std::str::FromStr for MapType {
    type Err = ApiError;

    fn from_str(s: &str) -> Result<Self, ApiError> {
        match s {
            "raw" => Ok(Self::Raw),
            "graphviz" => Ok(Self::Graphviz),
            "plantuml" => Ok(Self::Plantuml),
            other => Err(ApiError::MapType(other.into())),
        }
    }
}

/// A device of the map, as the raw map lists it (values zigbee2mqtt leaves `undefined` are left
/// out).
#[derive(Serialize)]
pub(super) struct Node {
    #[serde(rename = "ieeeAddr")]
    pub(super) ieee: Ieee,
    #[serde(rename = "friendlyName")]
    pub(super) friendly_name: String,
    #[serde(rename = "type")]
    pub(super) device_type: DeviceType,
    #[serde(rename = "networkAddress")]
    pub(super) nwk: u16,
    #[serde(rename = "manufacturerName", skip_serializing_if = "Option::is_none")]
    pub(super) manufacturer: Option<String>,
    #[serde(rename = "modelID", skip_serializing_if = "Option::is_none")]
    pub(super) model_id: Option<String>,
    #[serde(rename = "lastSeen", skip_serializing_if = "Option::is_none")]
    pub(super) last_seen: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) failed: Option<Vec<&'static str>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) definition: Option<NodeDefinition>,
}

/// What the map shows of a device's definition.
#[derive(Serialize)]
pub(super) struct NodeDefinition {
    pub(super) model: String,
    pub(super) vendor: String,
    pub(super) description: String,
    pub(super) supports: String,
}

/// A link of the raw topology (zigbee2mqtt `networkScan`).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Link {
    pub(super) source: LinkEnd,
    pub(super) target: LinkEnd,
    pub(super) linkquality: u8,
    pub(super) depth: u8,
    pub(super) routes: Vec<RouteEntry>,
    // deprecated by zigbee2mqtt, still sent
    pub(super) source_ieee_addr: Ieee,
    pub(super) target_ieee_addr: Ieee,
    pub(super) source_nwk_addr: u16,
    pub(super) lqi: u8,
    pub(super) relationship: u8,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct LinkEnd {
    pub(super) ieee_addr: Ieee,
    pub(super) network_address: u16,
}

/// zigbee-herdsman's routing table entry.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RouteEntry {
    pub(super) destination_address: u16,
    status: &'static str,
    next_hop: u16,
}

impl From<&Route> for RouteEntry {
    fn from(r: &Route) -> Self {
        Self {
            destination_address: r.destination,
            status: r.status_name(),
            next_hop: r.next_hop,
        }
    }
}

/// `bridge/response/networkmap`: `{type, routes, value}`.
#[derive(Serialize)]
pub(crate) struct NetworkMapResponse {
    #[serde(rename = "type")]
    map_type: &'static str,
    routes: bool,
    value: MapValue,
}

/// The raw topology, or the graphviz / plantuml text.
#[derive(Serialize)]
#[serde(untagged)]
enum MapValue {
    Raw { nodes: Vec<Node>, links: Vec<Link> },
    Text(String),
}

/// The links of the raw topology: one per active neighbor relationship, with the active routes
/// going through that neighbor (zigbee2mqtt `networkScan`).
fn links(scans: &[Scan], ieee_by_nwk: &HashMap<u16, Ieee>) -> Vec<Link> {
    let mut links = vec![];
    for scan in scans {
        let Some(neighbors) = &scan.neighbors else {
            continue;
        };
        for n in neighbors {
            // 4 = previous child, not an active relationship
            if n.relationship > 3 {
                continue;
            }
            let mut ieee = n.ieee;
            // some Xiaomi devices report 0x0000000000000000
            if n.ieee.0 == 0
                && let Some(known) = ieee_by_nwk.get(&n.nwk)
            {
                ieee = *known;
            }
            let routes = (scan.routes.iter().flatten())
                .filter(|r| r.status == 0 && r.next_hop == n.nwk)
                .map(RouteEntry::from)
                .collect();
            links.push(Link {
                source: LinkEnd {
                    ieee_addr: ieee,
                    network_address: n.nwk,
                },
                target: LinkEnd {
                    ieee_addr: scan.ieee,
                    network_address: scan.nwk,
                },
                linkquality: n.lqi,
                depth: n.depth,
                routes,
                source_ieee_addr: ieee,
                target_ieee_addr: scan.ieee,
                source_nwk_addr: n.nwk,
                lqi: n.lqi,
                relationship: n.relationship,
            });
        }
    }
    links
}

/// `supports` of a node's definition: the expose names (`<type> (<features>)` for composites).
fn supports(exposes: &Json) -> String {
    let mut names: Vec<String> = vec![];
    for e in exposes.as_array().into_iter().flatten() {
        let name = match e.get_str("name") {
            Some(n) => n.to_string(),
            None => {
                let features: Vec<&str> = e
                    .get("features")
                    .and_then(Json::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(|f| f.get_str("name"))
                    .collect();
                format!(
                    "{} ({})",
                    e.get_str("type").unwrap_or_default(),
                    features.join(", ")
                )
            }
        };
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names.join(", ")
}

impl Bridge {
    /// `bridge/request/networkmap`: scans the network and returns `{type, routes, value}`.
    pub(crate) async fn networkmap(
        &self,
        map_type: MapType,
        with_routes: bool,
    ) -> Result<NetworkMapResponse> {
        let c = &self.app;
        let scan = c.zigbee().scan_network(with_routes).await;
        let nodes: Vec<Node> = c
            .zigbee()
            .devices()
            .into_iter()
            .filter_map(|d| {
                let settings = c.device_settings(d.ieee_addr);
                // zigbee2mqtt leaves Green Power devices out of the map
                if settings.disabled == Some(true) || d.device_type == DeviceType::GreenPower {
                    return None;
                }
                let definition = c.zigbee().definition_for(&d).map(|def| {
                    let payload = def.payload_with(Some(&d), &settings.options);
                    let exposes = serde_json::to_value(&payload.exposes).unwrap_or_default();
                    NodeDefinition {
                        model: payload.model.into(),
                        vendor: payload.vendor.into(),
                        description: payload.description.into(),
                        supports: supports(&exposes),
                    }
                });
                Some(Node {
                    friendly_name: c.display_name(&d),
                    failed: scan.failed.get(&d.ieee_addr).cloned(),
                    ieee: d.ieee_addr,
                    nwk: d.nwk_addr,
                    device_type: d.device_type,
                    manufacturer: d.manuf_name.clone(),
                    model_id: d.model_id.clone(),
                    last_seen: d.last_seen,
                    definition,
                })
            })
            .collect();
        let ieee_by_nwk: HashMap<u16, Ieee> = nodes.iter().map(|n| (n.nwk, n.ieee)).collect();
        let links = links(&scan.scans, &ieee_by_nwk);
        let value = match map_type {
            MapType::Raw => MapValue::Raw { nodes, links },
            MapType::Graphviz => {
                let colors = c.read(|v| v.config.settings().map_options.graphviz.colors.clone());
                MapValue::Text(render::graphviz(&nodes, &links, &colors, now_ms()))
            }
            MapType::Plantuml => MapValue::Text(render::plantuml(&nodes, &links, now_ms())),
        };
        Ok(NetworkMapResponse {
            map_type: map_type.as_str(),
            routes: with_routes,
            value,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::render::{graphviz, plantuml};
    use serde_json::json;

    use super::*;
    use protocol::types::Ieee;
    use protocol::zdo::Neighbor;

    fn neighbor(ieee: u64, nwk: u16, relationship: u8, lqi: u8) -> Neighbor {
        Neighbor {
            ext_pan_id: 0,
            ieee: Ieee(ieee),
            nwk,
            device_type: 1,
            rx_on_when_idle: 1,
            relationship,
            permit_joining: 0,
            depth: 1,
            lqi,
        }
    }

    #[test]
    fn links_with_routes() {
        let scans = [Scan {
            ieee: Ieee(0xaa),
            nwk: 0,
            neighbors: Some(vec![
                neighbor(0xbb, 0x1111, 1, 200),
                // unknown IEEE address, resolved by network address
                neighbor(0, 0x2222, 2, 100),
                // previous child: skipped
                neighbor(0xdd, 0x3333, 4, 50),
            ]),
            routes: Some(vec![
                Route {
                    destination: 0x4444,
                    status: 0,
                    next_hop: 0x1111,
                },
                Route {
                    destination: 0x5555,
                    status: 3,
                    next_hop: 0x1111,
                },
            ]),
        }];
        let by_nwk = HashMap::from([(0x2222, Ieee(0xcc))]);
        let links = links(&scans, &by_nwk);
        assert_eq!(links.len(), 2);
        let links: Vec<Json> = links
            .iter()
            .map(|l| serde_json::to_value(l).unwrap())
            .collect();
        assert_eq!(
            links[0],
            json!({
                "source": {"ieeeAddr": "0x00000000000000bb", "networkAddress": 0x1111},
                "target": {"ieeeAddr": "0x00000000000000aa", "networkAddress": 0},
                "linkquality": 200, "depth": 1,
                "routes": [{"destinationAddress": 0x4444, "status": "ACTIVE", "nextHop": 0x1111}],
                "sourceIeeeAddr": "0x00000000000000bb", "targetIeeeAddr": "0x00000000000000aa",
                "sourceNwkAddr": 0x1111, "lqi": 200, "relationship": 1,
            })
        );
        assert_eq!(links[1]["source"]["ieeeAddr"], "0x00000000000000cc");
        assert_eq!(links[1]["routes"], json!([]));
    }

    #[test]
    fn supports_lists_expose_names() {
        let exposes = json!([
            {"type": "switch", "features": [{"name": "state"}]},
            {"type": "numeric", "name": "power"},
            {"type": "numeric", "name": "power"},
        ]);
        assert_eq!(supports(&exposes), "switch (state), power");
    }

    fn node(ieee: Ieee, name: &str, device_type: DeviceType, nwk: u16) -> Node {
        Node {
            ieee,
            nwk,
            friendly_name: name.into(),
            device_type,
            manufacturer: None,
            model_id: None,
            last_seen: None,
            failed: None,
            definition: None,
        }
    }

    /// The expected texts are zigbee2mqtt 2.14.3's own `graphviz` / `plantuml` run on the same
    /// topology (default `map_options`, `Date.now()` fixed to `NOW`).
    #[test]
    fn text_formats_match_zigbee2mqtt() {
        const NOW: i64 = 1_700_000_000_000;
        let mut plug = node(
            Ieee(0x0012_4b00_0000_0002),
            "plug",
            DeviceType::Router,
            0x1234,
        );
        plug.last_seen = Some(1_699_999_938_000);
        plug.definition = Some(NodeDefinition {
            model: "SP-1".into(),
            vendor: "Acme".into(),
            description: "Smart \"plug\"".into(),
            supports: String::new(),
        });
        let mut door = node(
            Ieee(0x0012_4b00_0000_0003),
            "Door",
            DeviceType::EndDevice,
            0xabcd,
        );
        door.last_seen = Some(1_699_992_470_000);
        door.failed = Some(vec!["lqi", "routingTable"]);
        let nodes = [
            node(
                Ieee(0x0012_4b00_0000_0001),
                "Coordinator",
                DeviceType::Coordinator,
                0,
            ),
            plug,
            door,
        ];
        let link = |source: u64, target: u64, lqi: u8, routes: Vec<RouteEntry>| {
            let end = |ieee| LinkEnd {
                ieee_addr: Ieee(ieee),
                network_address: 0,
            };
            Link {
                source: end(source),
                target: end(target),
                linkquality: lqi,
                depth: 1,
                routes,
                source_ieee_addr: Ieee(source),
                target_ieee_addr: Ieee(target),
                source_nwk_addr: 0,
                lqi,
                relationship: 1,
            }
        };
        let route = RouteEntry::from(&Route {
            destination: 0xabcd,
            status: 0,
            next_hop: 0,
        });
        let links = [
            link(
                0x0012_4b00_0000_0002,
                0x0012_4b00_0000_0001,
                200,
                vec![route],
            ),
            link(0x0012_4b00_0000_0003, 0x0012_4b00_0000_0002, 90, vec![]),
            link(0x0012_4b00_0000_0001, 0x0012_4b00_0000_0002, 180, vec![]),
        ];
        let colors = app::config::GraphvizColors::default();
        assert_eq!(
            graphviz(&nodes, &links, &colors, NOW),
            [
                r##"digraph G {"##,
                r##"node[shape=record];"##,
                r##"  "0x00124b0000000001" [style="bold, filled", fillcolor="#e04e5d", fontcolor="#ffffff", label="{Coordinator|0x00124b0000000001 (0x0000)|0 seconds ago}"];"##,
                r##"  "0x00124b0000000001" -> "0x00124b0000000002" [penwidth=0.5, weight=0, color="#994444", label="180"]"##,
                r##"  "0x00124b0000000002" [style="rounded, filled", fillcolor="#4ea3e0", fontcolor="#ffffff", label="{plug|0x00124b0000000002 (0x1234)|Acme Smart \"plug\" (SP-1)|1 minute, 2 seconds ago}"];"##,
                r##"  "0x00124b0000000002" -> "0x00124b0000000001" [penwidth=2, weight=1, color="#009900", label="200 (routes: 0xabcd)"]"##,
                r##"  "0x00124b0000000003" [style="rounded, dashed, filled", fillcolor="#fff8ce", fontcolor="#000000", label="{Door|0x00124b0000000003 (0xabcd)failed: lqi,routingTable|undefined undefined (undefined)|2 hours, 6 minutes ago}"];"##,
                r##"  "0x00124b0000000003" -> "0x00124b0000000002" [penwidth=1, weight=0, color="#994444", label="90"]"##,
                r##"}"##,
            ]
            .join("\n")
        );
        assert_eq!(
            plantuml(&nodes, &links, NOW),
            [
                r##"' paste into: https://www.planttext.com/"##,
                r##""##,
                r##"@startuml"##,
                r##"card 0x00124b0000000001 ["##,
                r##"Coordinator"##,
                r##"---"##,
                r##"0x00124b0000000001 (0x0000)"##,
                r##"---"##,
                r##"0 seconds ago"##,
                r##"]"##,
                r##""##,
                r##"card 0x00124b0000000003 ["##,
                r##"Door"##,
                r##"---"##,
                r##"0x00124b0000000003 (0xabcd) failed: lqi,routingTable"##,
                r##"---"##,
                r##"undefined undefined (undefined)"##,
                r##"---"##,
                r##"2 hours, 6 minutes ago"##,
                r##"]"##,
                r##""##,
                r##"card 0x00124b0000000002 ["##,
                r##"plug"##,
                r##"---"##,
                r##"0x00124b0000000002 (0x1234)"##,
                r##"---"##,
                r##"Acme Smart "plug" (SP-1)"##,
                r##"---"##,
                r##"1 minute, 2 seconds ago"##,
                r##"]"##,
                r##""##,
                r##"0x00124b0000000002 --> 0x00124b0000000001: 200"##,
                r##"0x00124b0000000003 --> 0x00124b0000000002: 90"##,
                r##"0x00124b0000000001 --> 0x00124b0000000002: 180"##,
                r##""##,
                r##"@enduml"##,
            ]
            .join("\n")
        );
    }
}
