//! Number rounding and formatting shared by converters.
//!
//! Two roundings exist on purpose: herdsman-converters' `utils.precisionRound` uses
//! `Math.round`, which rounds halves towards +infinity (`-2.5` -> `-2`), while the generic
//! converters here round halves away from zero (Rust's `f64::round`). Light / color code uses
//! [`js_precision_round`] to produce exactly the values zigbee2mqtt publishes.

use serde_json::{Value as Json, json};

/// Rounds to `precision` decimals, halves away from zero.
pub fn precision_round(v: f64, precision: u32) -> f64 {
    let f = 10f64.powi(precision as i32);
    (v * f).round() / f
}

/// `utils.precisionRound` with JavaScript's `Math.round` (halves round up).
pub fn js_precision_round(v: f64, precision: u32) -> f64 {
    let f = 10f64.powi(precision as i32);
    (v * f + 0.5).floor() / f
}

/// Integers are published without a fractional part (like JavaScript numbers).
#[expect(
    clippy::cast_possible_truncation,
    reason = "only integral values below 2^53 are converted"
)]
pub fn number_json(v: f64) -> Json {
    if v.fract() == 0.0 && v.abs() < 9.0e15 {
        json!(v as i64)
    } else {
        json!(v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundings_differ_only_on_negative_halves() {
        assert_eq!(precision_round(2.345, 2), js_precision_round(2.345, 2));
        assert_eq!(precision_round(2.5, 0), 3.0);
        assert_eq!(js_precision_round(2.5, 0), 3.0);
        assert_eq!(precision_round(-2.5, 0), -3.0);
        assert_eq!(js_precision_round(-2.5, 0), -2.0);
    }

    #[test]
    fn integers_have_no_fraction() {
        assert_eq!(number_json(21.0).to_string(), "21");
        assert_eq!(number_json(21.5).to_string(), "21.5");
    }
}
