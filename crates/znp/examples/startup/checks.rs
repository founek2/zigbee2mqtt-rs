//! The bring-up checks, one per ZNP conversation.

use std::time::Duration;

use tokio::sync::mpsc::UnboundedReceiver;
use zigbee_znp::client::{Znp, ZnpEvent};
use zigbee_znp::ids::{self, addr_mode, state, status};
use zigbee_znp::{Indication, Request};

/// AF_REGISTER: the endpoint already exists (also returned by a re-run).
const STATUS_ALREADY_REGISTERED: u8 = 0xb8;
/// AF_DEFAULT_RADIUS (`DEF_NWK_RADIUS`)
const DEFAULT_RADIUS: u8 = 30;
/// The options Z-Stack's `AF_DATA_REQUEST` receives from zigbee-herdsman for a
/// normal cluster: no APS acknowledgement or route discovery requested by the
/// host.
const AF_OPTIONS: u8 = 0;

pub(super) fn product_name(product: u8) -> &'static str {
    match product {
        ids::product::ZSTACK_12 => "Z-Stack 1.2",
        ids::product::ZSTACK_3X0 => "Z-Stack 3.x.0",
        ids::product::ZSTACK_30X => "Z-Stack 3.0.x",
        _ => "Z-Stack (unknown product)",
    }
}

fn state_name(value: u8) -> &'static str {
    match value {
        state::HOLD => "hold",
        state::COORD_STARTING => "coordinator starting",
        state::ZB_COORD => "coordinator",
        _ => "other",
    }
}

fn status_name(value: u8) -> &'static str {
    match value {
        status::SUCCESS => "success",
        status::FAILURE => "failure",
        status::MAC_NO_ACK => "MAC_NO_ACK",
        status::APS_NO_ACK => "APS_NO_ACK",
        status::NWK_NO_ROUTE => "NWK_NO_ROUTE",
        _ => "status",
    }
}

/// Reads the coordinator's IEEE address and state (`UTIL_GET_DEVICE_INFO`).
pub(super) async fn device_info(znp: &Znp, step: &mut Checklist) -> Option<u8> {
    match znp.request_ok(Request::UtilGetDeviceInfo).await {
        Ok(data) => match parse_device_info(&data) {
            Ok((ieee, state)) => {
                println!(
                    "   coordinator 0x{ieee:016x}, state {state:#04x} ({})",
                    state_name(state)
                );
                step.pass("UTIL_GET_DEVICE_INFO");
                Some(state)
            }
            Err(e) => {
                step.fail("UTIL_GET_DEVICE_INFO", &e);
                None
            }
        },
        Err(e) => {
            step.fail("UTIL_GET_DEVICE_INFO", &e.to_string());
            None
        }
    }
}

fn parse_device_info(data: &[u8]) -> Result<(u64, u8), String> {
    // status (1), IEEE (8), short address (2), device type (1), state (1), ...
    let ieee = data
        .get(1..9)
        .ok_or_else(|| format!("short UTIL_GET_DEVICE_INFO response ({} bytes)", data.len()))?;
    let ieee = u64::from_le_bytes(
        ieee.try_into()
            .map_err(|_| "short UTIL_GET_DEVICE_INFO IEEE address".to_string())?,
    );
    let state = *data
        .get(12)
        .ok_or_else(|| format!("short UTIL_GET_DEVICE_INFO response ({} bytes)", data.len()))?;
    Ok((ieee, state))
}

