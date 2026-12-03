//! `bridge/request/networkmap` (zigbee2mqtt's networkmap extension): the neighbor (and routing)
//! tables of the coordinator and all routers, as raw topology, graphviz or plantuml.

use std::collections::HashMap;
use std::fmt::Write;
use std::time::Duration;

use anyhow::{Result, bail};
use serde_json::{Value as Json, json};

use super::Bridge;
use crate::protocol::zdo::{Neighbor, Route};
use crate::types::DeviceType;

/// The tables read from one router / the coordinator.
struct Scan {
    ieee: String,
    nwk: u16,
    neighbors: Option<Vec<Neighbor>>,
    routes: Option<Vec<Route>>,
}

/// A device of the map.
struct Node {
    ieee: String,
    nwk: u16,
    friendly_name: String,
    device_type: DeviceType,
    manufacturer: Option<String>,
    model_id: Option<String>,
    last_seen: Option<i64>,
    failed: Option<Vec<&'static str>>,
    definition: Option<Json>,
}

fn device_type_name(t: DeviceType) -> &'static str {
    match t {
        DeviceType::Coordinator => "Coordinator",
        DeviceType::Router => "Router",
        DeviceType::EndDevice => "EndDevice",
        DeviceType::Unknown => "Unknown",
    }
}

/// zigbee-herdsman's routing table entry.
fn route_json(r: &Route) -> Json {
    json!({"destinationAddress": r.destination, "status": r.status_name(), "nextHop": r.next_hop})
}

