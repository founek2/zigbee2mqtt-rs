//! Small helpers shared by all layers.

/// Current time as milliseconds since the Unix epoch (the unit zigbee2mqtt uses everywhere).
pub fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

/// The local time zone offset now, in seconds east of UTC (JavaScript
/// `-new Date().getTimezoneOffset() * 60`).
pub fn local_utc_offset_secs() -> i64 {
    i64::from(chrono::Local::now().offset().local_minus_utc())
}

/// zigbee2mqtt `utils.capitalize`: the first character upper case.
pub fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or_else(String::new, |first| {
        first.to_uppercase().collect::<String>() + c.as_str()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capitalizes_the_first_character() {
        assert_eq!(
            capitalize("statusChangeNotification"),
            "StatusChangeNotification"
        );
        assert_eq!(capitalize("l1"), "L1");
        assert_eq!(capitalize(""), "");
    }
}
