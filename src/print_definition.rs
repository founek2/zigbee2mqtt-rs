//! `zigbee2mqtt-rs print-definition [options] <model ID>...`, a development command: the
//! `bridge/devices` definition payload matched for each model ID, as one JSON line each (used to
//! compare scripts with herdsman-converters). `print-definition --site <file>` writes the
//! supported devices of the documentation site, `print-definition --coverage <file>` how many of
//! zigbee2mqtt's devices are ported, `print-definition --zha-coverage <file>` how many of the
//! devices of ZHA's quirks are supported, `print-definition --settings <file>` its
//! settings reference, and `print-definition --discovery <file>` the Home Assistant discovery of
//! every definition ([`crate::print_discovery`]).

use std::io::{BufRead, Write};

use devices::print::{
    PrintOptions, load_registry, print_definitions, print_with, write_site_coverage,
    write_site_devices, write_zha_coverage,
};

const USAGE: &str = r#"Usage: zigbee2mqtt-rs print-definition [options] <model ID>...
       zigbee2mqtt-rs print-definition --site <file>
       zigbee2mqtt-rs print-definition --coverage <file> [--badge <file>]
       zigbee2mqtt-rs print-definition --zha-coverage <file> [--badge <file>]
       zigbee2mqtt-rs print-definition --settings <file>
       zigbee2mqtt-rs print-definition --discovery <file> [--config FILE] [--devices DIR]
       zigbee2mqtt-rs print-definition --batch [--devices DIR]

Prints {"model_id", "definition"} (or {"model_id", "error"}) per model ID, one JSON line each.

Options:
  --manufacturer NAME   manufacturerName of the device (fingerprints)
  --app-version N       applicationVersion of the device (fingerprints)
  --sw-build-id ID      softwareBuildID of the device (fingerprints)
  --model MODEL         definition to use when no device matches (fingerprints with endpoints)
  --devices DIR         *.rhai definitions below DIR instead of the ones built into the binary
  --dummy               exposes for herdsman's dummy device (as in bridge/definitions)
  --batch               load the definitions once, then read one request per stdin line: a JSON
                        array of the arguments above (`["<model ID>", "--manufacturer", ..]`);
                        prints one JSON line per model ID, or `{"error": ..}` for a bad request
  --site FILE           write the supported devices of the documentation site (devices.json)
                        from the bundled definitions and docs/verified.yaml (run in the
                        repository root)
  --coverage FILE       write how many of zigbee-herdsman-converters' definitions are ported
                        (coverage.json of the documentation site), counted against
                        docs/devices/herdsman.json (run in the repository root)
  --zha-coverage FILE   write how many of the devices of ZHA's quirks a definition matches
                        (zha-coverage.json of the documentation site), counted against
                        docs/devices/zha.json (run in the repository root)
  --badge FILE          with --coverage or --zha-coverage, also the shields.io endpoint badge of
                        the README
  --settings FILE       write the settings reference of the documentation site
                        (settings.json) from the settings' doc comments
  --discovery FILE      write the exposes and the Home Assistant discovery messages of one device
                        of every definition, to compare them with zigbee2mqtt's
  --config FILE         configuration.yaml for --discovery (default: Home Assistant, availability
                        and last_seen enabled)"#;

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

/// Runs the command with its arguments (those after `print-definition`); the exit code: 0, 1
/// when a model ID matched nothing or a file couldn't be written, 2 for a bad command line.
pub async fn run(args: &[String]) -> i32 {
    if args.iter().any(|a| a == "-h" || a == "--help") {
        let _ = writeln!(std::io::stdout(), "{USAGE}");
        return 0;
    }
    if let Some(i) = args.iter().position(|a| a == "--site") {
        let Some(out) = args.get(i + 1) else {
            eprintln!("error: --site needs a file\n\n{USAGE}");
            return 2;
        };
        let docs = std::path::Path::new("docs");
        return match write_site_devices(docs, std::path::Path::new(out)) {
            Ok(n) => {
                eprintln!("{n} devices written to {out}");
                0
            }
            Err(e) => {
                eprintln!("error: {e:#}");
                1
            }
        };
    }
    if args.iter().any(|a| a == "--coverage") {
        return coverage(args, "--coverage");
    }
    if args.iter().any(|a| a == "--zha-coverage") {
        return coverage(args, "--zha-coverage");
    }
    if let Some(i) = args.iter().position(|a| a == "--settings") {
        let Some(out) = args.get(i + 1) else {
            eprintln!("error: --settings needs a file\n\n{USAGE}");
            return 2;
        };
        return write_settings(std::path::Path::new(out));
    }
    if args.iter().any(|a| a == "--discovery") {
        return write_discovery(args).await;
    }
    if args.iter().any(|a| a == "--batch") {
        return batch(args);
    }
    let (options, ids) = match parse(args) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("error: {e}\n\n{USAGE}");
            return 2;
        }
    };
    match print_definitions(&ids, &options, &mut std::io::stdout().lock()) {
        Ok(true) => 0,
        Ok(false) => 1,
        Err(e) => {
            eprintln!("error: {e:#}");
            2
        }
    }
}

