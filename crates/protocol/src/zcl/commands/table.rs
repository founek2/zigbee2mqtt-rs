//! Which commands a cluster has for one device: herdsman's cluster table, and the commands the
//! custom clusters of the device's definition add (`Zcl.Utils.getCluster(.., customClusters)`,
//! `getClusterCommand`, `getClusterCommandResponse`).

use std::sync::LazyLock;

use anyhow::{Result, anyhow};
use indexmap::IndexMap;
use serde::Deserialize;
use serde_json::{Map, Value as Json};

use super::{Command, UNSUP_COMMAND, UNSUPPORTED_CLUSTER};
use crate::zcl::clusters::{Clusters, CustomCluster, HERDSMAN};
use crate::zcl::status::status_name;

#[derive(Deserialize)]
struct RawCluster {
    #[serde(rename = "ID")]
    id: Option<u16>,
    #[serde(default)]
    commands: IndexMap<String, Command>,
    #[serde(default, rename = "commandsResponse")]
    commands_response: IndexMap<String, Command>,
}

/// The commands of a cluster of herdsman's table.
struct ClusterCommands {
    name: String,
    id: u16,
    /// client to server
    commands: Vec<Command>,
    /// server to client (herdsman `commandsResponse`)
    responses: Vec<Command>,
}

/// The clusters of herdsman's table in file order.
static COMMANDS: LazyLock<Vec<ClusterCommands>> = LazyLock::new(|| {
    let raw: IndexMap<String, RawCluster> =
        serde_json::from_str(HERDSMAN.clusters.get()).expect("herdsman_clusters.json clusters");
    raw.into_iter()
        .filter_map(|(name, c)| {
            Some(ClusterCommands {
                name,
                id: c.id?,
                commands: c.commands.into_values().collect(),
                responses: c.commands_response.into_values().collect(),
            })
        })
        .collect()
});

/// The commands of one cluster as a device knows it.
pub struct CommandSet<'a> {
    pub name: &'a str,
    pub id: u16,
    /// client to server
    commands: Vec<&'a Command>,
    /// server to client (herdsman `commandsResponse`)
    responses: Vec<&'a Command>,
}

/// herdsman's `{...existing, ...added}` of commands keyed by name: a command of `added` replaces
/// the one of `base` with its name (in its place), the others follow.
fn merge<'a>(base: &'a [Command], added: &'a [Command]) -> Vec<&'a Command> {
    let mut out: Vec<&Command> = base.iter().collect();
    for c in added {
        match out.iter_mut().find(|e| e.name == c.name) {
            Some(e) => *e = c,
            None => out.push(c),
        }
    }
    out
}

impl<'a> CommandSet<'a> {
    fn standard(c: &'a ClusterCommands) -> Self {
        Self {
            name: &c.name,
            id: c.id,
            commands: c.commands.iter().collect(),
            responses: c.responses.iter().collect(),
        }
    }

    /// A custom cluster: one named like a cluster of herdsman's table extends it (herdsman's
    /// `addCustomCluster` merges the commands), any other replaces the cluster with its ID.
    fn custom(c: &'a CustomCluster) -> Self {
        let base = COMMANDS.iter().find(|s| s.name == c.name);
        Self {
            name: &c.name,
            id: c.id,
            commands: merge(base.map_or(&[], |b| &b.commands), &c.commands),
            responses: merge(base.map_or(&[], |b| &b.responses), &c.commands_response),
        }
    }

    /// The commands of one direction (`server_to_client`: herdsman's `commandsResponse`).
    pub fn list(&self, server_to_client: bool) -> &[&'a Command] {
        if server_to_client {
            &self.responses
        } else {
            &self.commands
        }
    }

    /// The command `key`: a name, or the command ID (the first with it).
    fn find(&self, server_to_client: bool, key: &Json) -> Option<&'a Command> {
        let list = self.list(server_to_client).iter().copied();
        match key {
            Json::Number(n) => {
                let id = n.as_u64()?;
                list.into_iter().find(|c| u64::from(c.id) == id)
            }
            Json::String(name) => list.into_iter().find(|c| &c.name == name),
            _ => None,
        }
    }
}