/// `ZDO_STARTUP_FROM_APP` resumes the network stored in the dongle.
pub(super) async fn resume_network(
    znp: &Znp,
    events: &mut UnboundedReceiver<ZnpEvent>,
    pending: &mut Vec<Indication>,
    step: &mut Checklist,
) {
    match znp.request(Request::ZdoStartupFromApp { delay: 100 }).await {
        Ok(response) => {
            let code = response.first().copied().unwrap_or(status::SUCCESS);
            // SUCCESS and FAILURE both mean "started or already starting" in
            // zigbee-herdsman's zstack adapter; other values are a real error.
            if code != status::SUCCESS && code != status::FAILURE {
                step.fail(
                    "ZDO_STARTUP_FROM_APP (resume)",
                    &format!("status {code:#04x}"),
                );
                return;
            }
            match wait_for_indication(
                events,
                pending,
                Duration::from_secs(60),
                "coordinator state",
                |i| matches!(i, Indication::StateChange { state } if *state == state::ZB_COORD),
            )
            .await
            {
                Ok(_) => {
                    println!("   resumed the stored network");
                    step.pass("ZDO_STARTUP_FROM_APP (resume)");
                }
                Err(e) => step.fail("ZDO_STARTUP_FROM_APP (resume)", &e),
            }
        }
        Err(e) => step.fail("ZDO_STARTUP_FROM_APP (resume)", &e.to_string()),
    }
}

/// Reads the PAN, extended PAN and channel (`ZDO_EXT_NWK_INFO`).
pub(super) async fn ext_nwk_info(znp: &Znp, step: &mut Checklist) {
    match znp.request(Request::ZdoExtNwkInfo).await {
        Ok(data) => match parse_ext_nwk_info(&data) {
            Ok((pan, extended_pan, channel, state)) => {
                println!(
                    "   PAN 0x{pan:04x}, channel {channel}, extended PAN 0x{extended_pan:016x}, state {state:#04x}"
                );
                if channel == 0 || pan == 0xffff {
                    step.fail("ZDO_EXT_NWK_INFO", "the coordinator has no network");
                } else {
                    step.pass("ZDO_EXT_NWK_INFO");
                }
            }
            Err(e) => step.fail("ZDO_EXT_NWK_INFO", &e),
        },
        Err(e) => step.fail("ZDO_EXT_NWK_INFO", &e.to_string()),
    }
}

fn parse_ext_nwk_info(data: &[u8]) -> Result<(u16, u64, u8, u8), String> {
    // status (2), state (1), PAN (2), 0xfffe (2), extended PAN (8), ...,
    // channel (1).
    let field = |range: std::ops::Range<usize>| {
        data.get(range)
            .ok_or_else(|| format!("short ZDO_EXT_NWK_INFO response ({} bytes)", data.len()))
    };
    let pan = field(3..5)?;
    let pan = u16::from_le_bytes([pan[0], pan[1]]);
    let mut extended: [u8; 8] = field(7..15)?
        .try_into()
        .map_err(|_| "short extended PAN id".to_string())?;
    extended.reverse();
    let state = *field(2..3)?
        .first()
        .ok_or_else(|| "short ZDO_EXT_NWK_INFO state".to_string())?;
    let channel = *field(23..24)?
        .first()
        .ok_or_else(|| "short ZDO_EXT_NWK_INFO channel".to_string())?;
    Ok((pan, u64::from_be_bytes(extended), channel, state))
}

/// Registers the coordinator's endpoint 1, the source of the example's ZCL
/// command (also the endpoint zigbee-herdsman registers for Home Automation).
pub(super) async fn register_endpoint(znp: &Znp, step: &mut Checklist) {
    match znp
        .request(Request::AfRegister {
            endpoint: 1,
            profile: 0x0104,
            device_id: 0x0005,
            version: 0,
            input_clusters: vec![],
            output_clusters: vec![],
        })
        .await
    {
        Ok(response) => match response.first().copied() {
            Some(status::SUCCESS) | None => step.pass("AF_REGISTER (endpoint 1)"),
            Some(STATUS_ALREADY_REGISTERED) => {
                println!("   endpoint 1 already registered");
                step.pass("AF_REGISTER (endpoint 1, already registered)");
            }
            Some(code) => step.fail("AF_REGISTER (endpoint 1)", &format!("status {code:#04x}")),
        },
        Err(e) => step.fail("AF_REGISTER (endpoint 1)", &e.to_string()),
    }
}

