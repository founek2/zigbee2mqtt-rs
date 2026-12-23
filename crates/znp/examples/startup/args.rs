//! Command line of the bring-up example.

/// Arguments of the bring-up example.
pub(super) struct Args {
    pub(super) path: String,
    pub(super) permit_join: bool,
    pub(super) close_join: bool,
    pub(super) onoff: Option<(u16, bool)>,
}

impl Args {
    pub(super) fn parse(mut args: impl Iterator<Item = String>) -> Result<Args, String> {
        let mut parsed = Args {
            path: String::new(),
            permit_join: false,
            close_join: false,
            onoff: None,
        };
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--permit-join" => parsed.permit_join = true,
                "--close-join" => parsed.close_join = true,
                "--onoff" => {
                    let nwk = args
                        .next()
                        .ok_or("--onoff needs a network address and on|off")?;
                    let action = args.next().ok_or("--onoff needs on|off")?;
                    let nwk = parse_nwk(&nwk)?;
                    let on = match action.as_str() {
                        "on" | "1" => true,
                        "off" | "0" => false,
                        _ => return Err(format!("--onoff expects on or off, not {action}")),
                    };
                    parsed.onoff = Some((nwk, on));
                }
                _ if arg.starts_with("--") => return Err(format!("unknown option: {arg}")),
                _ if parsed.path.is_empty() => parsed.path = arg,
                _ => return Err(format!("unexpected argument: {arg}")),
            }
        }
        if parsed.path.is_empty() {
            return Err(
                "usage: startup <serial-path> [--permit-join] [--close-join] [--onoff <nwk> on|off]"
                    .into(),
            );
        }
        Ok(parsed)
    }
}

fn parse_nwk(value: &str) -> Result<u16, String> {
    let parsed = match value.strip_prefix("0x") {
        Some(hex) => u16::from_str_radix(hex, 16),
        None => value.parse::<u16>(),
    };
    parsed.map_err(|_| format!("not a network address: {value}"))
}