/// `--coverage FILE [--badge FILE]`: what [`write_site_coverage`] counts;
/// `--zha-coverage FILE [--badge FILE]`: what [`write_zha_coverage`] counts.
fn coverage(args: &[String], flag: &str) -> i32 {
    let value = |name: &str| {
        let i = args.iter().position(|a| a == name)?;
        Some(args.get(i + 1).map(std::path::Path::new))
    };
    let (Some(Some(out)), badge) = (value(flag), value("--badge")) else {
        eprintln!("error: {flag} needs a file\n\n{USAGE}");
        return 2;
    };
    let Some(badge) = badge.map_or(Some(None), |b| b.map(Some)) else {
        eprintln!("error: --badge needs a file\n\n{USAGE}");
        return 2;
    };
    let docs = std::path::Path::new("docs");
    let counted = if flag == "--zha-coverage" {
        write_zha_coverage(docs, out, badge).map(|c| {
            format!(
                "{} of {} devices of zha-quirks {} supported ({}%)",
                c.supported, c.zha, c.zha_quirks_version, c.percent
            )
        })
    } else {
        write_site_coverage(docs, out, badge).map(|c| {
            format!(
                "{} of {} definitions of zigbee-herdsman-converters {} ported ({}%)",
                c.ported, c.herdsman, c.herdsman_version, c.percent
            )
        })
    };
    match counted {
        Ok(summary) => {
            eprintln!("{summary}, written to {}", out.display());
            0
        }
        Err(e) => {
            eprintln!("error: {e:#}");
            1
        }
    }
}

/// `--settings`: every setting with its doc comment, type, default, restart flag and variable.
fn write_settings(out: &std::path::Path) -> i32 {
    let settings = app::config::settings_reference();
    let written = serde_json::to_string_pretty(&settings)
        .map_err(std::io::Error::other)
        .and_then(|json| std::fs::write(out, json + "\n"));
    match written {
        Ok(()) => {
            eprintln!("{} settings written to {}", settings.len(), out.display());
            0
        }
        Err(e) => {
            eprintln!("error: {}: {e}", out.display());
            1
        }
    }
}

/// `--discovery <file>` with its options.
async fn write_discovery(args: &[String]) -> i32 {
    let (mut out, mut config, mut devices) = (None, None, None);
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        let value = match arg.as_str() {
            "--discovery" => &mut out,
            "--config" => &mut config,
            "--devices" => &mut devices,
            other => {
                eprintln!("error: unexpected argument {other}\n\n{USAGE}");
                return 2;
            }
        };
        *value = it.next().map(std::path::PathBuf::from);
        if value.is_none() {
            eprintln!("error: {arg} needs a value\n\n{USAGE}");
            return 2;
        }
    }
    let Some(out) = out else {
        eprintln!("error: --discovery needs a file\n\n{USAGE}");
        return 2;
    };
    let written = match load_registry(devices.as_deref()) {
        Ok(registry) => crate::print_discovery::write(registry, config.as_deref(), &out).await,
        Err(e) => Err(e),
    };
    match written {
        Ok(n) => {
            eprintln!("{n} devices written to {}", out.display());
            0
        }
        Err(e) => {
            eprintln!("error: {e:#}");
            1
        }
    }
}

/// `--batch`: one registry, many requests (each a JSON array of arguments on a line of stdin).
fn batch(args: &[String]) -> i32 {
    let devices = args
        .iter()
        .position(|a| a == "--devices")
        .and_then(|i| args.get(i + 1))
        .map(std::path::PathBuf::from);
    let registry = match load_registry(devices.as_deref()) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: {e:#}");
            return 2;
        }
    };
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        let request = serde_json::from_str::<Vec<String>>(&line)
            .map_err(|e| format!("bad request: {e}"))
            .and_then(|a| parse(&a));
        let written = match request {
            Ok((options, ids)) => print_with(&registry, &ids, &options, &mut out)
                .map(|_| ())
                .map_err(|e| format!("{e:#}")),
            Err(e) => Err(e),
        };
        let flushed = match written {
            Ok(()) => out.flush(),
            Err(e) => {
                writeln!(out, "{}", serde_json::json!({ "error": e })).and_then(|()| out.flush())
            }
        };
        if flushed.is_err() {
            break;
        }
    }
    0
}
