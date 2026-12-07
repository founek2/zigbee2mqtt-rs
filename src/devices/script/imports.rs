//! Shared script code of a vendor: `import "name";` (or `import "name" as alias;`) loads
//! `devices/<vendor>/base/<name>.rhai` as a module, used as `name::f()`.
//!
//! * Imports are by bare name and only from the importing script's vendor: an external script
//!   first looks in its own directory (`<dir>/<vendor>/base/`), then in the bundled base modules.
//!   Paths (`../other/base/x`) are rejected, so a vendor can't reach another vendor's code.
//! * A base module is evaluated once per registry and shared by the scripts importing it. Its
//!   functions keep their environment (imports, `global::CONSTANT`s).
//! * Converters run long after their script was evaluated, from the script's functions. Rhai
//!   finds a closure through the AST it is called with, so the functions of every imported module
//!   (with their environments) are added to the script's: closures created inside a base module
//!   work. As a side effect, a script function may call a base function without its `name::`.

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use parking_lot::Mutex;
use rhai::{Dynamic, Engine, EvalAltResult, Module, ModuleResolver, Position, Scope, Shared};
use serde::{Deserialize, Serialize};

use super::{Collector, RhaiResult, native};
use crate::devices::ScriptEnv;
use crate::devices::registry::{bundled, file_stamp};

type SharedModule = Shared<Module>;

/// Where the `import`s of a script are looked up: its vendor's `base/` folder.
#[derive(Clone, Debug, Default)]
pub struct Imports {
    /// The script's vendor (its folder below `devices/`); `None`: the script can't import.
    vendor: Option<String>,
    /// `<dir>/<vendor>/base` of a script in a directory, looked in before the bundled modules.
    dir: Option<PathBuf>,
}

impl Imports {
    /// A script that can't import (a generated definition).
    pub fn none() -> Self {
        Self::default()
    }

    /// A bundled script, `path` below `devices/` (`tuya/ts0201.rhai`).
    pub fn bundled(path: &str) -> Self {
        Self {
            vendor: path.split_once('/').map(|(v, _)| v.to_string()),
            dir: None,
        }
    }

    /// The script file `path` of the definition directory `root` (a script directly in `root`
    /// has no vendor); without a directory, a single file whose folder is the vendor's.
    pub fn file(root: Option<&Path>, path: &Path) -> Self {
        let Some(root) = root.or_else(|| path.parent().and_then(Path::parent)) else {
            return Self::none();
        };
        let mut parts = path.strip_prefix(root).unwrap_or(path).components();
        let vendor = parts.next().filter(|_| parts.next().is_some());
        let vendor = vendor.map(|v| v.as_os_str().to_string_lossy().into_owned());
        Self {
            dir: vendor.as_ref().map(|v| root.join(v).join("base")),
            vendor,
        }
    }
}

/// A base module file a script imported from a directory, and its size and modification time
/// when the script was loaded (`None`: it didn't exist, the bundled module was used). The index
/// cache of the script is valid while these are unchanged.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportStamp {
    pub path: String,
    pub stamp: Option<(u64, u128)>,
}

impl ImportStamp {
    fn of(path: &Path) -> Self {
        Self {
            path: path.to_string_lossy().into_owned(),
            stamp: file_stamp(path).ok(),
        }
    }

    /// The file is as it was when the script was loaded.
    pub fn unchanged(&self) -> bool {
        file_stamp(Path::new(&self.path)).ok() == self.stamp
    }
}

/// What a script imported (directly or through base modules); cached per base module: the
/// module first, then everything it imported.
#[derive(Default)]
pub(super) struct Imported {
    pub(super) modules: Vec<SharedModule>,
    pub(super) files: Vec<ImportStamp>,
    /// A base module calls native converters (see `native::calls_native`).
    pub(super) calls_native: bool,
}

impl Imported {
    fn extend(&mut self, other: &Self) {
        self.modules.extend(other.modules.iter().cloned());
        self.files.extend(other.files.iter().cloned());
        self.calls_native |= other.calls_native;
    }
}

struct Loading {
    imports: Imports,
    /// Base modules being evaluated (import cycles)
    stack: Vec<String>,
    imported: Imported,
    /// What the closures native code keeps ([`closure_env`]) will be called with, once the
    /// script is loaded.
    closures: Arc<OnceLock<ScriptEnv>>,
}

thread_local! {
    /// The scripts being loaded on this thread (innermost last).
    static LOADING: RefCell<Vec<Loading>> = const { RefCell::new(Vec::new()) };
}

struct Pop;

impl Drop for Pop {
    fn drop(&mut self) {
        LOADING.with(|l| l.borrow_mut().pop());
    }
}

