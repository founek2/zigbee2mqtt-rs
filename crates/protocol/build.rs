//! Generates `$OUT_DIR/zcl_commands.rs` from `src/zcl/herdsman_clusters.json`: one
//! module per cluster (`gen_level_ctrl`) with one struct per cluster specific command
//! (`MoveToLevel { level, transtime, options_mask, options_override }`) implementing
//! `ClusterCommand` (see `src/zcl/specific.rs`, which includes the file).

use std::collections::BTreeSet;
use std::fmt::Write;
use std::path::Path;

use serde_json::Value as Json;

const KEYWORDS: &[&str] = &[
    "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "do", "dyn",
    "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl", "in", "let",
    "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub", "ref", "return",
    "static", "struct", "trait", "true", "try", "type", "typeof", "unsafe", "unsized", "use",
    "virtual", "where", "while", "yield",
];

/// `moveToLevel` → `move_to_level`, `ssIasZone` → `ss_ias_zone`, `colorXY` → `color_xy`.
fn snake(name: &str) -> String {
    let chars: Vec<char> = name.chars().collect();
    let mut out = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if !c.is_ascii_alphanumeric() {
            out.push('_');
            continue;
        }
        if c.is_ascii_uppercase() && i > 0 {
            let prev = chars[i - 1];
            let next_lower = chars.get(i + 1).is_some_and(char::is_ascii_lowercase);
            if prev.is_ascii_lowercase()
                || prev.is_ascii_digit()
                || (prev.is_ascii_uppercase() && next_lower)
            {
                out.push('_');
            }
        }
        out.push(c.to_ascii_lowercase());
    }
    if out.starts_with(|c: char| c.is_ascii_digit()) {
        out.insert(0, '_');
    }
    out
}

/// `move_to_level` → `MoveToLevel`.
fn pascal(name: &str) -> String {
    snake(name)
        .split('_')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let mut c = p.chars();
            c.next()
                .map(|f| f.to_ascii_uppercase().to_string() + c.as_str())
                .unwrap_or_default()
        })
        .collect()
}

fn field_name(name: &str) -> String {
    let s = snake(name);
    match s.as_str() {
        "self" | "super" | "crate" => format!("{s}_"),
        k if KEYWORDS.contains(&k) => format!("r#{s}"),
        _ => s,
    }
}

/// The Rust type of a herdsman parameter type and the `put` writer for it (`None`: herdsman's
/// "no data", nothing is written).
fn rust_type(data_type: u64, context: &str) -> Option<(&'static str, &'static str)> {
    Some(match data_type {
        0x10 => ("bool", "bool"),
        0x08 | 0x18 | 0x20 | 0x30 => ("u8", "u8"),
        0x09 | 0x19 | 0x21 | 0x31 | 0xe8 | 0xe9 => ("u16", "u16"),
        0x0a | 0x1a | 0x22 => ("u32", "u24"),
        0x0b | 0x1b | 0x23 | 0xe0..=0xe2 | 0xea => ("u32", "u32"),
        0x28 => ("i8", "i8"),
        0x29 => ("i16", "i16"),
        0x41 => ("Vec<u8>", "octet_str"),
        0x42 => ("String", "char_str"),
        0xf0 => ("u64", "ieee"),
        0xf1 => ("[u8; 16]", "key"),
        0xff => return None,
        // LIST_UINT8, BUFFER: written as they are
        1001 | 1008 => ("Vec<u8>", "bytes"),
        1002 => ("Vec<u16>", "list_u16"),
        1003 => ("Vec<u32>", "list_u24"),
        1004 => ("Vec<u32>", "list_u32"),
        1005 => ("Vec<ZoneInfo>", "zone_infos"),
        1009 => ("GpdFrame", "gpd_frame"),
        1006 => ("Vec<ExtensionFieldSet>", "extension_field_sets"),
        1007 => ("Vec<ThermoTransition>", "thermo_transitions"),
        1011 => ("Vec<TuyaDatapointValue>", "tuya_datapoint_values"),
        other => panic!(
            "{context}: parameter type {other} has no Rust type, add it to build/zcl_commands.rs"
        ),
    })
}

struct Field {
    herdsman: String,
    name: String,
    ty: &'static str,
    writer: &'static str,
    /// herdsman `conditions`: the field is an `Option`, written when set
    conditions: Option<String>,
}

