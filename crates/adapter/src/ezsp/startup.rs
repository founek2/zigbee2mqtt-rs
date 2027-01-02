//! Network startup, mirroring zigbee-herdsman's ember adapter (`initEzsp` / `initTrustCenter` /
//! `formNetwork` / `initNCPConcentrator`).

use std::path::Path;
use std::time::Duration;

use anyhow::{Result, bail};
use rsezsp::ezsp::callback::Callback;
use rsezsp::ezsp::command::{
    AddEndpoint, ClearKeyTable, FormNetwork, GetNetworkParameters, LeaveNetwork, NetworkInit,
    SetConcentrator, SetConfigurationValue, SetInitialSecurityState, SetManufacturerCode,
    SetMulticastTableEntry, SetPolicy, SetSourceRouteDiscoveryMode,
};
use rsezsp::transport::Transport;
use rsezsp::types::network::{
    ConcentratorType, ConfigId, Decision, NetworkInitBitmask, NetworkParameters, NodeType,
    PolicyId, SourceRouteDiscoveryMode, ValueId,
};
use rsezsp::types::security::{
    ExtendedSecurityBitmask, InitialSecurityBitmask, InitialSecurityState, SecurityKey,
    SecurityKeyType,
};
use rsezsp::{Eui64, Ncp, SlStatus};

use super::commands::{
    check, cmd, export_key, set_value, try_set_value, wait_stack_status, wire_to_hex,
};
use crate::NetworkConfig;
use crate::backup::CoordinatorBackup;
use crate::{COORDINATOR_ENDPOINT, HA_PROFILE, StartResult};
use protocol::green_power;

const SILICON_LABS_MANUFACTURER_CODE: u16 = 0x1049;
const ALL_CHANNELS_MASK: u32 = 0x07ff_f800;

/// `initEzsp` (the part before the trust center). Returns the groups in the NCP's multicast
/// table, by index.
pub(super) async fn init_ezsp<T: Transport>(ncp: &mut Ncp<T>) -> Result<Vec<u16>> {
    for (config_id, value) in [
        (ConfigId::TRUST_CENTER_ADDRESS_CACHE_SIZE, 2),
        (ConfigId::INDIRECT_TRANSMISSION_TIMEOUT, 7680),
        (ConfigId::MAX_HOPS, 30),
        (ConfigId::SUPPORTED_NETWORKS, 1),
    ] {
        set_config(ncp, config_id, value).await;
    }
    set_policy(
        ncp,
        PolicyId::BINDING_MODIFICATION,
        Decision::CHECK_BINDING_MODIFICATIONS,
    )
    .await?;
    set_policy(
        ncp,
        PolicyId::MESSAGE_CONTENTS_IN_CALLBACK,
        Decision::MESSAGE_TAG_ONLY_IN_CALLBACK,
    )
    .await?;
    try_set_value(
        ncp,
        ValueId::TRANSIENT_DEVICE_TIMEOUT,
        10_000u16.to_le_bytes().to_vec(),
        "set transient device timeout",
    )
    .await?;
    let set = cmd(
        ncp,
        SetManufacturerCode {
            code: SILICON_LABS_MANUFACTURER_CODE,
        },
        "set manufacturer code",
    )
    .await?;
    if let Some(status) = set.status.filter(|s| !s.is_ok()) {
        tracing::debug!("set manufacturer code: status {status}");
    }
    for (config_id, value) in [
        (ConfigId::STACK_PROFILE, 2),
        (ConfigId::SECURITY_LEVEL, 5),
        (ConfigId::MAX_END_DEVICE_CHILDREN, 32),
        (ConfigId::END_DEVICE_POLL_TIMEOUT, 8),
        (ConfigId::TRANSIENT_KEY_TIMEOUT_S, 300),
    ] {
        set_config(ncp, config_id, value).await;
    }
    try_set_value(ncp, ValueId::CCA_THRESHOLD, vec![0], "set CCA threshold").await?;

    register_fixed_endpoints(ncp).await
}

/// An endpoint of herdsman ember's `FIXED_ENDPOINTS`.
struct FixedEndpoint {
    endpoint: u8,
    profile_id: u16,
    device_id: u16,
    input_clusters: &'static [u16],
    output_clusters: &'static [u16],
    /// Groups the endpoint receives (the NCP's multicast table).
    groups: &'static [u16],
}

