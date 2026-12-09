//! Install codes (zigbee-herdsman `controller/helpers/installCodes.ts` and the
//! `crc16X25` / `aes128MmoHash` of `zspec/utils.ts`): parsing the codes printed on devices,
//! checking (or fixing) their CRC, and deriving the link key a device joins with.

use aes::Aes128;
use aes::cipher::generic_array::GenericArray;
use aes::cipher::{BlockEncrypt, KeyInit};
use anyhow::{Result, bail};

use crate::types::Ieee;

/// Valid install code sizes, the CRC included (`INSTALL_CODE_SIZES`).
const SIZES: [usize; 4] = [18, 8, 10, 14];
/// `INSTALL_CODE_CRC_SIZE`
const CRC_SIZE: usize = 2;
const BLOCK: usize = 16;

/// `parseInstallCode`: the device's IEEE address and the code, from the formats vendors print:
/// `...Z:<ieee>$I:<code>...` (Ubisys, Danfoss, Inovelli, Ledvance), `<ieee>|<code>` (Müller
/// Licht, Innr), `|<ieee>|<code>|` (frient), `G$M:...$A:<ieee>$I:<code>` (Aqara),
/// `HUE:Z:<code> M:<ieee>...` (Hue), or a 95 / 91 character code.
pub fn parse(code: &str) -> Result<(Ieee, Vec<u8>)> {
    let (ieee, key) = split(code).ok_or_else(|| {
        anyhow::anyhow!(
            "Unsupported install code, got {} chars, expected 95 or 91 chars, or known format",
            code.chars().count()
        )
    })?;
    let ieee = format!("0x{}", ieee.to_lowercase()).parse()?;
    Ok((ieee, hex_bytes(key)))
}

/// The IEEE address and code text of a known format.
fn split(code: &str) -> Option<(&str, &str)> {
    let ieee = |s: &str| s.len() == 16 && alnum(s);
    // ...Z:<ieee>$I:<key>... (the first such match)
    let mut rest = code;
    while let Some(i) = rest.find("Z:") {
        let after = &rest[i + 2..];
        if let (Some(id), Some(key)) = (after.get(..16), after.get(16..))
            && ieee(id)
            && let Some(key) = key.strip_prefix("$I:")
        {
            let key = leading_alnum(key);
            if !key.is_empty() {
                return Some((id, key));
            }
        }
        rest = &rest[i + 2..];
    }
    // |?<ieee>|<key>|?
    let inner = code.strip_prefix('|').unwrap_or(code);
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    if let Some((id, key)) = inner.split_once('|')
        && ieee(id)
        && !key.is_empty()
        && alnum(key)
    {
        return Some((id, key));
    }
    // G$M:...$A:<ieee>$I:<key>
    if code.starts_with("G$M:")
        && let Some(i) = code.rfind("$A:")
        && i > 4
        && let Some((id, key)) = code[i + 3..].split_once("$I:")
        && ieee(id)
        && !key.is_empty()
        && alnum(key)
    {
        return Some((id, key));
    }
    // HUE:Z:<key> M:<ieee>
    if let Some(rest) = code.strip_prefix("HUE:Z:") {
        let key = leading_alnum(rest);
        if let Some(id) = rest[key.len()..]
            .strip_prefix(" M:")
            .and_then(|r| r.get(..16))
            && !key.is_empty()
            && ieee(id)
        {
            return Some((id, key));
        }
    }
    let len = code.len();
    if (len == 95 || len == 91) && code.is_ascii() {
        let key_start = len - if len == 95 { 36 } else { 32 };
        return Some((&code[key_start - 19..key_start - 3], &code[key_start..]));
    }
    None
}

fn alnum(s: &str) -> bool {
    s.bytes().all(|b| b.is_ascii_alphanumeric())
}

fn leading_alnum(s: &str) -> &str {
    let end = s
        .bytes()
        .position(|b| !b.is_ascii_alphanumeric())
        .unwrap_or(s.len());
    &s[..end]
}

