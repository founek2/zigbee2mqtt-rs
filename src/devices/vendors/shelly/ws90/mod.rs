//! The Shelly / Ecowitt WS90 weather station: readings scaled only when they are real
//! (`ws90Scaled`), the calculated weather values (`shellyModernExtend.ws90CalculatedValues`) and
//! the filter dropping the all-zero frames the station sometimes sends (`ws90IgnoreZeroFrames`).
//!
//! herdsman keeps the readings and histories of the calculations in `device.meta.ws90` and saves
//! it at most once a minute. Here they live in the converter store, loaded from `meta.ws90` on
//! first use, and a responder writes them back to the device record when a save is due.

mod calc;

use std::sync::Arc;

use anyhow::{Result, bail};
use serde_json::{Value as Json, json};

use crate::devices::converters::{fz, num};
use crate::devices::exposes::{Expose, access};
use crate::devices::{
    Action, Extend, FromZigbee, FzImpl, MessageType, Meta, Payload, RespondImpl, Responder,
    ZclMessage, number_json,
};
use crate::js::math_round;
use crate::util::now_ms;
use calc::Ws90Meta;

const TYPES: [MessageType; 2] = [MessageType::AttributeReport, MessageType::ReadResponse];
const STORE: &str = "shelly_ws90";
const WIND: &str = "shellyWS90Wind";
const UV: &str = "shellyWS90UV";
const RAIN: &str = "shellyWS90Rain";

/// `device.meta.ws90`, loaded once from the device record, and whether a save is due.
#[derive(Default)]
struct Ws90Store {
    loaded: bool,
    meta: Ws90Meta,
    save: bool,
}

/// `ws90Scaled(name, raw, invalid)`: `raw / 10` unless it is the ZCL "no value" marker.
fn scaled(name: &str, raw: Option<&Json>, invalid: f64) -> Option<(String, Json)> {
    let v = raw?.as_f64().filter(|v| *v != invalid)?;
    Some((name.to_string(), number_json(v / 10.0)))
}

/// A numeric's `fzConvert: (model, msg) => ws90Scaled(name, msg.data[attribute], invalid)`.
pub fn fz_scaled(cluster: &str, attribute: &str, name: &str, invalid: f64) -> FromZigbee {
    let (attribute, name) = (attribute.to_string(), name.to_string());
    fz(
        cluster,
        TYPES,
        vec![],
        Arc::new(move |msg, _| {
            scaled(&name, msg.data.get(&attribute), invalid).map(|kv| Payload::from_iter([kv]))
        }),
    )
}

/// Runs `f` on the device's `meta.ws90`, loading it from the device record first.
fn with_meta<R>(meta: &Meta, f: impl FnOnce(&mut Ws90Meta, &mut bool) -> R) -> R {
    meta.store
        .with(&meta.device.ieee_addr, STORE, |s: &mut Ws90Store| {
            if !s.loaded {
                s.meta = meta
                    .device
                    .meta
                    .get("ws90")
                    .and_then(|v| serde_json::from_value(v.clone()).ok())
                    .unwrap_or_default();
                s.loaded = true;
            }
            f(&mut s.meta, &mut s.save)
        })
}

/// `updateWS90CalculatedValues(device, update)`
fn calculated(meta: &Meta, update: Payload) -> Payload {
    with_meta(meta, |m, save| {
        let (result, due) = m.update(update, now_ms());
        *save |= due;
        result
    })
}

/// The new reading of a cluster for the calculations (`None`: nothing to calculate).
fn reading(msg: &ZclMessage) -> Option<Payload> {
    let measured = || num(&msg.data, "measuredValue");
    let one = |k: &str, v: f64| Some(Payload::from_iter([(k.to_string(), number_json(v))]));
    match msg.cluster.as_str() {
        "msTemperatureMeasurement" => one("temperature", measured()? / 100.0),
        "msRelativeHumidity" => one("humidity", measured()? / 100.0),
        "msPressureMeasurement" => one("pressure", measured()? / 10.0),
        "msIlluminanceMeasurement" => {
            let v = measured()?;
            let lux = if v > 0.0 {
                math_round(10f64.powf((v - 1.0) / 10000.0))
            } else {
                0.0
            };
            one("illuminance", lux)
        }
        UV => scaled("uv_index", msg.data.get("uvIndex"), 255.0).map(|kv| Payload::from_iter([kv])),
        WIND => Some(Payload::from_iter(
            [
                scaled("wind_speed", msg.data.get("windSpeed"), 65535.0),
                scaled("wind_direction", msg.data.get("windDirection"), 65535.0),
                scaled("gust_speed", msg.data.get("gustSpeed"), 65535.0),
            ]
            .into_iter()
            .flatten(),
        )),
        _ => None,
    }
}

/// The rain converter: the rain rate is calculated from the precipitation counter first.
fn rain(msg: &ZclMessage, meta: &Meta) -> Payload {
    let mut update = Payload::from_iter(scaled(
        "precipitation",
        msg.data.get("precipitation"),
        16_777_215.0,
    ));
    if let Some(status) = msg.data.get("rainStatus") {
        update.insert("rain_status".into(), json!(crate::js::truthy(status)));
    }
    let precipitation = update.get("precipitation").and_then(Json::as_f64);
    let rate = with_meta(meta, |m, _| m.rain_rate(precipitation, now_ms())).unwrap_or(0.0);
    update.insert("rain_rate".into(), number_json(rate));
    let mut result = calculated(meta, update);
    result.insert("rain_rate".into(), number_json(rate));
    result
}

