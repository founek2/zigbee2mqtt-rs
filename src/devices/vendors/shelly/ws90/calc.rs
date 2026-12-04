//! The WS90's calculated weather values (herdsman `calculateDewPoint` ... `calculateWeatherCondition`
//! and `updateWS90CalculatedValues`), with JavaScript's `Math.round`. The readings, the rain and
//! pressure histories and the last save time are kept like herdsman's `device.meta.ws90`.

use serde::{Deserialize, Serialize};
use serde_json::{Value as Json, json};

use crate::devices::{Payload, number_json};
use crate::js::math_round;

/// A reading of a cumulative value at a time (`precipHistory` / `pressureHistory`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(super) struct History {
    value: f64,
    time: i64,
}

/// herdsman's `device.meta.ws90`, also its format in `database.db`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(super) struct Ws90Meta {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    state: Option<Payload>,
    #[serde(
        rename = "precipHistory",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    precip_history: Option<History>,
    #[serde(
        rename = "pressureHistory",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pressure_history: Option<History>,
    #[serde(rename = "lastSave", default, skip_serializing_if = "Option::is_none")]
    last_save: Option<i64>,
}

/// `Math.round(v * 10) / 10`
fn round1(v: f64) -> f64 {
    math_round(v * 10.0) / 10.0
}

/// Magnus formula; `None` without a positive humidity.
fn dew_point(t: f64, rh: f64) -> Option<f64> {
    if rh <= 0.0 {
        return None;
    }
    let (a, b) = (17.27, 237.7);
    let alpha = (a * t) / (b + t) + (rh / 100.0).ln();
    Some(round1((b * alpha) / (a - alpha)))
}

/// Canadian heat index
fn humidex(t: f64, rh: Option<f64>) -> Option<f64> {
    let dew = dew_point(t, rh?)?;
    let ee = 6.11 * (5417.753 * (1.0 / 273.15 - 1.0 / (273.15 + dew))).exp();
    Some(round1(t + 0.5555 * (ee - 10.0)))
}

/// Valid for T <= 10 °C and wind >= 4.8 km/h, else the temperature.
fn wind_chill(t: f64, wind_ms: Option<f64>) -> Option<f64> {
    let wind_kmh = wind_ms? * 3.6;
    if t > 10.0 || wind_kmh < 4.8 {
        return Some(round1(t));
    }
    let k = wind_kmh.powf(0.16);
    Some(round1(13.12 + 0.6215 * t - 11.37 * k + 0.3965 * t * k))
}

/// A sigmoid over temperature, sun, humidity, wind and rain, in %.
fn heat_stress(
    t: f64,
    rh: f64,
    lux: Option<f64>,
    wind_ms: Option<f64>,
    precip: Option<f64>,
) -> f64 {
    // `x || 0`
    let or0 = |v: Option<f64>| v.filter(|v| *v != 0.0 && !v.is_nan()).unwrap_or(0.0);
    let solar = or0(lux) / 100.0;
    let base = t + solar / 100.0 + or0(Some(rh)) / 10.0;
    let cooled = base - or0(wind_ms) / 2.0;
    let adjusted = cooled - if or0(precip) > 0.0 { 3.0 } else { 0.0 };
    let scaled = (adjusted - 18.0) / (42.0 - 18.0);
    let sigmoid = 1.0 / (1.0 + std::f64::consts::E.powf(-4.0 * (scaled - 0.5)));
    math_round(sigmoid * 100.0).max(0.0)
}

/// Wind chill when it is colder, humidex when it is warmer than the temperature.
fn apparent_temperature(t: f64, rh: Option<f64>, wind_ms: Option<f64>) -> f64 {
    if let Some(wc) = wind_chill(t, wind_ms).filter(|wc| *wc < t) {
        return wc;
    }
    if let Some(h) = humidex(t, rh).filter(|h| *h > t) {
        return h;
    }
    round1(t)
}

impl Ws90Meta {
    fn state(&self) -> &Payload {
        static EMPTY: std::sync::LazyLock<Payload> = std::sync::LazyLock::new(Payload::new);
        self.state.as_ref().unwrap_or(&EMPTY)
    }