/// `Buffer.from(key.match(/.{1,2}/g).map((d) => parseInt(d, 16)))`: pairs of hex digits, an
/// invalid pair is 0 (`NaN` in a buffer).
fn hex_bytes(s: &str) -> Vec<u8> {
    s.as_bytes()
        .chunks(2)
        .map(|pair| {
            std::str::from_utf8(pair)
                .ok()
                .and_then(leading_hex)
                .unwrap_or(0)
        })
        .collect()
}

/// `parseInt(d, 16)` truncated to a byte: the leading hex digits.
fn leading_hex(s: &str) -> Option<u8> {
    let end = s
        .bytes()
        .position(|b| !b.is_ascii_hexdigit())
        .unwrap_or(s.len());
    u8::from_str_radix(&s[..end], 16).ok()
}

/// Why [`check`] changed a code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adjusted {
    InvalidCrc,
    MissingCrc,
}

impl Adjusted {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::InvalidCrc => "invalid CRC",
            Self::MissingCrc => "missing CRC",
        }
    }
}

/// `checkInstallCode(code, true)`: the code with a valid CRC (fixed or appended when wrong or
/// missing). An 8 byte code is always taken as one with a wrong CRC.
pub fn check(code: &[u8]) -> Result<(Vec<u8>, Option<Adjusted>)> {
    for size in SIZES {
        if code.len() == size {
            let crc = crc16_x25(&code[..size - CRC_SIZE]).to_le_bytes();
            if code[size - CRC_SIZE..] == crc {
                return Ok((code.to_vec(), None));
            }
            let mut fixed = code.to_vec();
            fixed[size - CRC_SIZE..].copy_from_slice(&crc);
            return Ok((fixed, Some(Adjusted::InvalidCrc)));
        }
        if code.len() == size - CRC_SIZE {
            let mut fixed = code.to_vec();
            fixed.extend(crc16_x25(code).to_le_bytes());
            return Ok((fixed, Some(Adjusted::MissingCrc)));
        }
    }
    bail!("Install code {} has invalid size", hex::encode(code))
}

/// CRC-16/X-25 (`calcCRC(data, 16, 0x1021, 0xffff, 0xffff, true, true)`).
pub fn crc16_x25(data: &[u8]) -> u16 {
    let mut crc: u16 = 0xffff;
    for &b in data {
        crc ^= u16::from(b);
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0x8408
            } else {
                crc >> 1
            };
        }
    }
    crc ^ 0xffff
}

/// `aes128MmoHash`: AES-128 Matyas-Meyer-Oseas hash, the link key derived from an install code
/// (Zigbee document 13-0402-13, 10.1).
pub fn aes128_mmo_hash(data: &[u8]) -> [u8; BLOCK] {
    let mut hash = [0u8; BLOCK];
    let mut chunks = data.chunks_exact(BLOCK);
    for block in chunks.by_ref() {
        mmo_update(&mut hash, block);
    }
    let rest = chunks.remainder();
    let mut temp = [0u8; BLOCK];
    temp[..rest.len()].copy_from_slice(rest);
    // a 1 bit, then zeros
    temp[rest.len()] = 0x80;
    if BLOCK - rest.len() < 3 {
        mmo_update(&mut hash, &temp);
        temp = [0; BLOCK];
    }
    // the length in bits, big endian, in the last two bytes (herdsman keeps the low 16 bits)
    let [.., high, low] = (data.len() << 3).to_be_bytes();
    temp[BLOCK - 2] = high;
    temp[BLOCK - 1] = low;
    mmo_update(&mut hash, &temp);
    hash
}