const FIXED_ENDPOINTS: [FixedEndpoint; 2] = [
    FixedEndpoint {
        endpoint: COORDINATOR_ENDPOINT,
        profile_id: HA_PROFILE,
        device_id: 0x65,
        input_clusters: &[0x0000, 0x0003, 0x0006, 0x0008, 0x000a, 0x0019, 0x0300],
        output_clusters: &[
            0x0000, 0x0003, 0x0004, 0x0005, 0x0006, 0x0008, 0x0020, 0x0300, 0x0400, 0x0402, 0x0405,
            0x0406, 0x0500, 0x0702, 0x0b01, 0x0b03, 0x0b04, 0x1000,
        ],
        groups: &[0, 901],
    },
    FixedEndpoint {
        endpoint: green_power::ENDPOINT,
        profile_id: green_power::PROFILE,
        device_id: 0x66,
        input_clusters: &[green_power::CLUSTER],
        output_clusters: &[green_power::CLUSTER],
        groups: &[green_power::GROUP],
    },
];

/// herdsman ember `registerFixedEndpoints`: each endpoint (unless the NCP has it, after a host
/// restart without an NCP reset), then its groups in the multicast table (returned by index).
async fn register_fixed_endpoints<T: Transport>(ncp: &mut Ncp<T>) -> Result<Vec<u16>> {
    let mut groups = vec![];
    for fixed in &FIXED_ENDPOINTS {
        let endpoint = fixed.endpoint;
        let add = AddEndpoint {
            endpoint,
            profile_id: fixed.profile_id,
            device_id: fixed.device_id,
            app_flags: 1,
            input_clusters: fixed.input_clusters.to_vec(),
            output_clusters: fixed.output_clusters.to_vec(),
        };
        let added = cmd(ncp, add, "add endpoint").await?;
        if added.status.is_ok() {
            tracing::debug!("Registered endpoint '{endpoint}'.");
        } else {
            tracing::debug!(
                "Endpoint '{endpoint}' already registered ({}).",
                added.status
            );
        }
        for multicast_id in fixed.groups {
            let entry = SetMulticastTableEntry {
                index: u8::try_from(groups.len())?,
                multicast_id: *multicast_id,
                endpoint,
                network_index: 0,
            };
            let set = cmd(ncp, entry, "set multicast table entry").await?;
            if !set.status.is_ok() {
                bail!(
                    "Failed to register group '{multicast_id}' in multicast table with status={}.",
                    set.status
                );
            }
            groups.push(*multicast_id);
        }
    }
    Ok(groups)
}

async fn set_config<T: Transport>(ncp: &mut Ncp<T>, config_id: ConfigId, value: u16) {
    match ncp
        .command(SetConfigurationValue { config_id, value })
        .await
    {
        Ok(r) if r.status.is_ok() => {}
        Ok(r) => tracing::debug!(
            "NCP rejected config {:#04x}={value}: {}",
            config_id.0,
            r.status
        ),
        Err(e) => tracing::warn!("set config {:#04x} failed: {e}", config_id.0),
    }
}

async fn set_policy<T: Transport>(
    ncp: &mut Ncp<T>,
    policy_id: PolicyId,
    decision: Decision,
) -> Result<()> {
    check(
        cmd(
            ncp,
            SetPolicy {
                policy_id,
                decision,
            },
            "set policy",
        )
        .await?
        .status,
        &format!("set policy {:#04x}", policy_id.0),
    )
}

/// `emberSetJoinPolicy`: USE_PRECONFIGURED_KEY when joins are allowed, ALLOW_REJOINS_ONLY otherwise.
pub(super) async fn set_join_policy<T: Transport>(
    ncp: &mut Ncp<T>,
    allow_joins: bool,
) -> Result<()> {
    let decision = if allow_joins {
        Decision::ALLOW_JOINS.union(Decision::ALLOW_UNSECURED_REJOINS)
    } else {
        Decision::ALLOW_UNSECURED_REJOINS
    };
    set_policy(ncp, PolicyId::TRUST_CENTER, decision).await
}

#[cfg(test)]
/// Only resume the attested NCP. No fallthrough to leave, form, key import or restore.
pub(super) async fn resume_only<T: Transport>(
    ncp: &mut Ncp<T>,
    pending: &mut Vec<Callback>,
) -> Result<Vec<u16>> {
    // Preserve the NCP's child capacity, profile and security configuration.
    // Only re-establish the host endpoints on this cold simulator.
    let groups = register_fixed_endpoints(ncp).await?;
    set_policy(
        ncp,
        PolicyId::TC_KEY_REQUEST,
        Decision::ALLOW_TC_KEY_REQUEST_SAME_KEY,
    )
    .await?;
    set_policy(
        ncp,
        PolicyId::APP_KEY_REQUEST,
        Decision::DENY_APP_KEY_REQUESTS,
    )
    .await?;
    // No new joins or unsecured rejoins during the rehearsal.
    set_policy(ncp, PolicyId::TRUST_CENTER, Decision::default()).await?;
    let init = cmd(
        ncp,
        NetworkInit {
            bitmask: NetworkInitBitmask::PARENT_INFO_IN_TOKEN,
        },
        "resume saved network",
    )
    .await?;
    check(init.status, "resume saved network")?;
    wait_stack_status(
        ncp,
        SlStatus::is_network_up,
        pending,
        "resume saved network",
    )
    .await?;
    Ok(groups)
}