fn calculated_exposes() -> Vec<Expose> {
    let numeric = |name: &str, unit: &str, description: &str, ha: Option<&str>| {
        let e = Expose::numeric(name, access::STATE)
            .with_unit(unit)
            .with_description(description);
        match ha {
            Some(n) => e.with_homeassistant(json!({"name": n})),
            None => e,
        }
    };
    vec![
        numeric(
            "dew_point",
            "°C",
            "Calculated dew point temperature",
            Some("Dew Point"),
        ),
        numeric(
            "wind_chill",
            "°C",
            "Calculated wind chill temperature",
            Some("Wind Chill"),
        ),
        numeric(
            "humidex",
            "°C",
            "Calculated humidex (feels-like for warm conditions)",
            Some("Humidex"),
        ),
        numeric(
            "apparent_temperature",
            "°C",
            "Calculated apparent temperature",
            Some("Apparent Temperature"),
        ),
        numeric(
            "heat_stress",
            "%",
            "Calculated heat stress percentage (0-100%)",
            None,
        ),
        numeric("rain_rate", "mm/h", "Calculated rainfall rate", None),
        numeric(
            "pressure_trend",
            "hPa/h",
            "Pressure change rate (negative = falling)",
            None,
        ),
        Expose::text("weather_condition", access::STATE)
            .with_description("Weather condition (sunny, rainy, snowy, cloudy, etc.)"),
    ]
}

/// Writes `meta.ws90` to the device record when a save is due.
fn save_responder(cluster: &str) -> Responder {
    Responder {
        cluster: cluster.into(),
        types: TYPES.to_vec(),
        respond: RespondImpl::Native(Arc::new(|_, meta| {
            let due = with_meta(meta, |m, save| {
                std::mem::take(save)
                    .then(|| serde_json::to_value(&*m).ok())
                    .flatten()
            });
            due.map(|value| Action::SetDeviceField {
                field: "meta.ws90".into(),
                value,
                only_if: None,
            })
            .into_iter()
            .collect()
        })),
    }
}

/// `shellyModernExtend.ws90CalculatedValues()`
pub fn calculated_values() -> Extend {
    let clusters = [
        "msTemperatureMeasurement",
        "msRelativeHumidity",
        "msPressureMeasurement",
        "msIlluminanceMeasurement",
        UV,
        WIND,
        RAIN,
    ];
    let from_zigbee = clusters
        .iter()
        .map(|c| {
            fz(
                c,
                TYPES,
                vec![],
                Arc::new(|msg, meta| match msg.cluster.as_str() {
                    RAIN => Some(rain(msg, meta)),
                    _ => Some(calculated(meta, reading(msg)?)),
                }),
            )
        })
        .collect();
    Extend {
        exposes: calculated_exposes(),
        from_zigbee,
        responders: clusters.iter().map(|c| save_responder(c)).collect(),
        ..Default::default()
    }
}

/// `ws90IsZeroFrame`: a reading that can't be real, compared with the last published state.
fn is_zero_frame(msg: &ZclMessage, state: &Payload) -> bool {
    let zero = |k: &str| msg.data.get(k).is_some_and(|v| v.as_f64() == Some(0.0));
    let last = |k: &str| state.get(k).and_then(Json::as_f64);
    match msg.cluster.as_str() {
        "msPressureMeasurement" => zero("measuredValue"),
        "msRelativeHumidity" => zero("measuredValue") && last("humidity").is_some_and(|h| h > 5.0),
        "msTemperatureMeasurement" => {
            zero("measuredValue") && last("temperature").is_some_and(|t| t.abs() > 2.0)
        }
        "msIlluminanceMeasurement" => {
            zero("measuredValue") && last("illuminance").is_some_and(|l| l > 50.0)
        }
        RAIN => zero("precipitation") && last("precipitation").is_some_and(|p| p > 0.0),
        _ => false,
    }
}

/// `ws90IgnoreZeroFrames(extend)`: the extend's converters skip zero frames.
pub fn ignore_zero_frames(mut ext: Extend) -> Result<Extend> {
    for c in &mut ext.from_zigbee {
        let FzImpl::Native(inner) = &c.convert else {
            bail!("shelly::ws90_ignore_zero_frames: only native converters can be wrapped");
        };
        let inner = inner.clone();
        c.convert = FzImpl::Native(Arc::new(move |msg, meta| {
            if is_zero_frame(msg, meta.state) {
                return None;
            }
            inner(msg, meta)
        }));
    }
    Ok(ext)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_markers_are_not_readings() {
        assert_eq!(
            scaled("gust_speed", Some(&json!(65535)), 65535.0),
            None,
            "https://github.com/Koenkk/zigbee2mqtt/issues/31048"
        );
        assert_eq!(
            scaled("gust_speed", Some(&json!(123)), 65535.0),
            Some(("gust_speed".into(), json!(12.3)))
        );
        assert_eq!(scaled("uv_index", Some(&json!("5")), 255.0), None);
    }
}