/// One block: the hash so far is the key, the result is the encrypted block XOR the block.
fn mmo_update(hash: &mut [u8; BLOCK], block: &[u8]) {
    let cipher = Aes128::new(GenericArray::from_slice(hash));
    let mut out = GenericArray::clone_from_slice(block);
    cipher.encrypt_block(&mut out);
    for (h, (e, b)) in hash.iter_mut().zip(out.iter().zip(block)) {
        *h = e ^ b;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_formats_are_parsed() {
        // expected values: zigbee-herdsman 11.2's `parseInstallCode` on the same codes
        let cases = [
            (
                "RB01SG0D831018264800400000000000000000009035EAFFFE424783DLKAE3B287281CF16F550733A0CEC38AA31E802",
                "0x9035eafffe424783",
                "ae3b287281cf16f550733a0cec38aa31e802",
            ),
            (
                "RB01SG0D836591B3CC0010000000000000000000000D6F00179F2BC9DLKD0F471C9BBA2C0208608E91EED17E2B1",
                "0x000d6f00179f2bc9",
                "d0f471c9bba2c0208608e91eed17e2b1",
            ),
            ("83FED3407A939723A5C639B26916D505C3B5", "", ""),
            (
                "G$M:DPL1V$A:54EF441000BBD24E$I:A2F8A06BC8B4F8A3B8B6FF6B3D6A5D1E00C5",
                "0x54ef441000bbd24e",
                "a2f8a06bc8b4f8a3b8b6ff6b3d6a5d1e00c5",
            ),
            (
                "HUE:Z:9F64E28FAA9F06B8A2A45C1D6BBB7EB1E2A2 M:001788010D4E7F6A D:U001",
                "0x001788010d4e7f6a",
                "9f64e28faa9f06b8a2a45c1d6bbb7eb1e2a2",
            ),
            (
                "0x10:Z:00158D0001B6F2A6$I:EE19A1E5EBBC0C2C2FE70E65D0E0E9E4AF8D$S:1",
                "0x00158d0001b6f2a6",
                "ee19a1e5ebbc0c2c2fe70e65d0e0e9e4af8d",
            ),
            (
                "|0015BC001E009A25|5E3B9B6F4C0C1D0A2B0C3D4E5F6A7B8C9D0E|",
                "0x0015bc001e009a25",
                "5e3b9b6f4c0c1d0a2b0c3d4e5f6a7b8c9d0e",
            ),
            ("0015BC001E009A25|5E3B", "0x0015bc001e009a25", "5e3b"),
        ];
        for (code, ieee, key) in cases {
            match parse(code) {
                Ok((i, k)) => {
                    assert_eq!(i.to_string(), ieee, "{code}");
                    assert_eq!(hex::encode(k), key, "{code}");
                }
                Err(e) => {
                    assert!(ieee.is_empty(), "{code}: {e}");
                    assert_eq!(
                        e.to_string(),
                        "Unsupported install code, got 36 chars, expected 95 or 91 chars, or known format"
                    );
                }
            }
        }
    }

    #[test]
    fn crc_is_checked_fixed_or_appended() {
        let code = hex::decode("83fed3407a939723a5c639b26916d505c3b5").unwrap();
        assert_eq!(check(&code).unwrap(), (code.clone(), None));
        let mut wrong = code.clone();
        wrong[17] = 0;
        assert_eq!(
            check(&wrong).unwrap(),
            (code.clone(), Some(Adjusted::InvalidCrc))
        );
        assert_eq!(
            check(&code[..16]).unwrap(),
            (code.clone(), Some(Adjusted::MissingCrc))
        );
        assert_eq!(
            check(&[1, 2, 3]).unwrap_err().to_string(),
            "Install code 010203 has invalid size"
        );
    }

    #[test]
    fn link_key_is_the_aes_mmo_hash() {
        // expected values: zigbee-herdsman 11.2's `aes128MmoHash`; the first is the example
        // install code of the Base Device Behavior specification
        let code = hex::decode("83fed3407a939723a5c639b26916d505c3b5").unwrap();
        assert_eq!(
            hex::encode(aes128_mmo_hash(&code)),
            "66b6900981e1ee3ca4206b6b861c02bb"
        );
        // 14 bytes: the length needs a block of its own
        let short = hex::decode("0102030405060708090a0b0c0d0e").unwrap();
        assert_eq!(
            hex::encode(aes128_mmo_hash(&short)),
            "4fadfa286193e12078e90df0359cee8f"
        );
        assert_eq!(
            hex::encode(aes128_mmo_hash(&[7; 32])),
            "6f154a0d1e3c5cc5fb5bc1f6f0bf1f5a"
        );
    }
}
