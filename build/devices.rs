//! Bundles the device definitions (`devices/<brand>/<device>.rhai`) into the binary as static
//! text: generates `$OUT_DIR/bundled_devices.rs` with `BUNDLED: &[(path below devices/, script)]`.

use std::fmt::Write;
use std::path::{Path, PathBuf};

/// `*.rhai` files below `dir` and the directories visited, sorted.
fn scan(dir: &Path) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let (mut files, mut dirs, mut todo) = (vec![], vec![], vec![dir.to_path_buf()]);
    while let Some(d) = todo.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else {
            continue;
        };
        dirs.push(d);
        for path in rd.filter_map(|e| e.ok().map(|e| e.path())) {
            if path.is_dir() {
                todo.push(path);
            } else if path.extension().is_some_and(|e| e == "rhai") {
                files.push(path);
            }
        }
    }
    files.sort();
    (files, dirs)
}

/// Generates `$OUT_DIR/bundled_devices.rs`.
pub fn generate() {
    // read at run time: a compile-time `env!` would bake in the directory the build script was
    // first compiled in (e.g. `target/package/..` of `cargo publish`), and Cargo reuses it
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let dir = Path::new(&manifest_dir).join("devices");
    let (files, dirs) = scan(&dir);
    // re-run when a script or brand folder is added / removed (directories) or changed (files)
    for d in &dirs {
        println!("cargo:rerun-if-changed={}", d.display());
    }
    let mut out = String::from(
        "/// Device definitions bundled from `devices/` at build time: `(path below devices/, script)`.\npub static BUNDLED: &[(&str, &str)] = &[\n",
    );
    for path in &files {
        println!("cargo:rerun-if-changed={}", path.display());
        let name = path
            .strip_prefix(&dir)
            .expect("below devices/")
            .components()
            .map(|c| c.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/");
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
