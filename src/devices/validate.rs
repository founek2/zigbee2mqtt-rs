//! Validating device definition scripts without running the server (`validate-converters`).
//!
//! Each script is loaded like the server loads it (compiled, evaluated, every `device(#{..})`
//! parsed into a [`Definition`]), then checked for problems that would only show at runtime:
//! a script defining nothing, a definition no device can match, empty model / vendor /
//! description, exposes that fail for herdsman's dummy device, and models defined twice.

use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context, Result, bail};

use crate::devices::registry::rhai_files;
use crate::devices::{Definition, DeviceStore, script};

/// The result of one script.
#[derive(Debug)]
pub struct FileReport {
    pub path: PathBuf,
    /// Models of the definitions the script registered.
    pub models: Vec<String>,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

impl FileReport {
    pub fn ok(&self) -> bool {
        self.errors.is_empty()
    }
}

/// Validates `path`: one `*.rhai` file, or every `*.rhai` file below a directory (recursively).
pub fn validate_path(path: &Path) -> Result<Vec<FileReport>> {
    let files = if path.is_dir() {
        rhai_files(path)?
    } else if path.is_file() {
        vec![path.to_path_buf()]
    } else {
        bail!("{} does not exist", path.display());
    };
    if files.is_empty() {
        bail!("no *.rhai files below {}", path.display());
    }
    let (engine, collector) = script::engine(Arc::new(DeviceStore::default()));
    let root = path.is_dir().then_some(path);
    let mut reports: Vec<FileReport> = files
        .into_iter()
        .map(|path| {
            let mut report = FileReport {
                path,
                models: vec![],
                errors: vec![],
                warnings: vec![],
            };
            let imports = match root {
                Some(root) => script::Imports::file(root, &report.path),
                None => script::Imports::of_file(&report.path),
            };
            match script::load_file(&engine, &collector, &report.path, imports) {
                Ok(loaded) => check_definitions(&loaded.definitions, &mut report),
                Err(e) => report.errors.push(format!("{e:#}")),
            }
            report
        })
        .collect();
    duplicate_models(&mut reports);
    Ok(reports)
}

fn check_definitions(defs: &[Definition], report: &mut FileReport) {
    if defs.is_empty() {
        report
            .errors
            .push("defines no device (no `device(#{ .. })` call)".into());
    }
    for def in defs {
        report.models.push(def.model.clone());
        let name = if def.model.is_empty() {
            "<no model>"
        } else {
            &def.model
        };
        for (field, value) in [
            ("model", &def.model),
            ("vendor", &def.vendor),
            ("description", &def.description),
        ] {
            if value.trim().is_empty() {
                report.errors.push(format!("{name}: empty {field}"));
            }
        }
        if def.zigbee_model.is_empty() && def.fingerprint.is_empty() {
            report.errors.push(format!(
                "{name}: neither zigbee_model nor fingerprint, no device can match it"
            ));
        }
        for wl in &def.white_label {
            if wl.model.trim().is_empty() {
                report
                    .errors
                    .push(format!("{name}: white label with an empty model"));
            }
        }
        // dynamic exposes and payload serialization run for herdsman's dummy device, as for
        // bridge/definitions; a panicking script closure is reported instead of aborting
        if let Err(panic) = catch_unwind(AssertUnwindSafe(|| def.payload(None))) {
            let msg = panic
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| panic.downcast_ref::<&str>().map(ToString::to_string))
                .unwrap_or_else(|| "panic".into());
            report
                .errors
                .push(format!("{name}: building exposes failed: {msg}"));
        }
    }
}

/// A model defined by several scripts: only the first one ever matches by model name.
fn duplicate_models(reports: &mut [FileReport]) {
    let mut seen: HashMap<String, PathBuf> = HashMap::new();
    for report in reports.iter_mut() {
        for model in &report.models {
            if model.is_empty() {
                continue;
            }
            match seen.get(model) {
                Some(first) if *first != report.path => report
                    .warnings
                    .push(format!("{model}: also defined in {}", first.display())),
                Some(_) => report
                    .warnings
                    .push(format!("{model}: defined twice in this file")),
                None => {
                    seen.insert(model.clone(), report.path.clone());
                }
            }
        }
    }
}

/// `validate-converters <path>`: prints a line per script, returns whether all passed.
pub fn run(path: &Path, out: &mut impl std::io::Write) -> Result<bool> {
    let reports = validate_path(path)?;
    let (mut failed, mut definitions) = (0, 0);
    for r in &reports {
        definitions += r.models.len();
        let status = if r.ok() { "ok   " } else { "FAIL " };
        writeln!(
            out,
            "{status}{} [{}]",
            r.path.display(),
            r.models.join(", ")
        )
        .context("writing the report")?;
        for e in &r.errors {
            writeln!(out, "  error: {e}")?;
        }
        for w in &r.warnings {
            writeln!(out, "  warning: {w}")?;
        }
        failed += usize::from(!r.ok());
    }
    writeln!(
        out,
        "\n{} file(s), {definitions} definition(s), {failed} failed",
        reports.len()
    )?;
    Ok(failed == 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir_with(name: &str, files: &[(&str, &str)]) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("z2m-validate-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for (file, text) in files {
            let p = dir.join(file);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        }
        dir
    }

    #[test]
    fn reports_broken_scripts_and_duplicates() {
        let good =
            r#"device(#{ zigbee_model: ["A"], model: "A", vendor: "V", description: "d" });"#;
        let dir = dir_with(
            "mixed",
            &[
                ("v/a.rhai", good),
                ("v/b.rhai", good),
                ("v/syntax.rhai", "device(#{ "),
                ("v/empty.rhai", "let x = 1;"),
                (
                    "w/nomatch.rhai",
                    r#"device(#{ model: "N", vendor: "V", description: "" });"#,
                ),
            ],
        );
        let reports = validate_path(&dir).unwrap();
        let by = |f: &str| reports.iter().find(|r| r.path.ends_with(f)).unwrap();
        assert!(by("v/a.rhai").ok() && by("v/a.rhai").warnings.is_empty());
        assert_eq!(by("v/b.rhai").warnings.len(), 1);
        assert!(!by("v/syntax.rhai").ok());
        assert!(by("v/empty.rhai").errors[0].contains("defines no device"));
        assert_eq!(by("w/nomatch.rhai").errors.len(), 2);
        // a single file
        let single = validate_path(&dir.join("v/a.rhai")).unwrap();
        assert!(single.len() == 1 && single[0].ok());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn bundled_devices_directory_is_valid() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("devices");
        let mut out = vec![];
        let ok = run(&dir, &mut out).unwrap();
        assert!(ok, "{}", String::from_utf8_lossy(&out));
        assert!(!String::from_utf8_lossy(&out).contains("warning"));
    }
}
