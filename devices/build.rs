//! Bundles the device definitions (`devices/<brand>/<device>.rhai`) into the binary as static
//! text: generates `$OUT_DIR/bundled_devices.rs` with `BUNDLED: &[(path below devices/, script)]`
//! and the vendors' base modules (`<vendor>/base/*.rhai`) as `BUNDLED_BASE`. The crate's own
//! directory is `devices/`: its `src/` holds the Rust code, every other folder a brand.

use std::fmt::Write;
use std::path::{Path, PathBuf};

/// Folders of the crate's directory that hold no definitions: the Rust code, build output.
const NOT_BRANDS: &[&str] = &["src", "target"];

/// `*.rhai` files below `dir` (except [`NOT_BRANDS`]) and the directories visited, sorted.
fn scan(dir: &Path) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let (mut files, mut dirs, mut todo) = (vec![], vec![], vec![dir.to_path_buf()]);
    while let Some(d) = todo.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else {
            continue;
        };
        let top = d == dir;
        dirs.push(d);
        for path in rd.filter_map(|e| e.ok().map(|e| e.path())) {
            if path.is_dir() {
                let skipped =
                    top && (path.file_name()).is_some_and(|n| NOT_BRANDS.iter().any(|s| n == *s));
                if !skipped {
                    todo.push(path);
                }
            } else if path.extension().is_some_and(|e| e == "rhai") {
                files.push(path);
            }
        }
    }
    files.sort();
    (files, dirs)
}

/// Generates `$OUT_DIR/bundled_devices.rs`.
fn main() {
    // read at run time: a compile-time `env!` would bake in the directory the build script was
    // first compiled in (e.g. `target/package/..` of `cargo publish`), and Cargo reuses it
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let dir = Path::new(&manifest_dir);
    let (files, dirs) = scan(dir);
    // re-run when a script or brand folder is added / removed (directories) or changed (files)
    for d in &dirs {
        println!("cargo:rerun-if-changed={}", d.display());
    }
    let name = |path: &Path| {
        path.strip_prefix(dir)
            .expect("below devices/")
            .components()
            .map(|c| c.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/")
    };
    // `<vendor>/base/*.rhai` are modules the vendor's scripts import, not definitions
    let is_base = |name: &str| name.split('/').nth(1) == Some("base");
    let mut out = String::from(
        "/// Device definitions bundled from `devices/` at build time: `(path below devices/, script)`.\npub static BUNDLED: &[(&str, &str)] = &[\n",
    );
    let mut base = String::from(
        "/// Base modules bundled from `devices/<vendor>/base/` (`import \"name\";`): `(path below devices/, script)`.\npub static BUNDLED_BASE: &[(&str, &str)] = &[\n",
    );
    for path in &files {
        println!("cargo:rerun-if-changed={}", path.display());
        let name = name(path);
        let target = if is_base(&name) { &mut base } else { &mut out };
        writeln!(
            target,
            "    ({name:?}, include_str!({:?})),",
            path.display().to_string()
        )
        .expect("write");
    }
    out.push_str("];\n");
    base.push_str("];\n");
    out.push_str(&base);
    let target = Path::new(&std::env::var("OUT_DIR").expect("OUT_DIR")).join("bundled_devices.rs");
    std::fs::write(target, out).expect("writing bundled_devices.rs");
}