/// The links of the raw topology: one per active neighbor relationship, with the active routes
/// going through that neighbor (zigbee2mqtt `networkScan`).
fn links(scans: &[Scan], ieee_by_nwk: &HashMap<u16, String>) -> Vec<Json> {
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
            let mut ieee = n.ieee.to_string();
            // some Xiaomi devices report 0x0000000000000000
            if n.ieee.0 == 0
                && let Some(known) = ieee_by_nwk.get(&n.nwk)
            {
                ieee.clone_from(known);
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
        "type": device_type_name(n.device_type),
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
        let name = match e.get("name").and_then(Json::as_str) {
            Some(n) => n.to_string(),
            None => {
                let features: Vec<&str> = e
                    .get("features")
                    .and_then(Json::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(|f| f.get("name").and_then(Json::as_str))
                    .collect();
                format!(
                    "{} ({})",
                    e.get("type").and_then(Json::as_str).unwrap_or_default(),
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

fn graphviz(nodes: &[Node], links: &[Json]) -> String {
    let mut s = String::from("digraph G {\nnode[shape=record];\n");
    for n in nodes {
        let model = n
            .definition
            .as_ref()
            .map(|d| {
                format!(
                    "{} {} ({})",
                    d["vendor"].as_str().unwrap_or_default(),
                    d["description"].as_str().unwrap_or_default(),
                    d["model"].as_str().unwrap_or_default()
                )
            })
            .unwrap_or_else(|| "No model information".into());
        let style = match n.device_type {
            DeviceType::Coordinator => {
                r##"style="bold, filled", fillcolor="#e04e5d", fontcolor="#ffffff""##
            }
            DeviceType::Router => {
                r##"style="rounded, filled", fillcolor="#4ea3e0", fontcolor="#ffffff""##
            }
            _ => r##"style="rounded, dashed, filled", fillcolor="#fff8ce", fontcolor="#000000""##,
        };
        let _ = writeln!(
            s,
            "  \"{}\" [{style}, label=\"{{{}|{} ({:#06x})|{}}}\"];",
            n.ieee,
            escape(&n.friendly_name),
            n.ieee,
            n.nwk,
            escape(&model)
        );
    }
    for l in links {
        let lqi = l["linkquality"].as_u64().unwrap_or_default();
        let style = if l["routes"].as_array().is_some_and(|r| !r.is_empty()) {
            "penwidth=2"
        } else {
            "style=dashed"
        };
        let _ = writeln!(
            s,
            "  \"{}\" -> \"{}\" [{style}, label=\"{lqi}\"]",
            l["sourceIeeeAddr"].as_str().unwrap_or_default(),
            l["targetIeeeAddr"].as_str().unwrap_or_default()
        );
    }
    s.push_str("}\n");
    s
}

fn plantuml(nodes: &[Node], links: &[Json]) -> String {
    let mut s = String::from("' paste into: https://www.planttext.com/\n\n@startuml\n");
    for n in nodes {
        let model = n
            .definition
            .as_ref()
            .map(|d| {
                format!(
                    "{} {} ({})",
                    d["vendor"].as_str().unwrap_or_default(),
                    d["description"].as_str().unwrap_or_default(),
                    d["model"].as_str().unwrap_or_default()
                )
            })
            .unwrap_or_else(|| "No model information".into());
        let _ = writeln!(
            s,
            "card {} [\n{}\n---\n{} ({:#06x})\n---\n{}\n]\n",
            n.ieee, n.friendly_name, n.ieee, n.nwk, model
        );
    }
    for l in links {
        let _ = writeln!(
            s,
            "{} --> {}: {}",
            l["sourceIeeeAddr"].as_str().unwrap_or_default(),
            l["targetIeeeAddr"].as_str().unwrap_or_default(),
            l["linkquality"].as_u64().unwrap_or_default()
        );
    }
    s.push_str("\n@enduml\n");
    s
}

fn escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace(['{', '}', '|', '<', '>'], " ")
}

impl Bridge {
    /// `bridge/request/networkmap`: scans the network and returns `{type, routes, value}`.
    pub(super) async fn networkmap(&self, map_type: &str, with_routes: bool) -> Result<Json> {
        if !["raw", "graphviz", "plantuml"].contains(&map_type) {
            bail!("Type '{map_type}' not supported, allowed are: raw,graphviz,plantuml");
        }
        let c = &self.controller;
        let devices = c.read(|v| {
            v.db.devices()
                .iter()
                .map(|d| {
                    let settings = v.config.device(&d.ieee_addr);
                    let name = if d.is_coordinator() {
                        "Coordinator".to_string()
                    } else {
                        v.config.friendly_name(&d.ieee_addr)
                    };
                    (d.clone(), settings, name)
                })
                .collect::<Vec<_>>()
        });
        tracing::info!("Starting network scan (includeRoutes '{with_routes}')");
        let mut scans = vec![];
        let mut failed: HashMap<String, Vec<&'static str>> = HashMap::new();
        for (d, settings, name) in &devices {
            if d.device_type == DeviceType::EndDevice || settings.disabled == Some(true) {
                continue;
            }
            // like zigbee2mqtt: one request at a time, a pause between devices, one retry
            tokio::time::sleep(Duration::from_secs(1)).await;
            let fails = failed.entry(d.ieee_addr.clone()).or_default();
            let neighbors = match retry(|| c.lqi_table(d.nwk_addr)).await {
                Ok(n) => Some(n),
                Err(e) => {
                    tracing::error!("Failed to scan LQI table of '{name}': {e:#}");
                    fails.push("lqi");
                    None
                }
            };
            let routes = if with_routes {
                match retry(|| c.routing_table(d.nwk_addr)).await {
                    Ok(r) => Some(r),
                    Err(e) => {
                        tracing::error!("Failed to scan routing table of '{name}': {e:#}");
                        fails.push("routingTable");
                        None
                    }
                }
            } else {
                None
            };
            scans.push(Scan {
                ieee: d.ieee_addr.clone(),
                nwk: d.nwk_addr,
                neighbors,
                routes,
            });
        }
        tracing::info!("Network scan finished");
        let nodes: Vec<Node> = devices
            .iter()
            .filter(|(_, settings, _)| settings.disabled != Some(true))
            .map(|(d, settings, name)| {
                let definition = c.definition_for(d).map(|def| {
                    let payload = def.payload_with(Some(d), &settings.options);
                    json!({
                        "model": payload["model"],
                        "vendor": payload["vendor"],
                        "description": payload["description"],
                        "supports": supports(&payload["exposes"]),
                    })
                });
                Node {
                    ieee: d.ieee_addr.clone(),
                    nwk: d.nwk_addr,
                    friendly_name: name.clone(),
                    device_type: d.device_type,
                    manufacturer: d.manuf_name.clone(),
                    model_id: d.model_id.clone(),
                    last_seen: d.last_seen,
                    failed: failed.get(&d.ieee_addr).cloned(),
                    definition,
                }
            })
            .collect();
        let ieee_by_nwk: HashMap<u16, String> =
            nodes.iter().map(|n| (n.nwk, n.ieee.clone())).collect();
        let links = links(&scans, &ieee_by_nwk);
        let value = match map_type {
            "raw" => json!({
                "nodes": nodes.iter().map(node_json).collect::<Vec<_>>(),
                "links": links,
            }),
            "graphviz" => json!(graphviz(&nodes, &links)),
            _ => json!(plantuml(&nodes, &links)),
        };
        Ok(json!({"type": map_type, "routes": with_routes, "value": value}))
    }
}

/// One retry after a second, like zigbee2mqtt.
async fn retry<T, F: Future<Output = Result<T>>>(f: impl Fn() -> F) -> Result<T> {
    match f().await {
        Ok(v) => Ok(v),
        Err(_) => {
            tokio::time::sleep(Duration::from_secs(1)).await;
            f().await
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
            ieee: "0x00000000000000aa".into(),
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
        let by_nwk = HashMap::from([(0x2222, "0x00000000000000cc".to_string())]);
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

    #[test]
    fn text_formats() {
        let nodes = [Node {
            ieee: "0x00000000000000aa".into(),
            nwk: 0,
            friendly_name: "Coordinator".into(),
            device_type: DeviceType::Coordinator,
            manufacturer: None,
            model_id: None,
            last_seen: None,
            failed: None,
            definition: None,
        }];
        let links = [
            json!({"sourceIeeeAddr": "0xbb", "targetIeeeAddr": "0x00000000000000aa", "linkquality": 9, "routes": []}),
        ];
        let g = graphviz(&nodes, &links);
        assert!(g.starts_with("digraph G {"), "{g}");
        assert!(
            g.contains("\"0xbb\" -> \"0x00000000000000aa\" [style=dashed, label=\"9\"]"),
            "{g}"
        );
        let p = plantuml(&nodes, &links);
        assert!(
            p.contains("@startuml") && p.contains("0xbb --> 0x00000000000000aa: 9"),
            "{p}"
        );
    }
}
