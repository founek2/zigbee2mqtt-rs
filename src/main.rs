//! zigbee2mqtt-rs binary: command line parsing, then [`zigbee2mqtt_rs::runtime::run`].

use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use app::config::ConfigError;
use protocol::pace::Pace;
use zigbee2mqtt_rs::runtime::{self, Options};

#[expect(clippy::print_stdout, reason = "--help output goes to stdout")]
fn print_help() {
    println!("{HELP}");
}

const HELP: &str = "\
Usage: zigbee2mqtt-rs [--data DIR] [--devices DIR] [--external-devices DIR] [--assets DIR]
                      [--no-adapter] [--pause-scale F]
       zigbee2mqtt-rs validate [PATH] [--data DIR] [--external-devices DIR]
       zigbee2mqtt-rs print-definition ...

Starts the server, or runs a command.

Commands:
  validate [PATH] check *.rhai definitions without starting the server and exit (1 when one
                  fails); PATH is a script or a directory checked recursively (default: the
                  directory of your own definitions, see --external-devices)
  print-definition
                  for development: the definition matched for a model ID, the data of the
                  documentation site (zigbee2mqtt-rs print-definition --help)

Options:
  --data DIR      directory with configuration.yaml, database.db, state-v2.json
                  (default: data; $ZIGBEE2MQTT_DATA overrides both)
  --devices DIR   use the *.rhai device definitions below DIR instead of the ones built into the binary
  --external-devices DIR
                  directory with your own *.rhai definitions (may be missing; default: the data
                  directory's external_converters); they take precedence over the built-in ones and
                  show up as \"external\" in the frontend; how to write one:
                  https://founek2.github.io/zigbee2mqtt-rs/device-support/support-new-devices
  --assets DIR    the web UI (DIR/frontend) and settings schema fetched by scripts/fetch-assets.sh
                  (default: assets next to the executable, else assets in the working directory)
  --no-adapter    run without a coordinator (API / frontend only)
  --pause-scale F for tests on a simulated coordinator: the pauses between steps take F times as
                  long (0 to 1, default: 1); real coordinators and devices need them";

/// What the command line asks for.
#[derive(Debug)]
enum Command {
    /// Start the server.
    Run(Options),
    /// `validate`: check the definitions at this path, then exit.
    Validate(PathBuf),
    /// `print-definition` with its arguments.
    PrintDefinition(Vec<String>),
}

/// The command line `args` (without the program name). The data directory is
/// `data_env` (zigbee2mqtt's `ZIGBEE2MQTT_DATA`, ignored when empty), else `--data`, else `data`:
/// the variable overrides the flag, so it also works with the Docker image's `--data /app/data`.
fn parse_args(
    args: impl IntoIterator<Item = String>,
    data_env: Option<std::ffi::OsString>,
) -> Result<Command> {
    let mut it = args.into_iter().peekable();
    let validate = match it.peek().map(String::as_str) {
        Some("print-definition") => return Ok(Command::PrintDefinition(it.skip(1).collect())),
        Some("validate") => {
            it.next();
            true
        }
        _ => false,
    };
    let mut options = Options::default();
    // the path of `validate`
    let mut path: Option<PathBuf> = None;
    while let Some(a) = it.next() {
        match a.as_str() {
            "--data" => options.data = it.next().context("--data needs a directory")?.into(),
            "--external-devices" => {
                options.external_devices = Some(
                    it.next()
                        .context("--external-devices needs a directory")?
                        .into(),
                );
            }
            "--devices" if !validate => {
                options.devices = Some(it.next().context("--devices needs a directory")?.into());
            }
            "--assets" if !validate => {
                options.assets = it.next().context("--assets needs a directory")?.into();
            }
            "--no-adapter" if !validate => options.no_adapter = true,
            "--pause-scale" if !validate => {
                let factor = it.next().and_then(|f| f.parse().ok());
                options.pace = (factor.and_then(Pace::new))
                    .context("--pause-scale needs a number from 0 to 1")?;
            }
            "-h" | "--help" => {
                print_help();
                std::process::exit(0);
            }
            "--validate" => bail!("'--validate' is now a command: zigbee2mqtt-rs validate [PATH]"),
            other if validate && !other.starts_with('-') && path.is_none() => {
                path = Some(other.into());
            }
            other => bail!("unknown argument '{other}' (see --help)"),
        }
    }
    if let Some(dir) = data_env.filter(|d| !d.is_empty()) {
        options.data = dir.into();
    }
    Ok(if validate {
        Command::Validate(path.unwrap_or_else(|| options.external_dir()))
    } else {
        Command::Run(options)
    })
}

// single threaded: no thread switches or wakeups between workers, and musl's global malloc
// lock stays uncontended (blocking file writes go to the blocking pool)
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    log_panics();
    let options = match parse_args(
        std::env::args().skip(1),
        std::env::var_os("ZIGBEE2MQTT_DATA"),
    )? {
        Command::Run(options) => options,
        Command::Validate(path) => validate(&path),
        Command::PrintDefinition(args) => {
            std::process::exit(zigbee2mqtt_rs::print_definition::run(&args).await)
        }
    };
    let result = runtime::run(options).await;
    if let Err(e) = &result
        && let Some(ConfigError::Invalid(errors)) = e.downcast_ref::<ConfigError>()
    {
        print_settings_errors(errors);
        std::process::exit(1);
    }
    result
}