pub(super) async fn export_network_key<T: Transport>(ncp: &mut Ncp<T>) -> Result<[u8; 16]> {
    let r = export_key(ncp, SecurityKeyType::NETWORK, "export network key").await?;
    Ok(*r.key.expose())
}

/// `initTrustCenter`
pub(super) async fn init_trust_center<T: Transport>(
    ncp: &mut Ncp<T>,
    network: &NetworkConfig,
    backup_path: &Path,
    pending: &mut Vec<Callback>,
) -> Result<StartResult> {
    set_policy(
        ncp,
        PolicyId::TC_KEY_REQUEST,
        Decision::ALLOW_TC_KEY_REQUEST_SAME_KEY,
    )
    .await?;
    set_policy(
        ncp,
        PolicyId::APP_KEY_REQUEST,
        Decision::DENY_APP_KEY_REQUESTS,
    )
    .await?;
    set_join_policy(ncp, true).await?;

    let init = cmd(
        ncp,
        NetworkInit {
            bitmask: NetworkInitBitmask::PARENT_INFO_IN_TOKEN
                .union(NetworkInitBitmask::END_DEVICE_REJOIN_ON_REBOOT),
        },
        "network init",
    )
    .await?;
    tracing::debug!("Network init status: {}", init.status);
    let not_joined = init.status.is_not_joined();
    if !init.status.is_ok() && !not_joined {
        bail!("network init failed with {}", init.status);
    }

    let mut left = false;
    if init.status.is_ok() {
        wait_stack_status(ncp, SlStatus::is_network_up, pending, "network init").await?;
        let params = cmd(ncp, GetNetworkParameters, "get network parameters").await?;
        tracing::debug!(
            "Current adapter network: {}, PAN {:#06x}, extended PAN {}",
            params.node_type,
            params.parameters.pan_id,
            wire_to_hex(params.parameters.extended_pan_id)
        );
        let matches = params.status.is_ok()
            && params.node_type == NodeType::COORDINATOR
            && params.parameters.pan_id == network.pan_id
            && params.parameters.extended_pan_id == network.ext_pan_id
            && export_network_key(ncp).await? == network.network_key;
        if !matches {
            tracing::info!("Adapter network does not match config. Leaving network...");
            check(
                cmd(ncp, LeaveNetwork { options: 0 }, "leave network")
                    .await?
                    .status,
                "leave network",
            )?;
            wait_stack_status(ncp, SlStatus::is_network_down, pending, "leave network").await?;
            tokio::time::sleep(Duration::from_millis(200)).await;
            left = true;
        }
    }

    // herdsman reads the backup here at every start, a matching network included: a file that
    // can't be read, or another stack's, stops the start
    let backup = CoordinatorBackup::load_ezsp(backup_path)?;
    if !not_joined && !left {
        tracing::info!("Adapter network matches config.");
        return Ok(StartResult::Resumed);
    }
    match backup {
        Some((b, hashed_tclk)) if b.matches(network) => {
            tracing::info!("Forming from backup.");
            let form = Form {
                from_backup: true,
                network_key: b.network_key,
                key_sequence: b.network_key_sequence,
                key_frame_counter: b.network_key_frame_counter,
                pan_id: b.pan_id,
                extended_pan_id: b.extended_pan_id,
                channel: b.channel,
                tc_link_key: hashed_tclk,
                nwk_update_id: b.nwk_update_id,
            };
            form_network(ncp, form, pending).await?;
            Ok(StartResult::Restored)
        }
        other => {
            tracing::info!(
                "{}",
                if other.is_some() {
                    "Config does not match backup."
                } else {
                    "No valid backup found."
                }
            );
            tracing::warn!(
                "Forming from config: a new network is created, all devices have to be paired again."
            );
            let form = Form {
                from_backup: false,
                network_key: network.network_key,
                key_sequence: 0,
                key_frame_counter: 0,
                pan_id: network.pan_id,
                extended_pan_id: network.ext_pan_id,
                channel: network.channel,
                tc_link_key: rand::random(),
                nwk_update_id: 0,
            };
            form_network(ncp, form, pending).await?;
            Ok(StartResult::Reset)
        }
    }
}

