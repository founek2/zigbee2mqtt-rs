//! `crypto::*`: what device scripts use of Node's `node:crypto`. AES-128-ECB with Node's
//! default PKCS#7 padding (`createCipheriv("aes-128-ecb", key, null)`, `update` + `final`),
//! `randomBytes(n)` and `randomInt(max)`.

use aes::Aes128;
use aes::cipher::{BlockDecrypt, BlockEncrypt, KeyInit, generic_array::GenericArray};
use rhai::{Array, Dynamic, FuncRegistration, Module};

use super::super::RhaiResult;
use super::super::convert::strict_bytes;
use super::super::limits::{MAX_ENTRIES, checked_size};

const BLOCK: usize = 16;

fn cipher(key: &Array) -> RhaiResult<Aes128> {
    let key = strict_bytes(key, "key")?;
    Aes128::new_from_slice(&key).map_err(|_| "Invalid key length".into())
}

/// `createCipheriv("aes-128-ecb", key, null)`: the data padded to whole blocks (PKCS#7, a
/// block of padding when it is whole already), each block encrypted on its own.
fn encrypt(key: Array, data: Array) -> RhaiResult<Array> {
    let aes = cipher(&key)?;
    let mut data = strict_bytes(&data, "data")?;
    let pad = BLOCK - data.len() % BLOCK;
    data.resize(data.len() + pad, u8::try_from(pad).unwrap_or(0));
    for block in data.as_chunks_mut::<BLOCK>().0 {
        aes.encrypt_block(GenericArray::from_mut_slice(block));
    }
    Ok(to_array(&data))
}

/// `createDecipheriv("aes-128-ecb", key, null)`: Node's errors for data that isn't whole
/// blocks or whose padding isn't PKCS#7 (a wrong key, mostly).
fn decrypt(key: Array, data: Array) -> RhaiResult<Array> {
    let aes = cipher(&key)?;
    let mut data = strict_bytes(&data, "data")?;
    if data.is_empty() || data.len() % BLOCK != 0 {
        return Err("error:1C80006B:Provider routines::wrong final block length".into());
    }
    for block in data.as_chunks_mut::<BLOCK>().0 {
        aes.decrypt_block(GenericArray::from_mut_slice(block));
    }
    let pad = usize::from(data.last().copied().unwrap_or(0));
    let padded = (1..=BLOCK).contains(&pad)
        && data[data.len() - pad..]
            .iter()
            .all(|&b| usize::from(b) == pad);
    if !padded {
        return Err("error:1C800064:Provider routines::bad decrypt".into());
    }
    data.truncate(data.len() - pad);
    Ok(to_array(&data))
}

fn to_array(bytes: &[u8]) -> Array {
    bytes.iter().map(|b| Dynamic::from(i64::from(*b))).collect()
}

/// `randomBytes(n)`
fn random_bytes(n: i64) -> RhaiResult<Array> {
    let n = checked_size(n, MAX_ENTRIES, "randomBytes size")?;
    #[cfg(test)]
    if let Some(bytes) = crate::utils::seeded_bytes(n) {
        return Ok(to_array(&bytes));
    }
    Ok(to_array(
        &(0..n).map(|_| rand::random::<u8>()).collect::<Vec<_>>(),
    ))
}

/// `randomInt(max)`: an integer in `0..max`
fn random_int(max: i64) -> RhaiResult<i64> {
    if max <= 0 {
        return Err(format!("The value of \"max\" is out of range. It must be greater than the value of \"min\" (0). Received {max}").into());
    }
    #[cfg(test)]
    if let Some(bytes) = crate::utils::seeded_bytes(4) {
        return Ok(i64::from(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])) % max);
    }
    Ok(rand::random_range(0..max))
}

pub(in crate::script) fn crypto_module() -> Module {
    let mut m = Module::new();
    FuncRegistration::new("aes_128_ecb_encrypt").set_into_module(&mut m, encrypt);
    FuncRegistration::new("aes_128_ecb_decrypt").set_into_module(&mut m, decrypt);
    // their results change from call to call: never evaluated at compile time
    FuncRegistration::new("random_bytes")
        .with_volatility(true)
        .set_into_module(&mut m, random_bytes);
    FuncRegistration::new("random_int")
        .with_volatility(true)
        .set_into_module(&mut m, random_int);
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bytes(hex: &str) -> Array {
        to_array(&protocol::js::buffer::hex_decode(hex))
    }

    fn plain(a: &Array) -> Vec<u8> {
        strict_bytes(a, "bytes").expect("bytes")
    }

    /// Node: `createCipheriv("aes-128-ecb", Buffer.from("000102030405060708090a0b0c0d0e0f", "hex"), null)`
    /// on `00112233445566778899aabbccddeeff` (FIPS-197's example block) gives the example's
    /// ciphertext, then a whole block of padding.
    #[test]
    fn aes_is_nodes_with_pkcs7_padding() {
        let key = || bytes("000102030405060708090a0b0c0d0e0f");
        let text = bytes("00112233445566778899aabbccddeeff");
        let sealed = encrypt(key(), text.clone()).expect("encrypt");
        assert_eq!(sealed.len(), 32);
        assert_eq!(
            plain(&sealed)[..16],
            plain(&bytes("69c4e0d86a7b0430d8cdb78070b4c55a"))[..]
        );
        assert_eq!(
            plain(&decrypt(key(), sealed).expect("decrypt")),
            plain(&text)
        );
        let sealed = encrypt(key(), bytes("0102")).expect("encrypt");
        assert_eq!(plain(&decrypt(key(), sealed).expect("decrypt")), vec![1, 2]);
    }

    #[test]
    fn aes_refuses_what_node_refuses() {
        let key = || bytes("000102030405060708090a0b0c0d0e0f");
        let other = bytes("ffffffffffffffffffffffffffffffff");
        let sealed = encrypt(key(), bytes("0102")).expect("encrypt");
        let refused =
            |r: RhaiResult<Array>, text: &str| r.is_err_and(|e| e.to_string().contains(text));
        assert!(refused(decrypt(other, sealed), "bad decrypt"));
        assert!(refused(
            decrypt(key(), bytes("0102")),
            "wrong final block length"
        ));
        assert!(refused(
            encrypt(bytes("01"), bytes("02")),
            "Invalid key length"
        ));
    }

    #[test]
    fn random_values_are_in_range() {
        assert_eq!(random_bytes(16).unwrap().len(), 16);
        let v = random_int(100_000_000).expect("in range");
        assert!((0..100_000_000).contains(&v));
        assert!(random_int(0).is_err());
    }
}