    fn number(&self, key: &str) -> Option<f64> {
        self.state().get(key).and_then(Json::as_f64)
    }

    /// `calculateRainRate` (mm/h): 0 on the first reading and after a counter reset, `None`
    /// within a minute of the last one.
    pub(super) fn rain_rate(&mut self, precipitation: Option<f64>, now: i64) -> Option<f64> {
        let precipitation = precipitation?;
        let reading = History {
            value: precipitation,
            time: now,
        };
        let Some(history) = self.precip_history else {
            self.precip_history = Some(reading);
            return Some(0.0);
        };
        let elapsed = now - history.time;
        let delta = precipitation - history.value;
        if elapsed < 60_000 {
            return None;
        }
        self.precip_history = Some(reading);
        if delta < 0.0 {
            return Some(0.0);
        }
        #[expect(clippy::cast_precision_loss, reason = "milliseconds well below 2^52")]
        let hours = elapsed as f64 / 3_600_000.0;
        Some(round1(delta / hours).min(300.0))
    }

    /// `calculatePressureTrend` (hPa/h): 0 on the first reading, `None` within 30 minutes of
    /// the last one.
    fn pressure_trend(&mut self, pressure: f64, now: i64) -> Option<f64> {
        let reading = History {
            value: pressure,
            time: now,
        };
        let Some(history) = self.pressure_history else {
            self.pressure_history = Some(reading);
            return Some(0.0);
        };
        let elapsed = now - history.time;
        if elapsed < 1_800_000 {
            return None;
        }
        self.pressure_history = Some(reading);
        #[expect(clippy::cast_precision_loss, reason = "milliseconds well below 2^52")]
        let hours = elapsed as f64 / 3_600_000.0;
        Some(round1((pressure - history.value) / hours))
    }

