//! Build script: bundles the device definitions ([`devices`]) and generates the typed cluster
//! commands from zigbee-herdsman's cluster table ([`zcl_commands`]), and records the compiler's
//! version.

#![expect(
    clippy::print_stdout,
    reason = "Cargo reads the build script's directives from stdout"
)]

mod devices;
mod zcl_commands;

fn main() {
    devices::generate();
    zcl_commands::generate();
    rustc_version();
}

/// `RUSTC_VERSION` (`rustc 1.96.0`) for `bridge/info` `os.node_version`. Cargo runs the build
/// script again when the toolchain changes.
fn rustc_version() {
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".into());
    let version = std::process::Command::new(rustc)
        .arg("--version")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|v| v.split_whitespace().take(2).collect::<Vec<_>>().join(" "))
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| "rustc".into());
    println!("cargo:rustc-env=RUSTC_VERSION={version}");
}