fn fields(cluster: &str, command: &str, parameters: &[Json]) -> Vec<Field> {
    let mut seen = BTreeSet::new();
    let mut out = vec![];
    for p in parameters {
        let herdsman = p["name"].as_str().expect("parameter name").to_string();
        let context = format!("{cluster}.{command}.{herdsman}");
        let data_type = p["type"].as_u64().expect("parameter type");
        let Some((ty, writer)) = rust_type(data_type, &context) else {
            continue;
        };
        let name = field_name(&herdsman);
        // herdsman lists a parameter twice, with the same type, when either of two conditions
        // lets it in (greenPower `pairing` `sinkIEEEAddr`): one field, at its first place
        if let Some(first) = out
            .iter_mut()
            .find(|f: &&mut Field| f.herdsman == herdsman && f.ty == ty)
        {
            let more = p.get("conditions").map(Json::to_string).unwrap_or_default();
            if let Some(c) = &mut first.conditions {
                c.push_str(" or ");
                c.push_str(&more);
            }
            continue;
        }
        let conditions = p
            .get("conditions")
            .and_then(Json::as_array)
            .filter(|c| !c.is_empty())
            .map(|c| Json::Array(c.clone()).to_string());
        out.push(Field {
            herdsman,
            name,
            ty,
            writer,
            conditions,
        });
    }
    // herdsman lists a parameter twice when its type depends on a condition
    // (piPartition `partitionIndicator`): the fields get the writer as suffix
    let names: Vec<String> = out.iter().map(|f| f.name.clone()).collect();
    for f in &mut out {
        if names.iter().filter(|n| **n == f.name).count() > 1 {
            f.name = format!("{}_{}", f.name, f.writer);
        }
        assert!(
            seen.insert(f.name.clone()),
            "{cluster}.{command}: duplicate field {}",
            f.name
        );
    }
    out
}

/// Where a generated struct goes: a client to server command of the cluster's module, or a
/// server to client one (herdsman `commandsResponse`) of its `response` submodule.
#[derive(Clone, Copy, PartialEq)]
enum Direction {
    ClientToServer,
    ServerToClient,
}

fn write_struct(
    out: &mut String,
    samples: &mut Vec<String>,
    module: &str,
    cluster: &str,
    cluster_id: u64,
    command: &Json,
    direction: Direction,
) {
    let name = command["name"].as_str().expect("command name");
    let ty = pascal(name);
    let params = command
        .get("parameters")
        .and_then(Json::as_array)
        .cloned()
        .unwrap_or_default();
    let fields = fields(cluster, name, &params);
    let mut body = String::new();
    write_struct_body(&mut body, cluster, cluster_id, command, &fields, direction);
    let (indent, path) = match direction {
        Direction::ClientToServer => ("", format!("{module}::{ty}")),
        Direction::ServerToClient => ("    ", format!("{module}::response::{ty}")),
    };
    for line in body.lines() {
        if !line.is_empty() {
            out.push_str(indent);
        }
        out.push_str(line);
        out.push('\n');
    }
    samples.push(if fields.is_empty() {
        path
    } else {
        format!("{path}::default()")
    });
}

/// One struct and its impls, as items of a cluster module.
fn write_struct_body(
    out: &mut String,
    cluster: &str,
    cluster_id: u64,
    command: &Json,
    fields: &[Field],
    direction: Direction,
) {
    let name = command["name"].as_str().expect("command name");
    let id = command["ID"].as_u64().expect("command ID");
    let ty = pascal(name);
    let w = |out: &mut String, s: String| out.push_str(&s);
    let what = match direction {
        Direction::ClientToServer => "command",
        Direction::ServerToClient => "server to client command",
    };
    w(
        out,
        format!("    /// herdsman `{cluster}.{name}` ({what} {id:#04x}).\n"),
    );
    w(
        out,
        "    #[derive(Clone, Debug, Default, PartialEq)]\n".into(),
    );
    w(
        out,
        "    #[cfg_attr(test, derive(serde::Serialize))]\n".into(),
    );
    if fields.is_empty() {
        w(out, format!("    pub struct {ty};\n"));
    } else {
        w(out, format!("    pub struct {ty} {{\n"));
        for f in fields {
            let serde_name = f.name.trim_start_matches("r#");
            if serde_name != f.herdsman {
                w(
                    out,
                    format!(
                        "        #[cfg_attr(test, serde(rename = {:?}))]\n",
                        f.herdsman
                    ),
                );
            }
            let ty = match &f.conditions {
                Some(c) => {
                    w(
                        out,
                        format!("        /// Written when set (herdsman conditions: `{c}`).\n"),
                    );
                    w(out, "        #[cfg_attr(test, serde(skip_serializing_if = \"Option::is_none\"))]\n".into());
                    if f.writer == "ieee" {
                        w(out, "        #[cfg_attr(test, serde(serialize_with = \"super::ser_opt_ieee\"))]\n".into());
                    }
                    format!("Option<{}>", f.ty)
                }
                None => {
                    if f.writer == "ieee" {
                        w(out, "        #[cfg_attr(test, serde(serialize_with = \"super::ser_ieee\"))]\n".into());
                    }
                    f.ty.to_string()
                }
            };
            w(out, format!("        pub {}: {ty},\n", f.name));
        }
        w(out, "    }\n".into());
    }
    let optional = |n: &str| fields.iter().any(|f| f.name == n && f.conditions.is_some());
    if optional("options_mask") && optional("options_override") {
        w(out, format!("    impl WithOptions for {ty} {{\n"));
        // `..self` only for the other parameters (genLevelCtrl `stop` has none)
        let rest = if fields.len() > 2 {
            "                ..self\n"
        } else {
            ""
        };
        w(
            out,
            format!(
                "        fn with_options(self) -> Self {{\n            Self {{\n                options_mask: Some(0),\n                options_override: Some(0),\n{rest}            }}\n        }}\n    }}\n"
            ),
        );
    }
    w(out, format!("    impl ClusterCommand for {ty} {{\n"));
    w(
        out,
        format!("        const CLUSTER: &'static str = {cluster:?};\n"),
    );
    w(
        out,
        format!("        const CLUSTER_ID: u16 = {cluster_id:#06x};\n"),
    );
    w(out, format!("        const ID: u8 = {id:#04x};\n"));
    if direction == Direction::ServerToClient {
        w(out, "        const SERVER_TO_CLIENT: bool = true;\n".into());
    }
    let response = command.get("response").and_then(Json::as_u64);
    if response.is_some() {
        w(
            out,
            "        fn response() -> Option<u8> {\n            Some(<Self as WithResponse>::RESPONSE)\n        }\n".into(),
        );
    }
    w(out, "        #[cfg(test)]\n".into());
    w(
        out,
        format!("        const NAME: &'static str = {name:?};\n"),
    );
    if fields.is_empty() {
        w(out, "        fn encode(&self, _: &mut Vec<u8>) {}\n".into());
    } else {
        w(
            out,
            "        fn encode(&self, out: &mut Vec<u8>) {\n".into(),
        );
        for f in fields {
            if f.conditions.is_some() {
                w(
                    out,
                    format!(
                        "            if let Some(v) = &self.{} {{\n                put::{}(out, v);\n            }}\n",
                        f.name, f.writer
                    ),
                );
            } else {
                w(
                    out,
                    format!("            put::{}(out, &self.{});\n", f.writer, f.name),
                );
            }
        }
        w(out, "        }\n".into());
    }
    w(out, "    }\n".into());
    if let Some(r) = response {
        w(
            out,
            format!(
                "    impl WithResponse for {ty} {{\n        const RESPONSE: u8 = {r:#04x};\n    }}\n"
            ),
        );
    }
    w(out, "\n".into());
}

