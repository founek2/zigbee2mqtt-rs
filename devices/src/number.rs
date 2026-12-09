//! Number rounding and formatting shared by converters.
//!
//! Two roundings exist on purpose: herdsman-converters' `utils.precisionRound` uses
//! `Math.round`, which rounds halves towards +infinity (`-2.5` -> `-2`), while the generic
//! converters here round halves away from zero (Rust's `f64::round`). Light / color code uses
//! [`js_precision_round`] to produce exactly the values zigbee2mqtt publishes.

/// Rounds to `precision` decimals, halves away from zero.
pub fn precision_round(v: f64, precision: u32) -> f64 {
    let f = 10f64.powi(precision as i32);
    (v * f).round() / f
}

/// `utils.precisionRound(v, precision)`: `Math.round(v * 10 ** precision) / 10 ** precision`
/// (halves round up; `precision` may be any number, as from a `*_precision` option).
pub fn js_precision_round(v: f64, precision: impl Into<f64>) -> f64 {
    let f = 10f64.powf(precision.into());
    protocol::js::math_round(v * f) / f
}

pub use protocol::js::number_json;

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
}
