//! Small NCP helpers on top of rsezsp: error context, herdsman's handling of non-fatal statuses,
//! waiting for a stack status. EZSP commands and ids themselves live in rsezsp (vendor/rsezsp).

use std::time::Duration;

use anyhow::{Result, anyhow, bail};
use rsezsp::ezsp::callback::Callback;
use rsezsp::ezsp::command::{ExportKey, ExportKeyResponse, SetValue};
use rsezsp::transport::Transport;
use rsezsp::types::network::{Eui64, ValueId};
use rsezsp::types::security::{SecurityKeyType, SecurityManContext, SecurityManFlags};
use rsezsp::{Command, Ncp, SlStatus};

use crate::types::Ieee;

const NETWORK_TIMEOUT: Duration = Duration::from_secs(10);

pub(super) fn check(status: SlStatus, what: &str) -> Result<()> {
    if status.is_ok() {
        Ok(())
    } else {
        bail!("{what} failed with {status}")
    }
}

pub(super) async fn cmd<T: Transport, C: Command>(
    ncp: &mut Ncp<T>,
    command: C,
    what: &str,
) -> Result<C::Response> {
    ncp.command(command)
        .await
        .map_err(|e| anyhow!("{what}: {e}"))
}

/// herdsman `ezspExportKey` of a core key (network key, TC link key), status checked.
pub(super) async fn export_key<T: Transport>(
    ncp: &mut Ncp<T>,
    key_type: SecurityKeyType,
    what: &str,
) -> Result<ExportKeyResponse> {
    let context = SecurityManContext {
        core_key_type: key_type,
        key_index: 0,
        derived_type: 0,
        eui64: Eui64::new(0),
        multi_network_index: 0,
        flags: SecurityManFlags::NONE,
        psa_key_alg_permission: 0,
    };
    let r = cmd(ncp, ExportKey { context }, what).await?;
    check(r.status, what)?;
    Ok(r)
}

pub(super) async fn set_value<T: Transport>(
    ncp: &mut Ncp<T>,
    value_id: ValueId,
    value: Vec<u8>,
    what: &str,
) -> Result<()> {
    let status = cmd(ncp, SetValue { value_id, value }, what).await?.status;
    check(status, what)
}

/// herdsman `emberSetEzspValue`: the status is only logged (EZSP v13 firmware rejects some values,
/// e.g. `STACK_TOKEN_WRITING` with EzspStatus 0x70 on EmberZNet 7.4.1).
pub(super) async fn try_set_value<T: Transport>(
    ncp: &mut Ncp<T>,
    value_id: ValueId,
    value: Vec<u8>,
    what: &str,
) -> Result<()> {
    let status = cmd(ncp, SetValue { value_id, value }, what).await?.status;
    if !status.is_ok() {
        tracing::debug!("{what}: status {status}");
    }
    Ok(())
}

/// Polls callbacks until a stack status `wanted` accepts arrives (e.g.
/// [`SlStatus::is_network_up`]); other callbacks are kept for later.
pub(super) async fn wait_stack_status<T: Transport>(
    ncp: &mut Ncp<T>,
    wanted: fn(SlStatus) -> bool,
    pending: &mut Vec<Callback>,
    what: &str,
) -> Result<()> {
    let deadline = tokio::time::Instant::now() + NETWORK_TIMEOUT;
    while tokio::time::Instant::now() < deadline {
        for cb in ncp
            .poll(Duration::from_millis(250))
            .await
            .map_err(|e| anyhow!("{what}: {e}"))?
        {
            match cb {
                Callback::StackStatus { status } if wanted(status) => return Ok(()),
                Callback::StackStatus { status } => {
                    tracing::debug!("{what}: stack status {status}");
                }
                other => pending.push(other),
            }
        }
    }
    bail!("{what}: timeout waiting for stack status")
}

/// An IEEE address / extended PAN id in wire (little endian) byte order as `0x...`.
pub(super) fn wire_to_hex(wire: [u8; 8]) -> String {
    Ieee(u64::from_le_bytes(wire)).to_string()
}