impl<'a> Clusters<'a> {
    /// The commands of the cluster with `id` (herdsman `getCluster(id, manufacturerCode,
    /// customClusters)`: a custom cluster first).
    pub fn commands_by_id(
        &self,
        id: u16,
        manufacturer_code: Option<u16>,
    ) -> Option<CommandSet<'a>> {
        self.custom_for_id(id, manufacturer_code)
            .map(CommandSet::custom)
            .or_else(|| {
                COMMANDS
                    .iter()
                    .find(|c| c.id == id)
                    .map(CommandSet::standard)
            })
    }

    /// The commands of the cluster named `name` (a custom cluster first).
    pub fn commands_by_name(&self, name: &str) -> Option<CommandSet<'a>> {
        (self.custom.iter().find(|c| c.name == name))
            .map(CommandSet::custom)
            .or_else(|| (COMMANDS.iter().find(|c| c.name == name)).map(CommandSet::standard))
    }

    /// herdsman `Zcl.Utils.getClusterCommand`: the client to server command `key` (a name, or
    /// the command ID) of the cluster `cluster_name` (the cluster with `cluster_id` when the name
    /// isn't a known cluster).
    pub fn find_command(
        &self,
        cluster_name: &str,
        cluster_id: u16,
        key: &Json,
    ) -> Result<&'a Command> {
        let cluster = self
            .commands_by_name(cluster_name)
            .or_else(|| self.commands_by_id(cluster_id, None));
        let found = cluster.as_ref().and_then(|c| c.find(false, key));
        found.ok_or_else(|| {
            let name = cluster.as_ref().map_or(cluster_name, |c| c.name);
            let key = key.as_str().map_or_else(|| key.to_string(), String::from);
            anyhow!("Status '{}' {name}:{key}", status_name(UNSUP_COMMAND))
        })
    }

    /// The cluster ID and the command `command` (a name or an ID) of `cluster` (a name or a
    /// numeric ID).
    pub fn lookup_command(&self, cluster: &str, command: &Json) -> Result<(u16, &'a Command)> {
        let id = self
            .resolve_cluster(cluster)
            .ok_or_else(|| anyhow!("Status '{}' {cluster}", status_name(UNSUPPORTED_CLUSTER)))?;
        Ok((id, self.find_command(cluster, id, command)?))
    }

    /// herdsman `endpoint.command(cluster, command, payload)`: `(cluster ID, command ID, encoded
    /// parameters)`. The cluster is a name (or a numeric ID), the command a name (or its ID),
    /// `payload` an object of parameters (or `null` for none).
    pub fn encode_command(
        &self,
        cluster: &str,
        command: &Json,
        payload: &Json,
    ) -> Result<(u16, u8, Vec<u8>)> {
        let (id, command) = self.lookup_command(cluster, command)?;
        Ok((id, command.id, command.encode_payload(payload)?))
    }

    /// Whether the client to server command `command` of the cluster `cluster_id` has a
    /// response command (herdsman `command.response`): zigbee-herdsman sends no default
    /// response to such a command (`Device.onZclData`).
    pub fn has_response(
        &self,
        cluster_id: u16,
        manufacturer_code: Option<u16>,
        command: u8,
    ) -> bool {
        self.commands_by_id(cluster_id, manufacturer_code)
            .and_then(|c| c.find(false, &Json::from(command)))
            .is_some_and(|c| c.response.is_some())
    }

    /// The command `command` of the cluster `cluster_id` a device sent, with its parameters
    /// (`server_to_client`: one of herdsman's `commandsResponse`), or `None` when herdsman can't
    /// parse it (`ZclFrame.fromBuffer` with the device's custom clusters).
    pub fn decode_command(
        &self,
        cluster_id: u16,
        manufacturer_code: Option<u16>,
        server_to_client: bool,
        command: u8,
        payload: &[u8],
    ) -> Option<(&'a str, Map<String, Json>)> {
        let cluster = self.commands_by_id(cluster_id, manufacturer_code)?;
        let command = cluster.find(server_to_client, &Json::from(command))?;
        Some((command.name.as_str(), command.decode(payload)?))
    }
}

/// [`Clusters::has_response`] of herdsman's table.
pub fn has_response(cluster_id: u16, command: u8) -> bool {
    Clusters::default().has_response(cluster_id, None, command)
}

/// [`Clusters::lookup_command`] of herdsman's table.
pub fn lookup(cluster: &str, command: Json) -> Result<(u16, &'static Command)> {
    Clusters::default().lookup_command(cluster, &command)
}

/// The ID of the command `command` (a name or an ID) of `cluster` in herdsman's table.
pub fn command_id(cluster: &str, command: impl Into<Json>) -> Result<u8> {
    lookup(cluster, command.into()).map(|(_, c)| c.id)
}

/// [`Clusters::encode_command`] of herdsman's table.
pub fn encode_command(
    cluster: &str,
    command: impl Into<Json>,
    payload: &Json,
) -> Result<(u16, u8, Vec<u8>)> {
    Clusters::default().encode_command(cluster, &command.into(), payload)
}

#[cfg(test)]
mod tests;
