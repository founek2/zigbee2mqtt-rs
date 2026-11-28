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
    numeric(
        AttributeArgs {
            name: name.into(),
            cluster: cluster.into(),
            attribute: "measuredValue".into(),
            description: description.into(),
            access: access::STATE_GET,
            reporting,
            entity_category: None,
            label: None,
            manufacturer_code: None,
        },
        NumericArgs {
            unit: Some(unit.into()),
            scale: Some(100.0),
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

/// Default reporting of `m.temperature()` / `m.humidity()`: 10 s, 1 h, 100.
pub const MEASUREMENT_REPORTING: ReportingConfig = ReportingConfig {
    min: 10,
    max: 3600,
    change: 100,
};