/// Runs `f` (evaluating a script) with the imports of `imports`; returns what it imported.
/// `closures` is filled in by the caller once the script is loaded.
pub(super) fn loading<T>(
    imports: Imports,
    closures: &Arc<OnceLock<ScriptEnv>>,
    f: impl FnOnce() -> T,
) -> (T, Imported) {
    LOADING.with(|l| {
        l.borrow_mut().push(Loading {
            imports,
            stack: vec![],
            imported: Imported::default(),
            closures: closures.clone(),
        });
    });
    let pop = Pop;
    let out = f();
    let imported = LOADING.with(|l| {
        l.borrow_mut()
            .last_mut()
            .map(|l| std::mem::take(&mut l.imported))
            .unwrap_or_default()
    });
    drop(pop);
    (out, imported)
}

/// The environment of the closures of the script being evaluated (see [`loading`]).
pub(super) fn closure_env() -> Option<Arc<OnceLock<ScriptEnv>>> {
    with_loading(|l| l.closures.clone())
}

fn with_loading<T>(f: impl FnOnce(&mut Loading) -> T) -> Option<T> {
    LOADING.with(|l| l.borrow_mut().last_mut().map(f))
}

/// `import "name";` → `import "name" as name;`: Rhai only runs a module imported without a name,
/// which is of no use for a base module, so it gets its own name.
pub(super) fn alias_imports(text: &str) -> Cow<'_, str> {
    fn aliased(line: &str) -> Option<String> {
        let indent = line.len() - line.trim_start().len();
        let rest = line[indent..].strip_prefix("import")?;
        let rest = rest.trim_start().strip_prefix('"')?;
        let (name, after) = rest.split_once('"')?;
        let after = after.trim_start().strip_prefix(';')?;
        valid_name(name).then(|| format!("{}import \"{name}\" as {name};{after}", &line[..indent]))
    }
    if !text.contains("import") {
        return Cow::Borrowed(text);
    }
    let mut changed = false;
    let lines: Vec<Cow<str>> = text
        .split_inclusive('\n')
        .map(|line| match aliased(line) {
            Some(l) => {
                changed = true;
                Cow::Owned(l)
            }
            None => Cow::Borrowed(line),
        })
        .collect();
    if changed {
        Cow::Owned(lines.concat())
    } else {
        Cow::Borrowed(text)
    }
}

