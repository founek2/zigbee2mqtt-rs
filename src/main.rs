//! zigbee2mqtt-rs binary: command line parsing, then [`zigbee2mqtt_rs::app::run`].

use anyhow::{Context, Result, bail};
use zigbee2mqtt_rs::app::{self, Options};

#[expect(clippy::print_stdout, reason = "--help output goes to stdout")]
fn print_help() {
    println!(
        "Usage: zigbee2mqtt-rs [--data DIR] [--devices DIR] [--external-devices DIR] [--no-adapter]\n\n\
             --data DIR      directory with configuration.yaml, database.db, state.json / state-v2.json (default: data)\n\
             --devices DIR   use the *.rhai device definitions below DIR instead of the ones built into the binary\n\
             --external-devices DIR\n\
                             optional directory with your own *.rhai definitions (may be missing); they take precedence\n\
                             over the built-in ones and show up as \"external\" in the frontend\n\
             --no-adapter    run without a coordinator (API / frontend only)"
    );
}

fn parse_args() -> Result<Options> {
    let mut options = Options::default();
    let mut it = std::env::args().skip(1);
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
    app::run(parse_args()?).await
}
