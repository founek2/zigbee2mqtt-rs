//! JavaScript string methods whose lengths count UTF-16 code units.

/// `text.padStart(width, fill)`: `fill` repeated in front of `text` (the last copy cut short) until
/// it is `width` UTF-16 code units long. A text already that long, or an empty `fill`, stays as it
/// is.
pub fn pad_start(text: &str, width: usize, fill: &str) -> String {
    let len = text.encode_utf16().count();
    if len >= width || fill.is_empty() {
        return text.to_owned();
    }
    let units: Vec<u16> = fill.encode_utf16().cycle().take(width - len).collect();
    // a cut in a surrogate pair leaves a lone surrogate, which a Rust string replaces
    String::from_utf16_lossy(&units) + text
}

#[cfg(test)]
mod tests {
    use super::pad_start;

    #[test]
    fn pad_start_matches_javascript() {
        // `"5".padStart(2, "0")`, `"-5".padStart(2, "0")`, `"10".padStart(2, "0")`
        assert_eq!(pad_start("5", 2, "0"), "05");
        assert_eq!(pad_start("-5", 2, "0"), "-5");
        assert_eq!(pad_start("2.5", 2, "0"), "2.5");
        assert_eq!(pad_start("123", 2, "0"), "123");
        // `"abc".padStart(10, "foo")`, `"abc".padStart(6, "123465")`, `"abc".padStart(8, "0")`
        assert_eq!(pad_start("abc", 10, "foo"), "foofoofabc");
        assert_eq!(pad_start("abc", 6, "123465"), "123abc");
        assert_eq!(pad_start("abc", 8, "0"), "00000abc");
        assert_eq!(pad_start("abc", 10, ""), "abc");
        assert_eq!(pad_start("", 3, " "), "   ");
        // "°" is one code unit, "😀" two
        assert_eq!(pad_start("°", 3, "0"), "00°");
        assert_eq!(pad_start("😀", 3, "0"), "0😀");
    }
}
