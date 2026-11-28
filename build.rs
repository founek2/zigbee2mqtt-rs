//! Bundles the device definitions (`devices/*.rhai`) into the binary as static text:
//! generates `$OUT_DIR/bundled_devices.rs` with `BUNDLED: &[(file name, script)]`.

use std::fmt::Write;
use std::path::Path;

fn main() {
    // read at run time: a compile-time `env!` would bake in the directory the build script was
    // first compiled in (e.g. `target/package/..` of `cargo publish`), and Cargo reuses it
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let dir = Path::new(&manifest_dir).join("devices");
    // re-run when a script is added / removed (directory) or changed (files)
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .map(|rd| {
            rd.filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.extension().is_some_and(|e| e == "rhai"))
                .collect()
        })
        .unwrap_or_default();
    files.sort();
    let mut out = String::from(
        "/// Device definitions bundled from `devices/` at build time: `(file name, script)`.\npub static BUNDLED: &[(&str, &str)] = &[\n",
    );
    for path in &files {
        println!("cargo:rerun-if-changed={}", path.display());
        let name = path.file_name().expect("file name").to_string_lossy();
        writeln!(
            out,
            "    ({name:?}, include_str!({:?})),",
            path.display().to_string()
        )
        .expect("write");
    }
    out.push_str("];\n");
    let target = Path::new(&std::env::var("OUT_DIR").expect("OUT_DIR")).join("bundled_devices.rs");
    std::fs::write(target, out).expect("writing bundled_devices.rs");
}