/// Writes `$OUT_DIR/zcl_commands.rs`.
fn main() {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let path = Path::new(&manifest_dir).join("src/zcl/herdsman_clusters.json");
    println!("cargo:rerun-if-changed={}", path.display());
    let text = std::fs::read_to_string(&path).expect("herdsman_clusters.json");
    let table: Json = serde_json::from_str(&text).expect("herdsman_clusters.json");
    let clusters = table["clusters"].as_object().expect("clusters");

    let mut out = String::from("// @generated by build.rs from herdsman_clusters.json\n\n");
    let mut samples = vec![];
    let mut modules = BTreeSet::new();
    for (cluster, c) in clusters {
        let list = |key: &str| {
            c.get(key)
                .and_then(Json::as_object)
                .map(|c| c.values().cloned().collect::<Vec<_>>())
                .unwrap_or_default()
        };
        let (commands, responses) = (list("commands"), list("commandsResponse"));
        if commands.is_empty() && responses.is_empty() {
            continue;
        }
        let cluster_id = c["ID"].as_u64().expect("cluster ID");
        let module = field_name(cluster);
        assert!(
            modules.insert(module.clone()),
            "{cluster}: duplicate module {module}"
        );
        writeln!(out, "/// herdsman `{cluster}` ({cluster_id:#06x}) commands.\n#[allow(dead_code, reason = \"the complete herdsman table, of which the code uses a few commands\")]\npub mod {module} {{").expect("write");
        if !commands.is_empty() {
            out.push_str("    use super::*;\n\n");
        }
        for (list, direction) in [
            (&commands, Direction::ClientToServer),
            (&responses, Direction::ServerToClient),
        ] {
            if list.is_empty() {
                continue;
            }
            if direction == Direction::ServerToClient {
                out.push_str("    /// The server to client commands (herdsman `commandsResponse`).\n    pub mod response {\n        use super::super::*;\n\n");
            }
            let mut types = BTreeSet::new();
            for command in list {
                let ty = pascal(command["name"].as_str().expect("command name"));
                assert!(
                    types.insert(ty.clone()),
                    "{cluster}: duplicate command type {ty}"
                );
                write_struct(
                    &mut out,
                    &mut samples,
                    &module,
                    cluster,
                    cluster_id,
                    command,
                    direction,
                );
            }
            if direction == Direction::ServerToClient {
                out.push_str("    }\n");
            }
        }
        out.push_str("}\n\n");
    }
    out.push_str("/// Every command with default parameters (tests compare the typed and the table encoding).\n#[cfg(test)]\npub(super) fn samples() -> Vec<Sample> {\n    vec![\n");
    for s in &samples {
        writeln!(out, "        sample({s}),").expect("write");
    }
    out.push_str("    ]\n}\n");
    let target = Path::new(&std::env::var("OUT_DIR").expect("OUT_DIR")).join("zcl_commands.rs");
    std::fs::write(target, out).expect("writing zcl_commands.rs");
}
