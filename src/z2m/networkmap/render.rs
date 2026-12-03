//! The text formats of the network map: graphviz and plantuml.

use std::fmt::Write;

use serde_json::Value as Json;

use super::Node;
use crate::types::DeviceType;

/// The definition line of a node: `<vendor> <description> (<model>)`.
fn model_label(n: &Node) -> String {
    n.definition
        .as_ref()
        .map(|d| {
            format!(
                "{} {} ({})",
                d["vendor"].as_str().unwrap_or_default(),
                d["description"].as_str().unwrap_or_default(),
                d["model"].as_str().unwrap_or_default()
            )
        })
        .unwrap_or_else(|| "No model information".into())
}

pub(super) fn graphviz(nodes: &[Node], links: &[Json]) -> String {
    let mut s = String::from("digraph G {\nnode[shape=record];\n");
    for n in nodes {
        let model = model_label(n);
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

pub(super) fn plantuml(nodes: &[Node], links: &[Json]) -> String {
    let mut s = String::from("' paste into: https://www.planttext.com/\n\n@startuml\n");
    for n in nodes {
        let model = model_label(n);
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
