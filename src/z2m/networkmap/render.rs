//! The text formats of the network map, as zigbee2mqtt's networkMap extension writes them:
//! graphviz (colored by `map_options.graphviz.colors`) and plantuml.

use std::cmp::Ordering;
use std::fmt::Write;

use serde_json::Value as Json;

use super::{Node, relative};
use crate::config::GraphvizColors;
use crate::devices::Fields;
use crate::types::{DeviceType, Ieee};

/// zigbee2mqtt `utils.toNetworkAddressHex`: `0x` and at least four lowercase digits.
fn nwk_hex(nwk: u16) -> String {
    format!("0x{nwk:04x}")
}

/// `${definition?.vendor} ${definition?.description} (${definition?.model})`, where a missing
/// definition prints JavaScript's `undefined`.
fn model_label(n: &Node) -> String {
    let field = |key| {
        n.definition
            .as_ref()
            .and_then(|d| d.get_str(key))
            .unwrap_or("undefined")
    };
    format!(
        "{} {} ({})",
        field("vendor"),
        field("description"),
        field("model")
    )
}

/// The last seen line: relative to now (always "now" for the coordinator), or `unknown`.
fn last_seen_label(n: &Node, now: i64) -> String {
    let time = if n.device_type == DeviceType::Coordinator {
        Some(now)
    } else {
        n.last_seen.filter(|t| *t != 0)
    };
    time.map_or_else(|| "unknown".into(), |t| relative::ago(t, now))
}

fn failed_note(n: &Node) -> Option<String> {
    n.failed
        .as_ref()
        .filter(|f| !f.is_empty())
        .map(|f| f.join(","))
}

fn links_from(links: &[Json], ieee: Ieee) -> impl Iterator<Item = &Json> {
    let ieee = ieee.to_string();
    links
        .iter()
        .filter(move |l| l["source"].get_str("ieeeAddr") == Some(ieee.as_str()))
}

/// zigbee2mqtt networkMap `graphviz`.
pub(super) fn graphviz(
    nodes: &[Node],
    links: &[Json],
    colors: &GraphvizColors,
    now: i64,
) -> String {
    let mut text = String::from("digraph G {\nnode[shape=record];\n");
    for n in nodes {
        let mut labels = vec![
            n.friendly_name.clone(),
            format!(
                "{} ({}){}",
                n.ieee,
                nwk_hex(n.nwk),
                failed_note(n)
                    .map(|f| format!("failed: {f}"))
                    .unwrap_or_default()
            ),
        ];
        if n.device_type != DeviceType::Coordinator {
            labels.push(model_label(n));
        }
        labels.push(last_seen_label(n, now));
        let labels: Vec<String> = labels
            .iter()
            .map(|l| l.replace('\\', "\\\\").replace('"', "\\\""))
            .collect();
        let (fill, font) = colors.node(n.device_type);
        let shape = match n.device_type {
            DeviceType::Coordinator => "bold, filled",
            DeviceType::Router => "rounded, filled",
            DeviceType::EndDevice | DeviceType::Unknown => "rounded, dashed, filled",
        };
        let _ = writeln!(
            text,
            "  \"{}\" [style=\"{shape}\", fillcolor=\"{fill}\", fontcolor=\"{font}\", label=\"{{{}}}\"];",
            n.ieee,
            labels.join("|")
        );
        for link in links_from(links, n.ieee) {
            let routes: Vec<String> = link["routes"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|r| r["destinationAddress"].as_u64())
                .filter_map(|a| u16::try_from(a).ok())
                .map(nwk_hex)
                .collect();
            let width = if n.device_type == DeviceType::EndDevice {
                "1"
            } else if routes.is_empty() {
                "0.5"
            } else {
                "2"
            };
            let (weight, color) = if routes.is_empty() {
                (0, &colors.line.inactive)
            } else {
                (1, &colors.line.active)
            };
            let lqi = &link["linkquality"];
            let label = if routes.is_empty() {
                format!("{lqi}")
            } else {
                format!("{lqi} (routes: {})", routes.join(","))
            };
            let _ = writeln!(
                text,
                "  \"{}\" -> \"{}\" [penwidth={width}, weight={weight}, color=\"{color}\", label=\"{label}\"]",
                n.ieee,
                link["target"].get_str("ieeeAddr").unwrap_or_default()
            );
        }
    }
    text.push('}');
    text.replace('\0', "")
}

/// An approximation of `a.localeCompare(b)`: case-insensitive, lowercase first on a tie.
fn locale_compare(a: &str, b: &str) -> Ordering {
    a.to_lowercase()
        .cmp(&b.to_lowercase())
        .then_with(|| b.cmp(a))
}

/// zigbee2mqtt networkMap `plantuml`: nodes by friendly name.
pub(super) fn plantuml(nodes: &[Node], links: &[Json], now: i64) -> String {
    let mut sorted: Vec<&Node> = nodes.iter().collect();
    sorted.sort_by(|a, b| locale_compare(&a.friendly_name, &b.friendly_name));
    let mut text: Vec<String> = vec![
        "' paste into: https://www.planttext.com/".into(),
        String::new(),
        "@startuml".into(),
    ];
    for n in sorted {
        text.push(format!("card {} [", n.ieee));
        text.push(n.friendly_name.clone());
        text.push("---".into());
        text.push(format!(
            "{} ({}){}",
            n.ieee,
            nwk_hex(n.nwk),
            failed_note(n)
                .map(|f| format!(" failed: {f}"))
                .unwrap_or_default()
        ));
        if n.device_type != DeviceType::Coordinator {
            text.push("---".into());
            text.push(model_label(n));
        }
        text.push("---".into());
        text.push(last_seen_label(n, now));
        text.push("]".into());
        text.push(String::new());
    }
    for l in links {
        text.push(format!(
            "{} --> {}: {}",
            l.get_str("sourceIeeeAddr").unwrap_or_default(),
            l.get_str("targetIeeeAddr").unwrap_or_default(),
            l["lqi"]
        ));
    }
    text.push(String::new());
    text.push("@enduml".into());
    text.join("\n")
}
