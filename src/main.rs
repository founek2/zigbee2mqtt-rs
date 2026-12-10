//! zigbee2mqtt-rs binary: command line parsing, then [`zigbee2mqtt_rs::runtime::run`].

use anyhow::{Context, Result, bail};
use app::config::ConfigError;
use zigbee2mqtt_rs::runtime::{self, Options};

#[expect(clippy::print_stdout, reason = "--help output goes to stdout")]
fn print_help() {
    println!("{HELP}");
}

const HELP: &str = "\
Usage: zigbee2mqtt-rs [--data DIR] [--devices DIR] [--external-devices DIR] [--assets DIR]
                      [--no-adapter]

  --data DIR      directory with configuration.yaml, database.db, state-v2.json
                  (default: data; $ZIGBEE2MQTT_DATA overrides both)
  --devices DIR   use the *.rhai device definitions below DIR instead of the ones built into the binary
  --external-devices DIR
                  optional directory with your own *.rhai definitions (may be missing); they take precedence
                  over the built-in ones and show up as \"external\" in the frontend
  --assets DIR    the web UI (DIR/frontend) and settings schema fetched by scripts/fetch-assets.sh
                  (default: assets next to the executable, else assets in the working directory)
  --no-adapter    run without a coordinator (API / frontend only)";

/// The options of the command line `args` (without the program name). The data directory is
/// `data_env` (zigbee2mqtt's `ZIGBEE2MQTT_DATA`, ignored when empty), else `--data`, else `data`:
/// the variable overrides the flag, so it also works with the Docker image's `--data /app/data`.
fn parse_args(
    args: impl IntoIterator<Item = String>,
    data_env: Option<std::ffi::OsString>,
) -> Result<Options> {
    let mut options = Options::default();
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--data" => options.data = it.next().context("--data needs a directory")?.into(),
            "--devices" => {
                options.devices = Some(it.next().context("--devices needs a directory")?.into());
            }
            "--external-devices" => {
                options.external_devices = Some(
                    it.next()
                        .context("--external-devices needs a directory")?
                        .into(),
                );
            }
            "--assets" => options.assets = it.next().context("--assets needs a directory")?.into(),
            "--no-adapter" => options.no_adapter = true,
            "-h" | "--help" => {
                print_help();
                std::process::exit(0);
            }
            other => bail!("unknown argument '{other}' (see --help)"),
        }
    }
    if let Some(dir) = data_env.filter(|d| !d.is_empty()) {
        options.data = dir.into();
    }
    Ok(options)
}

// single threaded: no thread switches or wakeups between workers, and musl's global malloc
// lock stays uncontended (blocking file writes go to the blocking pool)
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let options = parse_args(
        std::env::args().skip(1),
        std::env::var_os("ZIGBEE2MQTT_DATA"),
    )?;
    let result = runtime::run(options).await;
    if let Err(e) = &result
        && let Some(ConfigError::Invalid(errors)) = e.downcast_ref::<ConfigError>()
    {
        print_settings_errors(errors);
        std::process::exit(1);
    }
    result
}

/// zigbee2mqtt lists invalid settings on stderr (`console.error`), its logger may not run yet.
#[expect(
    clippy::print_stderr,
    reason = "zigbee2mqtt writes the list with console.error, before or without its logger"
)]
fn print_settings_errors(errors: &[String]) {
    eprint!("{}", zigbee2mqtt_rs::failure::settings_errors(errors));
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    fn data(args: &[&str], env: Option<&str>) -> std::path::PathBuf {
        let args = args.iter().map(ToString::to_string);
        parse_args(args, env.map(Into::into)).unwrap().data
    }

    /// `ZIGBEE2MQTT_DATA` when set (and not empty, zigbee2mqtt `data.ts`), even over `--data`.
    #[test]
    fn data_directory_from_environment_then_flag() {
        assert_eq!(data(&[], None), Path::new("data"));
        assert_eq!(data(&[], Some("")), Path::new("data"));
        assert_eq!(data(&[], Some("/var/z2m")), Path::new("/var/z2m"));
        assert_eq!(
            data(&["--data", "/app/data"], Some("/var/z2m")),
            Path::new("/var/z2m")
        );
        assert_eq!(
            data(&["--data", "/app/data"], Some("")),
            Path::new("/app/data")
        );
        assert_eq!(data(&["--data", "/app/data"], None), Path::new("/app/data"));
    }
}
