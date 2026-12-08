//! zigbee2mqtt-rs binary: command line parsing, then [`zigbee2mqtt_rs::app::run`].

use anyhow::{Context, Result, bail};
use zigbee2mqtt_rs::app::{self, Options};

#[expect(clippy::print_stdout, reason = "--help output goes to stdout")]
fn print_help() {
    println!(
        "Usage: zigbee2mqtt-rs [--data DIR] [--devices DIR] [--external-devices DIR] [--no-adapter]\n\n\
             --data DIR      directory with configuration.yaml, database.db, state.json / state-v2.json\n\
                             (default: $ZIGBEE2MQTT_DATA, else data)\n\
             --devices DIR   use the *.rhai device definitions below DIR instead of the ones built into the binary\n\
             --external-devices DIR\n\
                             optional directory with your own *.rhai definitions (may be missing); they take precedence\n\
                             over the built-in ones and show up as \"external\" in the frontend\n\
             --no-adapter    run without a coordinator (API / frontend only)"
    );
}

/// The options of the command line `args` (without the program name). The data directory is
/// `--data`, else `data_env` (zigbee2mqtt's `ZIGBEE2MQTT_DATA`, ignored when empty), else `data`.
fn parse_args(
    args: impl IntoIterator<Item = String>,
    data_env: Option<std::ffi::OsString>,
) -> Result<Options> {
    let mut options = Options::default();
    if let Some(dir) = data_env.filter(|d| !d.is_empty()) {
        options.data = dir.into();
    }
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
            "--no-adapter" => options.no_adapter = true,
            "-h" | "--help" => {
                print_help();
                std::process::exit(0);
            }
            other => bail!("unknown argument '{other}' (see --help)"),
        }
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
    app::run(options).await
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    fn data(args: &[&str], env: Option<&str>) -> std::path::PathBuf {
        let args = args.iter().map(ToString::to_string);
        parse_args(args, env.map(Into::into)).unwrap().data
    }

    /// zigbee2mqtt `data.ts`: `ZIGBEE2MQTT_DATA` when set (and not empty), else the default.
    #[test]
    fn data_directory_from_flag_then_environment() {
        assert_eq!(data(&[], None), Path::new("data"));
        assert_eq!(data(&[], Some("")), Path::new("data"));
        assert_eq!(data(&[], Some("/var/z2m")), Path::new("/var/z2m"));
        assert_eq!(
            data(&["--data", "/app/data"], Some("/var/z2m")),
            Path::new("/app/data")
        );
    }
}
