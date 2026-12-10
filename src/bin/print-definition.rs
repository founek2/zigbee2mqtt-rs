//! `print-definition [options] <model ID>...`: the `bridge/devices` definition payload matched
//! for each model ID, as one JSON line each (used to compare scripts with herdsman-converters).
//! `print-definition --docs` regenerates the device table of `docs/devices.md`.

use std::io::Write;
use std::process::ExitCode;

use zigbee2mqtt_rs::print_definition::{PrintOptions, print_definitions, write_devices_docs};

const USAGE: &str = "Usage: print-definition [options] <model ID>...
       print-definition --docs

Prints {\"model_id\", \"definition\"} (or {\"model_id\", \"error\"}) per model ID, one JSON line each.

Options:
  --manufacturer NAME   manufacturerName of the device (fingerprints)
  --app-version N       applicationVersion of the device (fingerprints)
  --sw-build-id ID      softwareBuildID of the device (fingerprints)
  --model MODEL         definition to use when no device matches (fingerprints with endpoints)
  --devices DIR         *.rhai definitions below DIR instead of the ones built into the binary
  --dummy               exposes for herdsman's dummy device (as in bridge/definitions)
  --docs                regenerate the device table of docs/devices.md (run in the repository
                        root) from the bundled definitions and docs/verified.yaml";

fn parse(args: &[String]) -> Result<(PrintOptions, Vec<String>), String> {
    let mut options = PrintOptions::default();
    let mut ids = vec![];
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut value = |name: &str| it.next().cloned().ok_or(format!("{name} needs a value"));
        match a.as_str() {
            "--manufacturer" => options.manufacturer = Some(value(a)?),
            "--app-version" => {
                let v = value(a)?;
                options.app_version =
                    Some(v.parse().map_err(|_| format!("bad --app-version {v}"))?);
            }
            "--sw-build-id" => options.sw_build_id = Some(value(a)?),
            "--model" => options.model = Some(value(a)?),
            "--devices" => options.devices = Some(value(a)?.into()),
            "--dummy" => options.dummy = true,
            o if o.starts_with("--") => return Err(format!("unknown option {o}")),
            id => ids.push(id.to_string()),
        }
    }
    if ids.is_empty() {
        return Err("no model ID given".into());
    }
    Ok((options, ids))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        let _ = writeln!(std::io::stdout(), "{USAGE}");
        return ExitCode::SUCCESS;
    }
    if args.iter().any(|a| a == "--docs") {
        return match write_devices_docs(std::path::Path::new("docs")) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("error: {e:#}");
                ExitCode::FAILURE
            }
        };
    }
    let (options, ids) = match parse(&args) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("error: {e}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match print_definitions(&ids, &options, &mut std::io::stdout().lock()) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::from(2)
        }
    }
}