    /// `calculateWeatherCondition`
    fn weather_condition(&self) -> Option<&'static str> {
        let illuminance = self.number("illuminance")?;
        let rain_rate = self.number("rain_rate");
        let wind = self.number("wind_speed");
        let raining = self.state().get("rain_status") == Some(&json!(true))
            && rain_rate.is_some_and(|r| r > 0.0);
        let rate = rain_rate.unwrap_or(0.0);
        let windy = wind.is_some_and(|w| w > 10.0);
        let low_pressure = self.number("pressure").is_some_and(|p| p < 1000.0);
        let falling = self.number("pressure_trend").is_some_and(|p| p < -2.0);
        let hail = raining
            && rate > 5.0
            && illuminance < 5000.0
            && wind.is_some_and(|w| w > 5.0)
            && (low_pressure || falling);
        let snowing = raining && self.number("temperature").is_some_and(|t| t < 1.0) && !hail;
        Some(if hail {
            "hail"
        } else if snowing {
            "snowy"
        } else if raining && rate > 10.0 {
            "pouring"
        } else if raining {
            "rainy"
        } else if illuminance < 10.0 {
            if windy { "windy" } else { "clear-night" }
        } else if illuminance > 40000.0 {
            if windy { "windy" } else { "sunny" }
        } else if illuminance > 10000.0 {
            if windy {
                "windy-variant"
            } else {
                "partlycloudy"
            }
        } else {
            "cloudy"
        })
    }

    /// `updateWS90CalculatedValues`: merges `update` into the readings and returns the
    /// calculated values, and whether to save (at most once a minute).
    pub(super) fn update(&mut self, update: Payload, now: i64) -> (Payload, bool) {
        self.state.get_or_insert_with(Payload::new).extend(update);
        let mut result = Payload::new();
        let mut put = |k: &str, v: f64| {
            result.insert(k.into(), number_json(v));
        };
        let (temp, humidity) = (self.number("temperature"), self.number("humidity"));
        let wind = self.number("wind_speed");
        if let (Some(t), Some(rh)) = (temp, humidity) {
            if let Some(d) = dew_point(t, rh) {
                put("dew_point", d);
            }
            if let Some(h) = humidex(t, Some(rh)) {
                put("humidex", h);
            }
            let (lux, precip) = (self.number("illuminance"), self.number("precipitation"));
            put("heat_stress", heat_stress(t, rh, lux, wind, precip));
        }
        if let (Some(t), Some(_)) = (temp, wind)
            && let Some(wc) = wind_chill(t, wind)
        {
            put("wind_chill", wc);
        }
        if let Some(t) = temp {
            put(
                "apparent_temperature",
                apparent_temperature(t, humidity, wind),
            );
        }
        if let Some(p) = self.number("pressure") {
            if let Some(trend) = self.pressure_trend(p, now) {
                put("pressure_trend", trend);
                if let Some(s) = self.state.as_mut() {
                    s.insert("pressure_trend".into(), number_json(trend));
                }
            } else if let Some(trend) = self.number("pressure_trend") {
                put("pressure_trend", trend);
            }
        }
        if let Some(c) = self.weather_condition() {
            result.insert("weather_condition".into(), json!(c));
        }
        let save = self.last_save.is_none_or(|t| now - t >= 60_000);
        if save {
            self.last_save = Some(now);
        }
        (result, save)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(v: Json) -> Payload {
        v.as_object().cloned().unwrap_or_default()
    }

    /// Expected values from herdsman's functions run in node on the same inputs.
    #[test]
    fn formulas_match_herdsman() {
        assert_eq!(dew_point(20.0, 50.0), Some(9.3));
        assert_eq!(dew_point(20.0, 0.0), None);
        assert_eq!(humidex(30.0, Some(70.0)), Some(41.2));
        assert_eq!(wind_chill(-5.0, Some(5.0)), Some(-11.2));
        assert_eq!(wind_chill(15.0, Some(5.0)), Some(15.0));
        assert_eq!(
            heat_stress(25.0, 60.0, Some(50000.0), Some(3.0), Some(0.0)),
            68.0
        );
        assert_eq!(apparent_temperature(-5.0, Some(80.0), Some(5.0)), -11.2);
        assert_eq!(apparent_temperature(30.0, Some(70.0), None), 41.2);
    }

    #[test]
    fn histories_rates_and_condition() {
        let mut m = Ws90Meta::default();
        assert_eq!(m.rain_rate(Some(10.0), 0), Some(0.0));
        assert_eq!(m.rain_rate(Some(10.5), 30_000), None);
        assert_eq!(m.rain_rate(Some(11.0), 600_000), Some(6.0));
        // a counter reset rebases the history
        assert_eq!(m.rain_rate(Some(0.2), 1_200_000), Some(0.0));
        let (r, save) = m.update(p(json!({"pressure": 1010.0})), 0);
        assert_eq!(r, p(json!({"pressure_trend": 0})));
        assert!(save);
        let (r, save) = m.update(p(json!({"pressure": 1005.0})), 1_000_000);
        assert_eq!(r, p(json!({"pressure_trend": 0})), "kept until 30 minutes");
        assert!(save);
        let (r, save) = m.update(p(json!({"pressure": 1000.0})), 3_600_000);
        assert_eq!(r, p(json!({"pressure_trend": -10})));
        assert!(save);
        let (r, save) = m.update(
            p(
                json!({"illuminance": 3000, "rain_status": true, "rain_rate": 6.0,
                     "wind_speed": 6.0, "temperature": 0.5}),
            ),
            3_610_000,
        );
        assert!(!save, "saved within a minute");
        assert_eq!(
            r,
            p(
                json!({"wind_chill": -4.8, "apparent_temperature": -4.8, "pressure_trend": -10,
                     "weather_condition": "hail"})
            )
        );
    }

    #[test]
    fn meta_round_trips_in_herdsman_format() {
        let mut m = Ws90Meta::default();
        m.rain_rate(Some(1.5), 1000);
        m.update(p(json!({"temperature": 21.5})), 2000);
        let j = serde_json::to_value(&m).unwrap();
        assert_eq!(
            j,
            json!({"state": {"temperature": 21.5}, "precipHistory": {"value": 1.5, "time": 1000},
                   "lastSave": 2000})
        );
        assert_eq!(serde_json::from_value::<Ws90Meta>(j).unwrap(), m);
    }
}