/// Opens the network for joining, and watches what arrives.
///
/// The request opens the MAC association window on every router including
/// the coordinator. With address mode BROADCAST and 0xfffc this is what
/// zigbee-herdsman sends (`ZDO_MGMT_PERMIT_JOIN_REQ`).
pub(super) async fn open_for_joining(
    znp: &Znp,
    events: &mut UnboundedReceiver<ZnpEvent>,
    step: &mut Checklist,
) {
    println!("\n=== opening the join window ===");
    match znp
        .request_ok(Request::ZdoMgmtPermitJoin {
            addr_mode: addr_mode::BROADCAST,
            destination: 0xfffc,
            duration: 240,
            tc_significance: 1,
        })
        .await
    {
        Ok(_) => {
            step.pass("ZDO_MGMT_PERMIT_JOIN_REQ (240s)");
            println!("\n   put the device in pairing mode now\n");
        }
        Err(e) => {
            step.fail("ZDO_MGMT_PERMIT_JOIN_REQ", &e.to_string());
            return;
        }
    }

    let deadline = tokio::time::Instant::now() + Duration::from_secs(240);
    let mut joined = None;
    while tokio::time::Instant::now() < deadline {
        let event = match tokio::time::timeout_at(deadline, events.recv()).await {
            Ok(Some(event)) => event,
            Ok(None) => {
                step.fail("device join", "adapter stopped");
                return;
            }
            Err(_) => break,
        };
        match event {
            ZnpEvent::Indication(indication) => {
                println!("   {indication:?}");
                if let Indication::TcDevice { nwk, ieee, .. } = &indication {
                    joined = Some((*nwk, *ieee));
                }
            }
            ZnpEvent::Down(why) => {
                step.fail("device join", &format!("port down: {why}"));
                return;
            }
        }
        if joined.is_some() {
            break;
        }
    }

    match joined {
        Some((nwk, ieee)) => {
            step.pass("device join (ZDO_TC_DEV_IND)");
            println!("\n   joined: 0x{:016x} at 0x{nwk:04x}", ieee.0);
            println!("   to command it:  --onoff 0x{nwk:04x} on\n");
        }
        None => step.fail("device join", "no ZDO_TC_DEV_IND within 240s"),
    }
}

/// Closes the join window (`permit_joining(0)`).
pub(super) async fn close_joining(znp: &Znp, step: &mut Checklist) {
    println!("\n=== closing the join window ===");
    match znp
        .request_ok(Request::ZdoMgmtPermitJoin {
            addr_mode: addr_mode::BROADCAST,
            destination: 0xfffc,
            duration: 0,
            tc_significance: 1,
        })
        .await
    {
        Ok(_) => step.pass("ZDO_MGMT_PERMIT_JOIN_REQ(0) (window closed)"),
        Err(e) => step.fail("ZDO_MGMT_PERMIT_JOIN_REQ(0)", &e.to_string()),
    }
}

