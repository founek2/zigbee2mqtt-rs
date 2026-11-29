//! `validate-converters <path>`: checks Rhai device definitions without starting the server.
//!
//! `<path>` is a single `*.rhai` script or a directory whose `*.rhai` files are validated
//! recursively. Exits with 1 when a script fails, 2 on usage errors.

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "Usage: validate-converters <path>\n\n\
    <path>  a *.rhai device definition, or a directory validated recursively";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let path = match args.as_slice() {
        [a] if a == "-h" || a == "--help" => {
            let _ = writeln!(std::io::stdout(), "{USAGE}");
            return ExitCode::SUCCESS;
        }
        [p] => PathBuf::from(p),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match zigbee2mqtt_rs::validate::run(&path, &mut std::io::stdout().lock()) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::from(2)
        }
    }
}
