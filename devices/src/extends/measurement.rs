//! `m.temperature()` / `m.humidity()`

use crate::Extend;
use crate::exposes::access;
use crate::extends::{AttributeArgs, NumericArgs, ReportingConfig, Scale, numeric};

fn measurement(
    name: &str,
    cluster: &str,
    unit: &str,
    description: &str,
    reporting: Option<ReportingConfig>,
) -> Extend {
    scaled_measurement(name, cluster, unit, description, reporting, 100.0)
}

fn scaled_measurement(
    name: &str,
    cluster: &str,
    unit: &str,
    description: &str,
    reporting: Option<ReportingConfig>,
    scale: f64,
) -> Extend {
    numeric(
        AttributeArgs {
            reporting,
            ..AttributeArgs::new(
                name,
                cluster,
                "measuredValue",
                description,
                access::STATE_GET,
            )
        },
        NumericArgs {
            unit: Some(unit.into()),
            scale: Some(Scale::Factor(scale)),
            ..Default::default()
        },
    )
}

/// `m.temperature()`
pub fn temperature(reporting: Option<ReportingConfig>) -> Extend {
    measurement(
        "temperature",
        "msTemperatureMeasurement",
        "°C",
        "Measured temperature value",
        reporting,
    )
}

/// `m.humidity()`
pub fn humidity(reporting: Option<ReportingConfig>) -> Extend {
    measurement(
        "humidity",
        "msRelativeHumidity",
        "%",
        "Measured relative humidity",
        reporting,
    )
}

/// `m.pressure({reporting, fzConvert})`: hPa; `from_zigbee` replaces the numeric's converter
/// (herdsman `fzConvert`, e.g. Aqara's `lumi_pressure` preferring `scaledValue`).
pub fn pressure(
    reporting: Option<ReportingConfig>,
    from_zigbee: Option<crate::FromZigbee>,
) -> Extend {
    let mut ext = scaled_measurement(
        "pressure",
        "msPressureMeasurement",
        "hPa",
        "The measured atmospheric pressure",
        reporting,
        1.0,
    );
    if let Some(fz) = from_zigbee {
        ext.from_zigbee = vec![fz];
    }
    ext
}

/// Default reporting of `m.pressure()`: 10 s, 1 h, 5 hPa.
pub const PRESSURE_REPORTING: ReportingConfig = ReportingConfig {
    min: 10,
    max: 3600,
    change: Some(5.0),
};

/// Default reporting of `m.temperature()` / `m.humidity()`: 10 s, 1 h, 100.
pub const MEASUREMENT_REPORTING: ReportingConfig = ReportingConfig {
    min: 10,
    max: 3600,
    change: Some(100.0),
};

/// `m.illuminance(args)`
#[derive(Clone, Debug)]
pub struct IlluminanceArgs {
    pub reporting: Option<ReportingConfig>,
    pub access: i64,
    pub endpoint_names: Option<Vec<String>>,
    /// `scale` (`(v) => v` when the attribute is lux already); `None` is herdsman's `luxScale`
    pub scale: Option<Scale>,
}

/// herdsman `luxScale(value, "from")`: lux from the logarithmic `measuredValue`.
fn lux_scale(v: f64) -> f64 {
    if v == 0.0 {
        0.0
    } else {
        10f64.powf((v - 1.0) / 10000.0)
    }
}

/// `m.illuminance(args)`: a numeric of `measuredValue` in lux, plus `illuminance_raw` when the
/// device option is set.
pub fn illuminance(args: IlluminanceArgs) -> Extend {
    use std::sync::Arc;

    use serde_json::json;

    use crate::converters::fz;
    use crate::exposes::Expose;
    use crate::{Fields, Payload, REPORT};

    let mut ext = numeric(
        AttributeArgs {
            reporting: args.reporting,
            endpoint_names: args.endpoint_names,
            ..AttributeArgs::new(
                "illuminance",
                "msIlluminanceMeasurement",
                "measuredValue",
                "Measured illuminance. 0 = too low to be measured",
                args.access,
            )
        },
        NumericArgs {
            unit: Some("lx".into()),
            scale: Some(args.scale.unwrap_or(Scale::From(lux_scale))),
            ..Default::default()
        },
    );
    ext.from_zigbee.push(fz(
        "msIlluminanceMeasurement",
        REPORT,
        vec![
            Expose::binary("illuminance_raw", access::SET, json!(true), json!(false))
                .with_description("Expose the raw illuminance value."),
        ],
        Arc::new(|msg, meta| {
            if meta.options.get_bool("illuminance_raw") != Some(true) {
                return None;
            }
            Some(Payload::from_iter([(
                "illuminance_raw".to_string(),
                msg.data.get("measuredValue")?.clone(),
            )]))
        }),
    ));
    ext.dynamic_exposes.push(Arc::new(|_, options| {
        if options.get_bool("illuminance_raw") == Some(true) {
            vec![
                Expose::numeric("illuminance_raw", access::STATE)
                    .with_description("Raw measured illuminance"),
            ]
        } else {
            vec![]
        }
    }));
    ext
}
