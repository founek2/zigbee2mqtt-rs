//! The extenders of `generateDefinition` (`INPUT_EXTENDERS` / `OUTPUT_EXTENDERS`) and the
//! numeric presets they use.

use serde_json::{Value as Json, json};

use super::Gen;

/// `INPUT_EXTENDERS` (order and clusters as in herdsman)
pub(super) const INPUT: &[(&[&str], Gen)] = &[
    (&["msTemperatureMeasurement"], Gen::Numeric("temperature")),
    (&["msPressureMeasurement"], Gen::Numeric("pressure")),
    (&["msRelativeHumidity"], Gen::Numeric("humidity")),
    (&["msCO2"], Gen::Numeric("co2")),
    (&["genPowerCfg"], Gen::Battery),
    (
        &["genOnOff", "genLevelCtrl", "lightingColorCtrl"],
        Gen::OnOffLight,
    ),
    (&["seMetering", "haElectricalMeasurement"], Gen::Meter),
    (&["closuresDoorLock"], Gen::Unsupported("lock")),
    (&["msIlluminanceMeasurement"], Gen::Illuminance),
    (&["msOccupancySensing"], Gen::Occupancy),
    (&["ssIasZone"], Gen::IasZone),
    (&["ssIasWd"], Gen::Unsupported("iasWarning")),
    (&["genDeviceTempCfg"], Gen::Numeric("deviceTemperature")),
    (&["pm25Measurement"], Gen::Numeric("pm25")),
    (&["msFlowMeasurement"], Gen::Numeric("flow")),
    (&["msSoilMoisture"], Gen::Numeric("soilMoisture")),
    (&["closuresWindowCovering"], Gen::Covering),
    (
        &["genBinaryInput"],
        Gen::Unsupported("binary (genBinaryInput)"),
    ),
    (
        &["genBinaryOutput"],
        Gen::Unsupported("binary (genBinaryOutput)"),
    ),
    (
        &["genAnalogInput"],
        Gen::Unsupported("numeric (genAnalogInput)"),
    ),
    (
        &["genAnalogOutput"],
        Gen::Unsupported("numeric (genAnalogOutput)"),
    ),
    (&["hvacThermostat"], Gen::Unsupported("thermostat")),
    (&["hvacFanCtrl"], Gen::Unsupported("fanControl")),
    (&["hvacUserInterfaceCfg"], Gen::Unsupported("thermostatUi")),
    (&["genIdentify"], Gen::Identify),
    (&["lightingBallastCfg"], Gen::Unsupported("lightingBallast")),
];

/// `OUTPUT_EXTENDERS`
pub(super) const OUTPUT: &[(&[&str], Gen)] = &[
    (&["genOnOff"], Gen::CommandsOnOff),
    (&["genLevelCtrl"], Gen::CommandsLevel),
    (&["lightingColorCtrl"], Gen::CommandsColor),
    (&["closuresWindowCovering"], Gen::CommandsCovering),
];

/// The modern extend presets that are `numeric({...})`: `(name, Rhai function for the first
/// endpoint, numeric arguments)`.
pub(super) fn numeric_preset(name: &str) -> (Option<&'static str>, Json) {
    let reporting = |change: f64| json!({"min": "10_SECONDS", "max": "1_HOUR", "change": change});
    match name {
        "temperature" => (
            Some("temperature"),
            json!({"name": "temperature", "cluster": "msTemperatureMeasurement",
                   "attribute": "measuredValue", "reporting": reporting(100.0),
                   "description": "Measured temperature value", "unit": "°C", "scale": 100,
                   "access": "STATE_GET"}),
        ),
        "pressure" => (
            Some("pressure"),
            json!({"name": "pressure", "cluster": "msPressureMeasurement",
                   "attribute": "measuredValue", "reporting": reporting(5.0),
                   "description": "The measured atmospheric pressure", "unit": "hPa",
                   "scale": 1, "access": "STATE_GET"}),
        ),
        "humidity" => (
            Some("humidity"),
            json!({"name": "humidity", "cluster": "msRelativeHumidity",
                   "attribute": "measuredValue", "reporting": reporting(100.0),
                   "description": "Measured relative humidity", "unit": "%", "scale": 100,
                   "access": "STATE_GET"}),
        ),
        "co2" => (
            None,
            json!({"name": "co2", "cluster": "msCO2", "label": "CO2",
                   "attribute": "measuredValue", "reporting": reporting(0.00005),
                   "description": "Measured value", "unit": "ppm", "scale": 0.000001,
                   "access": "STATE_GET"}),
        ),
        "deviceTemperature" => (
            None,
            json!({"name": "device_temperature", "cluster": "genDeviceTempCfg",
                   "attribute": "currentTemperature", "reporting": false,
                   "description": "Temperature of the device", "unit": "°C",
                   "access": "STATE_GET", "entity_category": "diagnostic"}),
        ),
        "pm25" => (
            None,
            json!({"name": "pm25", "cluster": "pm25Measurement", "attribute": "measuredValue",
                   "reporting": reporting(1.0),
                   "description": "Measured PM2.5 (particulate matter) concentration",
                   "unit": "µg/m³", "access": "STATE_GET"}),
        ),
        "flow" => (
            None,
            json!({"name": "flow", "cluster": "msFlowMeasurement", "attribute": "measuredValue",
                   "reporting": reporting(10.0), "description": "Measured water flow",
                   "unit": "m³/h", "scale": 10, "access": "STATE_GET"}),
        ),
        _ => (
            None,
            json!({"name": "soil_moisture", "cluster": "msSoilMoisture",
                   "attribute": "measuredValue", "reporting": reporting(100.0),
                   "description": "Measured soil moisture value", "unit": "%", "scale": 100,
                   "access": "STATE_GET"}),
        ),
    }
}

pub(super) const COLOR_ACTIONS: [&str; 19] = [
    "color_temperature_move_stop",
    "color_temperature_move_up",
    "color_temperature_move_down",
    "color_temperature_step_up",
    "color_temperature_step_down",
    "enhanced_move_to_hue_and_saturation",
    "move_to_hue_and_saturation",
    "color_hue_step_up",
    "color_hue_step_down",
    "color_saturation_step_up",
    "color_saturation_step_down",
    "color_loop_set",
    "color_temperature_move",
    "color_move",
    "hue_move",
    "hue_stop",
    "move_to_saturation",
    "move_to_hue",
    "stop_move_step",
];