/// Logs a panic (message and location) as an error, so it reaches the log file and
/// `bridge/logging`, before the default hook writes it to stderr. A panic in a tracked task
/// then stops the program (`Tasks::panicked`); a converter's is contained.
fn log_panics() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        tracing::error!("{info}");
        default(info);
    }));
}

/// `validate`: a line per script on stdout, then exits with 0 when all load, 1 when one
/// fails, 2 when the path can't be read. Nothing else runs yet, so the blocking work is fine.
#[expect(
    clippy::print_stderr,
    reason = "a command line tool's error, before any logger runs"
)]
fn validate(path: &std::path::Path) -> ! {
    let code = match zigbee2mqtt_rs::validate::run(path, &mut std::io::stdout().lock()) {
        Ok(true) => 0,
        Ok(false) => 1,
        Err(e) => {
            eprintln!("error: {e:#}");
            2
        }
    };
    std::process::exit(code)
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

    fn parse(args: &[&str], env: Option<&str>) -> Command {
        let args = args.iter().map(ToString::to_string);
        parse_args(args, env.map(Into::into)).unwrap()
    }

    fn options(args: &[&str], env: Option<&str>) -> Options {
        match parse(args, env) {
            Command::Run(options) => options,
            other => panic!("not a run: {other:?}"),
        }
    }

    fn data(args: &[&str], env: Option<&str>) -> PathBuf {
        options(args, env).data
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

    /// Own definitions: `--external-devices`, else zigbee2mqtt's `<data>/external_converters`.
    #[test]
    fn external_definitions_directory() {
        let external = |args: &[&str], env: Option<&str>| options(args, env).external_dir();
        assert_eq!(external(&[], None), Path::new("data/external_converters"));
        assert_eq!(
            external(&[], Some("/var/z2m")),
            Path::new("/var/z2m/external_converters")
        );
        assert_eq!(
            external(&["--external-devices", "/app/data/external"], None),
            Path::new("/app/data/external")
        );
    }

    /// `validate` checks PATH, else the directory the server loads own definitions from.
    #[test]
    fn validate_path() {
        let validate = |args: &[&str], env: Option<&str>| match parse(args, env) {
            Command::Validate(path) => path,
            other => panic!("not a validation: {other:?}"),
        };
        assert_eq!(
            validate(&["validate"], None),
            Path::new("data/external_converters")
        );
        assert_eq!(
            validate(&["validate", "my.rhai"], None),
            Path::new("my.rhai")
        );
        assert_eq!(
            validate(&["validate", "--data", "/app/data"], None),
            Path::new("/app/data/external_converters")
        );
        assert_eq!(
            validate(&["validate", "--data", "/app/data", "my.rhai"], None),
            Path::new("my.rhai")
        );
        assert_eq!(
            validate(&["validate", "--data", "/app/data"], Some("/var/z2m")),
            Path::new("/var/z2m/external_converters")
        );
        assert_eq!(
            validate(&["validate", "--external-devices", "/x"], None),
            Path::new("/x")
        );
    }

    /// Only the commands take a path; the server's own options aren't the validation's.
    #[test]
    fn misplaced_arguments_are_errors() {
        let error = |args: &[&str]| {
            let args = args.iter().map(ToString::to_string);
            parse_args(args, None).unwrap_err().to_string()
        };
        assert_eq!(
            error(&["my.rhai"]),
            "unknown argument 'my.rhai' (see --help)"
        );
        assert_eq!(
            error(&["validate", "a.rhai", "b.rhai"]),
            "unknown argument 'b.rhai' (see --help)"
        );
        assert_eq!(
            error(&["validate", "--no-adapter"]),
            "unknown argument '--no-adapter' (see --help)"
        );
        assert_eq!(
            error(&["--pause-scale", "2"]),
            "--pause-scale needs a number from 0 to 1"
        );
        assert_eq!(
            error(&["--validate"]),
            "'--validate' is now a command: zigbee2mqtt-rs validate [PATH]"
        );
    }

    /// zigbee2mqtt's pauses unless the tests ask for shorter ones.
    #[test]
    fn pause_scale() {
        assert_eq!(options(&[], None).pace, Pace::default());
        assert_eq!(
            Some(options(&["--pause-scale", "0.02"], None).pace),
            Pace::new(0.02)
        );
    }

    /// Everything after `print-definition` is its own.
    #[test]
    fn print_definition_takes_the_rest() {
        match parse(&["print-definition", "--site", "x.json", "--data"], None) {
            Command::PrintDefinition(args) => assert_eq!(args, ["--site", "x.json", "--data"]),
            other => panic!("not print-definition: {other:?}"),
        }
    }
}