struct Form {
    from_backup: bool,
    network_key: [u8; 16],
    key_sequence: u8,
    key_frame_counter: u32,
    pan_id: u16,
    extended_pan_id: [u8; 8],
    channel: u8,
    tc_link_key: [u8; 16],
    nwk_update_id: u8,
}

/// `formNetwork`
async fn form_network<T: Transport>(
    ncp: &mut Ncp<T>,
    f: Form,
    pending: &mut Vec<Callback>,
) -> Result<()> {
    let mut bitmask = InitialSecurityBitmask::TRUST_CENTER_GLOBAL_LINK_KEY.0
        | InitialSecurityBitmask::HAVE_PRECONFIGURED_KEY.0
        | InitialSecurityBitmask::HAVE_NETWORK_KEY.0
        | InitialSecurityBitmask::TRUST_CENTER_USES_HASHED_LINK_KEY.0
        | InitialSecurityBitmask::REQUIRE_ENCRYPTED_KEY.0;
    if f.from_backup {
        bitmask |= InitialSecurityBitmask::NO_FRAME_COUNTER_RESET.0;
        set_value(
            ncp,
            ValueId::NWK_FRAME_COUNTER,
            f.key_frame_counter.to_le_bytes().to_vec(),
            "set NWK frame counter",
        )
        .await?;
    }
    let state = InitialSecurityState {
        bitmask: InitialSecurityBitmask(bitmask),
        preconfigured_key: SecurityKey::new(f.tc_link_key),
        network_key: SecurityKey::new(f.network_key),
        network_key_sequence_number: f.key_sequence,
        preconfigured_trust_center_eui64: Eui64::new(0),
    };
    check(
        cmd(
            ncp,
            SetInitialSecurityState { state },
            "set initial security state",
        )
        .await?
        .status,
        "set initial security state",
    )?;
    let extended = ExtendedSecurityBitmask::JOINER_GLOBAL_LINK_KEY
        .union(ExtendedSecurityBitmask::NWK_LEAVE_REQUEST_NOT_ALLOWED)
        .0;
    set_value(
        ncp,
        ValueId::EXTENDED_SECURITY_BITMASK,
        extended.to_le_bytes().to_vec(),
        "set extended security bitmask",
    )
    .await?;
    if !f.from_backup {
        let r = cmd(ncp, ClearKeyTable, "clear key table").await?;
        if !r.status.is_ok() {
            tracing::error!("Failed to clear key table: {}", r.status);
        }
    }
    let parameters = NetworkParameters {
        extended_pan_id: f.extended_pan_id,
        pan_id: f.pan_id,
        radio_tx_power: 5,
        radio_channel: f.channel,
        join_method: 0, // MAC association
        nwk_manager_id: 0x0000,
        nwk_update_id: f.nwk_update_id,
        channels: ALL_CHANNELS_MASK,
    };
    check(
        cmd(ncp, FormNetwork { parameters }, "form network")
            .await?
            .status,
        "form network",
    )?;
    wait_stack_status(ncp, SlStatus::is_network_up, pending, "form network").await?;
    try_set_value(
        ncp,
        ValueId::STACK_TOKEN_WRITING,
        vec![1],
        "start writing stack tokens",
    )
    .await?;
    tracing::info!(
        "Network formed: PAN {:#06x}, channel {}",
        f.pan_id,
        f.channel
    );
    Ok(())
}

/// `initNCPConcentrator`
pub(super) async fn init_concentrator<T: Transport>(ncp: &mut Ncp<T>) {
    let c = SetConcentrator {
        on: true,
        concentrator_type: ConcentratorType::HIGH_RAM,
        min_time: 5,
        max_time: 60,
        route_error_threshold: 3,
        delivery_failure_threshold: 1,
        max_hops: 0,
    };
    match ncp.command(c).await {
        Ok(r) if r.status.is_ok() => {}
        Ok(r) => tracing::error!("Failed to set concentrator: {}", r.status),
        Err(e) => tracing::error!("Failed to set concentrator: {e}"),
    }
    match ncp
        .command(SetSourceRouteDiscoveryMode {
            mode: SourceRouteDiscoveryMode::RESCHEDULE,
        })
        .await
    {
        Ok(r) => {
            let ms = r.remaining_time_ms;
            tracing::debug!("Concentrator started, next many-to-one route request in {ms} ms");
        }
        Err(e) => tracing::warn!("Failed to set source route discovery mode: {e}"),
    }
}
