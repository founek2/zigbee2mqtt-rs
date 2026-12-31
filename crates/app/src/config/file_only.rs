//! Settings only `configuration.yaml` may set: `bridge/request/options` can't. Flagged with
//! `#[file_only]` on the settings structs (`#[derive(FileOnly)]`, crate `zigbee2mqtt-rs-derive`),
//! like `#[restart]`. Settings of zigbee2mqtt-rs alone that name something on the machine
//! belong here, because the API would otherwise reach what the file's owner alone decides
//! (`frontend.package_dir`: its files are served without the auth token). zigbee2mqtt's own
//! settings stay changeable, as there.

use std::collections::BTreeMap;

/// A setting, or a struct of settings, that knows which of its settings only the file may set.
/// The value types implement it with [`super::RequiresRestart`] (`restart.rs`).
pub(crate) trait FileOnly {
    /// Whether only `configuration.yaml` may set the setting at `path` (keys relative to this
    /// one; empty: anything of it).
    fn file_only(path: &[&str]) -> bool;
}

impl<T: FileOnly> FileOnly for Option<T> {
    fn file_only(path: &[&str]) -> bool {
        T::file_only(path)
    }
}

/// `devices.<ieee>`, `groups.<id>`: the key, then the entry's settings.
impl<T: FileOnly> FileOnly for BTreeMap<String, T> {
    fn file_only(path: &[&str]) -> bool {
        T::file_only(path.get(1..).unwrap_or_default())
    }
}

#[cfg(test)]
mod tests {
    use super::super::Settings;
    use super::FileOnly;

    fn flagged(path: &str) -> bool {
        Settings::file_only(&path.split('.').collect::<Vec<_>>())
    }

    #[test]
    fn only_the_flagged_settings_are_file_only() {
        assert!(flagged("frontend.package_dir"));
        assert!(flagged("frontend"), "an object holding one");
        for path in [
            "frontend.port",
            "frontend.auth_token",
            "advanced.log_directory",
            "mqtt.ca",
        ] {
            assert!(!flagged(path), "{path}");
        }
    }
}