/// Sends a `genOnOff` command to a joined device.
///
/// # This crate does not do ZCL
///
/// The three payload bytes below are a ZCL frame, hand-built here because
/// `zigbee-znp` deliberately has no ZCL layer: it sends APS payloads and what
/// is inside them is the caller's business. A real application would build
/// this with a ZCL library. Doing it inline in an example is the honest way to
/// show where the boundary is.
///
/// This physically actuates the device.
pub(super) async fn send_onoff(
    znp: &Znp,
    events: &mut UnboundedReceiver<ZnpEvent>,
    nwk: u16,
    on: bool,
    step: &mut Checklist,
) {
    // ZCL: frame control 0x01 (cluster-specific, client to server), a
    // transaction sequence number, then the command -- 0x00 off, 0x01 on.
    let zcl = vec![0x01, 0x42, u8::from(on)];
    let trans_id = 0x42;
    let label = if on {
        "AF_DATA_REQUEST (on)"
    } else {
        "AF_DATA_REQUEST (off)"
    };
    match znp
        .request_ok(Request::AfDataRequest {
            destination: nwk,
            destination_endpoint: 1,
            source_endpoint: 1,
            cluster: 0x0006,
            trans_id,
            options: AF_OPTIONS,
            radius: DEFAULT_RADIUS,
            data: zcl,
        })
        .await
    {
        Ok(_) => step.pass(label),
        Err(e) => {
            step.fail(label, &e.to_string());
            return;
        }
    }

    // Delivery is reported separately and asynchronously, with the
    // transaction id echoed in AF_DATA_CONFIRM. A sleepy device has to poll
    // its parent before it hears anything, so this can take a while.
    println!("   waiting for AF_DATA_CONFIRM...");
    let deadline = tokio::time::Instant::now() + Duration::from_secs(40);
    let mut outcome = None;
    while outcome.is_none() && tokio::time::Instant::now() < deadline {
        match tokio::time::timeout_at(deadline, events.recv()).await {
            Ok(Some(ZnpEvent::Indication(indication))) => {
                println!("   {indication:?}");
                if let Indication::DataConfirm {
                    status,
                    endpoint,
                    trans_id: id,
                } = &indication
                {
                    if *id == trans_id {
                        outcome = Some((*status, *endpoint));
                        break;
                    }
                }
            }
            Ok(Some(ZnpEvent::Down(why))) => {
                step.fail("AF_DATA_CONFIRM", &format!("port down: {why}"));
                return;
            }
            Ok(None) => {
                step.fail("AF_DATA_CONFIRM", "adapter stopped");
                return;
            }
            Err(_) => break,
        }
    }

    match outcome {
        Some((status::SUCCESS, endpoint)) => {
            println!("   delivered (endpoint {endpoint})");
            step.pass("AF_DATA_CONFIRM (delivered)");
        }
        Some((code, _)) => step.fail(
            "AF_DATA_CONFIRM",
            &format!("not delivered: {} (status {code:#04x})", status_name(code)),
        ),
        None => step.fail(
            "AF_DATA_CONFIRM",
            "no AF_DATA_CONFIRM within 40s (the device may never have polled)",
        ),
    }
}

/// Waits for one indication, keeping the others for the final report.
pub(super) async fn wait_for_indication(
    events: &mut UnboundedReceiver<ZnpEvent>,
    pending: &mut Vec<Indication>,
    timeout: Duration,
    what: &str,
    mut matches: impl FnMut(&Indication) -> bool,
) -> Result<Indication, String> {
    let deadline = tokio::time::Instant::now() + timeout;
    loop {
        let event = tokio::time::timeout_at(deadline, events.recv())
            .await
            .map_err(|_| format!("timeout waiting for {what}"))?;
        match event {
            Some(ZnpEvent::Indication(indication)) if matches(&indication) => {
                return Ok(indication);
            }
            Some(ZnpEvent::Indication(indication)) => pending.push(indication),
            Some(ZnpEvent::Down(why)) => return Err(format!("port down: {why}")),
            None => return Err("adapter stopped".into()),
        }
    }
}

pub(super) fn drain_events(
    events: &mut UnboundedReceiver<ZnpEvent>,
    pending: &mut Vec<Indication>,
) {
    while let Ok(event) = events.try_recv() {
        match event {
            ZnpEvent::Indication(indication) => pending.push(indication),
            ZnpEvent::Down(why) => println!("   port down: {why}"),
        }
    }
}

/// Records what actually passed, so the summary cannot overstate it.
pub(super) struct Checklist {
    lines: Vec<(String, bool)>,
}

impl Checklist {
    pub(super) fn new() -> Self {
        Self { lines: Vec::new() }
    }

    pub(super) fn pass(&mut self, name: &str) {
        println!("{name:<44} PASS");
        self.lines.push((name.to_owned(), true));
    }

    pub(super) fn fail(&mut self, name: &str, reason: &str) {
        println!("{name:<44} FAIL  {reason}");
        self.lines.push((name.to_owned(), false));
    }

    pub(super) fn report(&self) {
        let passed = self.lines.iter().filter(|(_, ok)| *ok).count();
        println!("\n=== {passed}/{} passed ===", self.lines.len());
        for (name, ok) in &self.lines {
            println!("  {} {name}", if *ok { "PASS" } else { "FAIL" });
        }
    }
}
