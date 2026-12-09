//! Build script: records the compiler's version.

fn main() {
    // only this script: not every change to the crate's sources
    println!("cargo:rerun-if-changed=build.rs");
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