fn valid_name(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn error(message: String, pos: Position) -> Box<EvalAltResult> {
    EvalAltResult::ErrorRuntime(Dynamic::from(message), pos).into()
}

/// The evaluated base modules of an engine's resolver, by `bundled:<vendor>/base/<name>.rhai`
/// or file path. Shared with the engine's owner, which can drop them (after indexing, when
/// every script imported its modules but few of them are compiled again).
#[derive(Clone, Default)]
pub struct ImportCache(Arc<Mutex<HashMap<String, Arc<Imported>>>>);

impl ImportCache {
    /// Drops the cached modules; the next import evaluates its module again.
    pub fn clear(&self) {
        self.0.lock().clear();
    }

    fn get(&self, key: &str) -> Option<Arc<Imported>> {
        self.0.lock().get(key).cloned()
    }

    fn insert(&self, key: String, imported: Arc<Imported>) {
        self.0.lock().insert(key, imported);
    }

    #[cfg(test)]
    pub(super) fn len(&self) -> usize {
        self.0.lock().len()
    }
}

/// Resolves `import`s to the base modules of the loading script's vendor.
pub(super) struct BaseResolver {
    collector: Collector,
    cache: ImportCache,
}

impl BaseResolver {
    pub(super) fn new(collector: Collector, cache: ImportCache) -> Self {
        Self { collector, cache }
    }

    /// The source of base module `name`: `(cache key, label, text, stamps of the files looked at)`.
    fn find(
        imports: &Imports,
        vendor: &str,
        name: &str,
    ) -> Option<(String, String, Cow<'static, str>, Vec<ImportStamp>)> {
        let mut files = vec![];
        if let Some(dir) = &imports.dir {
            let path = dir.join(format!("{name}.rhai"));
            let found = ImportStamp::of(&path);
            if found.stamp.is_some()
                && let Ok(text) = std::fs::read_to_string(&path)
            {
                let key = path.display().to_string();
                return Some((key.clone(), key, Cow::Owned(text), vec![found]));
            }
            files.push(found);
        }
        let below = format!("{vendor}/base/{name}.rhai");
        bundled::BUNDLED_BASE
            .iter()
            .find(|(p, _)| *p == below)
            .map(|(p, text)| {
                (
                    format!("bundled:{p}"),
                    (*p).to_string(),
                    Cow::Borrowed(*text),
                    files,
                )
            })
    }

    fn evaluate(&self, engine: &Engine, label: &str, text: &str) -> RhaiResult<SharedModule> {
        let mut ast = engine
            .compile(&*alias_imports(text))
            .map_err(|e| error(format!("{label}: {e}"), Position::NONE))?;
        ast.set_source(label);
        let before = self.collector.lock().len();
        let module = Module::eval_ast_as_new(Scope::new(), &ast, engine);
        let mut collected = self.collector.lock();
        if collected.len() != before {
            collected.truncate(before);
            return Err(error(
                format!("{label}: a base module can't call device()"),
                Position::NONE,
            ));
        }
        Ok(Shared::new(module?))
    }

    /// Evaluates base module `key` (not cached yet): the module and what it imported in turn,
    /// kept apart from what the importing script imported so far.
    fn evaluate_nested(
        &self,
        engine: &Engine,
        key: &str,
        label: &str,
        text: &str,
        pos: Position,
    ) -> RhaiResult<Imported> {
        let entered = with_loading(|l| {
            let cycle = l.stack.iter().any(|k| k == key);
            l.stack.push(key.to_string());
            (cycle, l.stack.join(" -> "), std::mem::take(&mut l.imported))
        });
        let Some((cycle, stack, outer)) = entered else {
            return Err(error(
                format!("import \"{label}\": not loading a script"),
                pos,
            ));
        };
        let module = if cycle {
            Err(error(format!("import cycle: {stack}"), pos))
        } else {
            self.evaluate(engine, label, text)
        };
        let nested = with_loading(|l| {
            l.stack.pop();
            std::mem::replace(&mut l.imported, outer)
        })
        .unwrap_or_default();
        Ok(Imported {
            modules: std::iter::once(module?).chain(nested.modules).collect(),
            files: nested.files,
            calls_native: native::calls_native(text) || nested.calls_native,
        })
    }
}

impl ModuleResolver for BaseResolver {
    fn resolve(
        &self,
        engine: &Engine,
        _source: Option<&str>,
        name: &str,
        pos: Position,
    ) -> RhaiResult<SharedModule> {
        let imports = with_loading(|l| l.imports.clone()).unwrap_or_default();
        let Some(vendor) = imports.vendor.as_deref() else {
            return Err(error(
                format!(
                    "import \"{name}\": only scripts in a vendor folder can import (devices/<vendor>/base/{name}.rhai)"
                ),
                pos,
            ));
        };
        if !valid_name(name) {
            return Err(error(
                format!(
                    "import \"{name}\": base modules are imported by name, from devices/{vendor}/base/<name>.rhai"
                ),
                pos,
            ));
        }
        let Some((key, label, text, mut files)) = Self::find(&imports, vendor, name) else {
            return Err(error(
                format!("import \"{name}\": no base module devices/{vendor}/base/{name}.rhai"),
                pos,
            ));
        };
        let cached = self.cache.get(&key);
        let resolved = match cached {
            Some(r) => r,
            None => {
                let mut resolved = self.evaluate_nested(engine, &key, &label, &text, pos)?;
                files.append(&mut resolved.files);
                resolved.files = files;
                let resolved = Arc::new(resolved);
                self.cache.insert(key, resolved.clone());
                resolved
            }
        };
        with_loading(|l| l.imported.extend(&resolved));
        Ok(resolved.modules[0].clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::devices::script::{engine_with_imports, load_source};
    use crate::devices::store::DeviceStore;

    /// A cleared cache evaluates the module again on the next import, and the script still loads.
    #[test]
    fn cleared_import_cache_evaluates_modules_again() {
        let (engine, collector, cache) = engine_with_imports(Arc::new(DeviceStore::default()));
        let engine = Arc::new(engine);
        let script = r#"import "local"; device(#{ model: "M", vendor: "V", description: "D", extend: [local::switch_type_on_off()] });"#;
        let load = || {
            load_source(
                &engine,
                &collector,
                "nodon/m.rhai",
                script,
                Imports::bundled("nodon/m.rhai"),
            )
            .expect("loads")
        };
        load();
        assert_eq!(cache.len(), 1);
        cache.clear();
        assert_eq!(cache.len(), 0);
        load();
        assert_eq!(cache.len(), 1);
    }

    #[test]
    fn alias_imports_names_bare_imports() {
        let text =
            "import \"dp\";\n  import \"local\"; // shared\nimport \"x\" as y;\nimport \"../a\";\n";
        assert_eq!(
            alias_imports(text),
            "import \"dp\" as dp;\n  import \"local\" as local; // shared\nimport \"x\" as y;\nimport \"../a\";\n"
        );
        assert!(matches!(alias_imports("device(#{})"), Cow::Borrowed(_)));
    }

    #[test]
    fn vendor_of_scripts() {
        let i = Imports::file(Some(Path::new("/d")), Path::new("/d/tuya/sub/x.rhai"));
        assert_eq!(i.vendor.as_deref(), Some("tuya"));
        assert_eq!(i.dir.as_deref(), Some(Path::new("/d/tuya/base")));
        assert_eq!(
            Imports::file(Some(Path::new("/d")), Path::new("/d/x.rhai")).vendor,
            None
        );
        // a single file: its folder is the vendor's
        let i = Imports::file(None, Path::new("/d/tuya/x.rhai"));
        assert_eq!(i.vendor.as_deref(), Some("tuya"));
        assert_eq!(i.dir.as_deref(), Some(Path::new("/d/tuya/base")));
        assert_eq!(
            Imports::bundled("tuya/x.rhai").vendor.as_deref(),
            Some("tuya")
        );
        assert_eq!(Imports::bundled("x.rhai").vendor, None);
    }
}
