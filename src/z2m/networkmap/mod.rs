//! `bridge/request/networkmap` (zigbee2mqtt's networkmap extension): the neighbor (and routing)
//! tables of the coordinator and all routers, as raw topology, graphviz or plantuml.

use std::collections::HashMap;

use anyhow::Result;
use serde_json::{Value as Json, json};

mod relative;
mod render;

use super::Bridge;
use super::error::ApiError;
use crate::core::Scan;
use crate::devices::Fields;
use crate::protocol::zdo::Route;
use crate::types::{DeviceType, Ieee};
use crate::util::now_ms;

/// The format of a network map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::z2m) enum MapType {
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

/// A device of the map.
pub(super) struct Node {
    pub(super) ieee: Ieee,
    pub(super) nwk: u16,
    pub(super) friendly_name: String,
    pub(super) device_type: DeviceType,
    pub(super) manufacturer: Option<String>,
    pub(super) model_id: Option<String>,
    pub(super) last_seen: Option<i64>,
    pub(super) failed: Option<Vec<&'static str>>,
    pub(super) definition: Option<Json>,
}

/// zigbee-herdsman's routing table entry.
fn route_json(r: &Route) -> Json {
    json!({"destinationAddress": r.destination, "status": r.status_name(), "nextHop": r.next_hop})
}

/// The links of the raw topology: one per active neighbor relationship, with the active routes
/// going through that neighbor (zigbee2mqtt `networkScan`).
fn links(scans: &[Scan], ieee_by_nwk: &HashMap<u16, Ieee>) -> Vec<Json> {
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
            let routes: Vec<Json> = scan
                .routes
                .iter()
                .flatten()
                .filter(|r| r.status == 0 && r.next_hop == n.nwk)
                .map(route_json)
                .collect();
            links.push(json!({
                "source": {"ieeeAddr": ieee, "networkAddress": n.nwk},
                "target": {"ieeeAddr": scan.ieee, "networkAddress": scan.nwk},
                "linkquality": n.lqi,
                "depth": n.depth,
                "routes": routes,
                // deprecated by zigbee2mqtt, still sent
                "sourceIeeeAddr": ieee,
                "targetIeeeAddr": scan.ieee,
                "sourceNwkAddr": n.nwk,
                "lqi": n.lqi,
                "relationship": n.relationship,
            }));
        }
    }
    links
}

fn node_json(n: &Node) -> Json {
    let mut v = json!({
        "ieeeAddr": n.ieee,
        "friendlyName": n.friendly_name,
        "type": n.device_type.as_str(),
        "networkAddress": n.nwk,
        "manufacturerName": n.manufacturer,
        "modelID": n.model_id,
        "lastSeen": n.last_seen,
    });
    if let Some(failed) = &n.failed {
        v["failed"] = json!(failed);
    }
    if let Some(d) = &n.definition {
        v["definition"] = d.clone();
    }
    if let Some(m) = v.as_object_mut() {
        m.retain(|_, v| !v.is_null());
    }
    v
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
    pub(in crate::z2m) async fn networkmap(
        &self,
        map_type: MapType,
        with_routes: bool,
    ) -> Result<Json> {
        let c = &self.app;
        let scan = c.zigbee().scan_network(with_routes).await;
        let nodes: Vec<Node> = c
            .zigbee()
            .devices()
            .into_iter()
            .filter_map(|d| {
                let settings = c.device_settings(d.ieee_addr);
                if settings.disabled == Some(true) {
                    return None;
                }
                let definition = c.zigbee().definition_for(&d).map(|def| {
                    let payload = def.payload_with(Some(&d), &settings.options);
                    let exposes = serde_json::to_value(&payload.exposes).unwrap_or_default();
                    json!({
                        "model": payload.model,
                        "vendor": payload.vendor,
                        "description": payload.description,
                        "supports": supports(&exposes),
                    })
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
            MapType::Raw => json!({
                "nodes": nodes.iter().map(node_json).collect::<Vec<_>>(),
                "links": links,
            }),
            MapType::Graphviz => {
                let colors = c.read(|v| v.config.settings().map_options.graphviz.colors.clone());
                json!(render::graphviz(&nodes, &links, &colors, now_ms()))
            }
            MapType::Plantuml => json!(render::plantuml(&nodes, &links, now_ms())),
        };
        Ok(json!({"type": map_type.as_str(), "routes": with_routes, "value": value}))
    }
}

#[cfg(test)]
mod tests {
    use super::render::{graphviz, plantuml};
    use super::*;
    use crate::protocol::zdo::Neighbor;
    use crate::types::Ieee;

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
        plug.definition =
            Some(json!({"model": "SP-1", "vendor": "Acme", "description": "Smart \"plug\""}));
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
        let link = |source: &str, target: &str, lqi: u8, routes: Json| {
            json!({"source": {"ieeeAddr": source}, "target": {"ieeeAddr": target}, "linkquality": lqi,
                "routes": routes, "sourceIeeeAddr": source, "targetIeeeAddr": target, "lqi": lqi})
        };
        let links = [
            link(
                "0x00124b0000000002",
                "0x00124b0000000001",
                200,
                json!([{"destinationAddress": 0xabcd}]),
            ),
            link("0x00124b0000000003", "0x00124b0000000002", 90, json!([])),
            link("0x00124b0000000001", "0x00124b0000000002", 180, json!([])),
        ];
        let colors = crate::config::GraphvizColors::default();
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
