//! Coordinator bring-up against a real Z-Stack dongle.
//!
//! ```text
//! cargo run -p zigbee2mqtt-rs-znp --features tokio-transport --example startup -- /dev/ttyUSB0
//! cargo run -p zigbee2mqtt-rs-znp --features tokio-transport --example startup -- /dev/ttyUSB0 --permit-join
//! cargo run -p zigbee2mqtt-rs-znp --features tokio-transport --example startup -- /dev/ttyUSB0 --close-join
//! cargo run -p zigbee2mqtt-rs-znp --features tokio-transport --example startup -- /dev/ttyUSB0 --onoff 14913 on
//! ```
//!
//! ```text
//! open serial
//!   -> skip the CC2652 bootloader, ping, read SYS_VERSION
//!   -> read the coordinator's address and state
//!   -> resume the stored network when it is not running yet
//!   -> read the network parameters
//!   -> clean shutdown
//! ```
//!
//! Read-only apart from `ZDO_STARTUP_FROM_APP`, which resumes a network the
//! NCP already holds and never forms one, and `AF_REGISTER` for endpoint 1.
//! Nothing here writes to the dongle's tokens, so it is safe to run against a
//! coordinator with devices joined to it.
//!
//! `--permit-join` opens the network for four minutes and reports whatever
//! indications arrive. `--close-join` closes the window again. Those are the
//! only modes that change anything observable from outside.

mod args;
mod checks;

use std::time::Duration;

use args::Args;
use checks::Checklist;
use tokio_serial::SerialPortBuilderExt;
use zigbee_znp::client::{ClientConfig, Znp};
use zigbee_znp::ids::state;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(std::env::var("RUST_LOG").unwrap_or_else(|_| "info".into()))
        .init();

    let args = match Args::parse(std::env::args().skip(1)) {
        Ok(args) => args,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    };
    let path = args.path.clone();
    let mut step = Checklist::new();

    println!("=== zigbee-znp startup, {path} ===\n");

    // Flow control off: Z-Stack dongles (ZBDongle-P and most CC2652 boards)
    // do not wire RTS/CTS, and opening a tty with it enabled blocks in open(2).
    let io = match tokio_serial::new(&path, 115_200)
        .flow_control(tokio_serial::FlowControl::None)
        .open_native_async()
    {
        Ok(io) => {
            step.pass("serial open");
            io
        }
        Err(e) => {
            step.fail("serial open", &e.to_string());
            step.report();
            return Ok(());
        }
    };

    // `open` sends the bootloader-skip byte, pings (retrying), and reads
    // SYS_VERSION without rejecting an unsupported product, so the checklist
    // can report what the dongle is.
    let (znp, mut events) = match Znp::open(io, ClientConfig::default()).await {
        Ok((znp, events)) => {
            step.pass("SYS_PING");
            let version = znp.version();
            println!(
                "   {} firmware {} (product {}, transport {})",
                checks::product_name(version.product),
                version.firmware(),
                version.product,
                version.transport
            );
            step.pass(&format!(
                "SYS_VERSION ({} {})",
                checks::product_name(version.product),
                version.firmware()
            ));
            (znp, events)
        }
        Err(e) => {
            step.fail("SYS_PING / SYS_VERSION", &e.to_string());
            step.report();
            return Ok(());
        }
    };
    let version = znp.version();

    if version.is_supported() {
        step.pass("Z-Stack 3 (3.x.0 or 3.0.x)");
    } else {
        step.fail(
            "Z-Stack 3 (3.x.0 or 3.0.x)",
            "the coordinator is not running a supported Z-Stack 3 product",
        );
        step.report();
        return Ok(());
    }

    let mut pending = Vec::new();
    let device_state = match checks::device_info(&znp, &mut step).await {
        Some(state) => state,
        None => {
            step.report();
            return Ok(());
        }
    };

    if device_state == state::ZB_COORD {
        println!("   adapter is already running in coordinator mode");
        step.pass("ZDO_STARTUP_FROM_APP (already coordinator)");
    } else {
        checks::resume_network(&znp, &mut events, &mut pending, &mut step).await;
    }

    checks::ext_nwk_info(&znp, &mut step).await;
    checks::register_endpoint(&znp, &mut step).await;

    if args.permit_join {
        checks::open_for_joining(&znp, &mut events, &mut step).await;
    }

    if args.close_join {
        checks::close_joining(&znp, &mut step).await;
    }

    if let Some((nwk, on)) = args.onoff {
        println!("\n=== commanding 0x{nwk:04x} ===");
        checks::send_onoff(&znp, &mut events, nwk, on, &mut step).await;
    }

    // Indications that arrived during startup. A stack coming up emits at
    // least one state change, and seeing them proves they were not mistaken
    // for responses.
    tokio::time::sleep(Duration::from_millis(500)).await;
    checks::drain_events(&mut events, &mut pending);
    if pending.is_empty() {
        println!("\nno indications during startup");
    } else {
        println!("\nindications during startup:");
        for indication in &pending {
            println!("   {indication:?}");
        }
    }

    step.report();
    Ok(())
}
