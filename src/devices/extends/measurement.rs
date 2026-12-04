//! `m.temperature()` / `m.humidity()`

use crate::devices::Extend;
use crate::devices::exposes::access;
use crate::devices::extends::{AttributeArgs, NumericArgs, ReportingConfig, numeric};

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
            name: name.into(),
            cluster: cluster.into(),
            attribute: "measuredValue".into(),
            data_type: None,
            description: description.into(),
            access: access::STATE_GET,
            reporting,
            entity_category: None,
            label: None,
            manufacturer_code: None,
            disable_default_response: false,
            endpoint_names: None,
            homeassistant: None,
        },
        NumericArgs {
            unit: Some(unit.into()),
            scale: Some(scale),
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
    from_zigbee: Option<crate::devices::FromZigbee>,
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
    change: 5.0,
};

/// Default reporting of `m.temperature()` / `m.humidity()`: 10 s, 1 h, 100.
pub const MEASUREMENT_REPORTING: ReportingConfig = ReportingConfig {
    min: 10,
    max: 3600,
    change: 100.0,
};

/// `m.illuminance({reporting, access})`: lux from the logarithmic `measuredValue` (herdsman `luxScale`),
/// plus `illuminance_raw` when the device option is set.
pub fn illuminance(reporting: Option<ReportingConfig>, access: i64) -> Extend {
    use std::sync::Arc;

    use serde_json::{Value as Json, json};

    use crate::devices::converters::fz;
    use crate::devices::exposes::Expose;
    use crate::devices::{Payload, REPORT, number_json};

    let mut ext = numeric(
        AttributeArgs {
            name: "illuminance".into(),
            cluster: "msIlluminanceMeasurement".into(),
            attribute: "measuredValue".into(),
            data_type: None,
            description: "Measured illuminance. 0 = too low to be measured".into(),
            access,
            reporting,
            entity_category: None,
            label: None,
            manufacturer_code: None,
            disable_default_response: false,
            endpoint_names: None,
            homeassistant: None,
        },
        NumericArgs {
            unit: Some("lx".into()),
            ..Default::default()
        },
    );
    ext.from_zigbee = vec![
        fz(
            "msIlluminanceMeasurement",
            REPORT,
            vec![],
            Arc::new(|msg, _| {
                let v = msg.data.get("measuredValue")?.as_f64()?;
                let lux = if v == 0.0 {
                    0.0
                } else {
                    10f64.powf((v - 1.0) / 10000.0)
                };
                Some(Payload::from_iter([(
                    "illuminance".to_string(),
                    number_json(lux),
                )]))
            }),
        ),
        fz(
            "msIlluminanceMeasurement",
            REPORT,
            vec![
                Expose::binary("illuminance_raw", access::SET, json!(true), json!(false))
                    .with_description("Expose the raw illuminance value."),
            ],
            Arc::new(|msg, meta| {
                if meta.options.get("illuminance_raw").and_then(Json::as_bool) != Some(true) {
                    return None;
                }
                Some(Payload::from_iter([(
                    "illuminance_raw".to_string(),
                    msg.data.get("measuredValue")?.clone(),
                )]))
            }),
        ),
    ];
    ext.dynamic_exposes.push(Arc::new(|_, options| {
        if options.get("illuminance_raw").and_then(Json::as_bool) == Some(true) {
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
