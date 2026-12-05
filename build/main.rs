//! Build script: bundles the device definitions ([`devices`]) and generates the typed cluster
//! commands from zigbee-herdsman's cluster table ([`zcl_commands`]).

#![expect(
    clippy::print_stdout,
    reason = "Cargo reads the build script's directives from stdout"
)]

mod devices;
mod zcl_commands;

fn main() {
    devices::generate();
    zcl_commands::generate();
}
