//! Strings carried by Tuya datapoints, as herdsman's inline converters encode them.

use anyhow::{Result, bail};
use serde_json::Value as Json;

use protocol::js;

/// `String(v ?? "").slice(0, n)`: the first `n` UTF-16 code units (all without a limit).
fn utf16_prefix(v: &Json, n: Option<usize>) -> String {
    let s = if v.is_null() {
        String::new()
    } else {
        js::string(v)
    };
    match n {
        Some(n) => String::from_utf16_lossy(&s.encode_utf16().take(n).collect::<Vec<_>>()),
        None => s,
    }
}

/// `TextEncoder().encode(..)` of the first `n` UTF-16 code units.
pub(super) fn utf8_bytes_encode(v: &Json, n: usize) -> Vec<u8> {
    utf16_prefix(v, Some(n)).into_bytes()
}

/// `charCodeAt(0)` of the first `n` UTF-16 code units, as bytes (`Buffer.from`: modulo 256).
pub(super) fn char_codes_encode(v: &Json, n: usize) -> Vec<u8> {
    utf16_prefix(v, Some(n))
        .encode_utf16()
        .map(|u| u.to_le_bytes()[0])
        .collect()
}

/// The UTF-8 bytes of the first `truncate` UTF-16 code units as 4 hex digits each.
pub(super) fn hex_utf8_encode(v: &Json, truncate: Option<usize>) -> String {
    let s = match truncate {
        Some(_) => utf16_prefix(v, truncate),
        None => js::string(v),
    };
    s.bytes().map(|b| format!("{b:04x}")).collect()
}

/// `parseInt` of every 4 hex digits as a byte (`Uint8Array.from`: modulo 256, NaN 0), decoded
/// as UTF-8 with replacement characters (`TextDecoder`).
pub(super) fn hex_utf8_decode(v: &str) -> String {
    let units: Vec<char> = v.chars().collect();
    let bytes: Vec<u8> = units
        .chunks(4)
        .map(|c| {
            let digits: String = c.iter().take_while(|d| d.is_ascii_hexdigit()).collect();
            u32::from_str_radix(&digits, 16).map_or(0, |n| (n % 256).to_le_bytes()[0])
        })
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// `utf16BEHexString.from`: `Buffer.from(hex, "hex")` (up to the first invalid pair),
/// `swap16()` (which throws for an odd byte count), UTF-16LE decoded and trimmed.
pub(super) fn utf16_be_hex_decode(v: &Json) -> Result<String> {
    if !js::truthy(v) {
        return Ok(String::new());
    }
    let s = js::string(v);
    let s = s.trim();
    if !s.len().is_multiple_of(2) {
        return Ok(String::new());
    }
    let bytes: Vec<u8> = s
        .as_bytes()
        .chunks(2)
        .map_while(|p| u8::from_str_radix(std::str::from_utf8(p).ok()?, 16).ok())
        .collect();
    if !bytes.len().is_multiple_of(2) {
        bail!("Buffer size must be a multiple of 16-bits");
    }
    let units: Vec<u16> = bytes
        .chunks(2)
        .map(|p| u16::from_be_bytes([p[0], p[1]]))
        .collect();
    Ok(String::from_utf16_lossy(&units).trim().to_string())
}
