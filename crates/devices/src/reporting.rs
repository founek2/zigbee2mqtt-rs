//! herdsman-converters' `lib/reporting.ts`: the helpers that configure the reporting of one
//! attribute (`reporting.batteryVoltage(endpoint, overrides)`), and the reads of the
//! electrical measurement and metering multipliers / divisors. Scripts call them as
//! `reporting::battery_voltage(#{ endpoint: 1 })` (`script/modules/reporting.rs`).

use serde_json::Value as Json;

use crate::{Action, ReportingItem, ZclAction};

/// One helper: `payload(attribute, min, max, change, overrides)` and
/// `endpoint.configureReporting(cluster, p)`, followed by `endpoint.read(cluster, [attribute])`
/// for the battery helpers.
#[derive(Debug)]
pub(crate) struct Helper {
    /// herdsman's name (`batteryVoltage`), which the table is checked by.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "read by the tests and rhaiport's, greps to reporting.ts"
        )
    )]
    pub(crate) name: &'static str,
    /// The script's name (`battery_voltage`).
    pub(crate) rhai: &'static str,
    cluster: &'static str,
    attribute: &'static str,
    min: u16,
    max: u16,
    /// The reportable change; `None` is herdsman's `null`.
    change: Option<u32>,
    /// The attribute is read after the reporting is configured.
    read: bool,
}

/// What `overrides` replaces of a helper's payload (`overrides.min !== undefined`, ..); a
/// change of `Json::Null` is herdsman's `{change: null}`.
#[derive(Debug, Default)]
pub(crate) struct Overrides {
    pub(crate) min: Option<u16>,
    pub(crate) max: Option<u16>,
    pub(crate) change: Option<Json>,
}

impl Helper {
    /// The helper's requests to `endpoint` (`None`: the device's first endpoint).
    pub(crate) fn actions(&self, endpoint: Option<u8>, overrides: Overrides) -> Vec<Action> {
        let item = ReportingItem {
            attribute: self.attribute.into(),
            min: overrides.min.unwrap_or(self.min),
            max: overrides.max.unwrap_or(self.max),
            change: overrides
                .change
                .unwrap_or_else(|| self.change.map_or(Json::Null, Json::from)),
            data_type: None,
        };
        let mut actions = vec![Action::Zcl(ZclAction::ConfigureReporting {
            endpoint,
            cluster: self.cluster.into(),
            items: vec![item],
            manufacturer_code: None,
        })];
        if self.read {
            actions.push(Action::Zcl(
                ZclAction::read(self.cluster, [self.attribute]).endpoint(endpoint),
            ));
        }
        actions
    }
}

/// `readEletricalMeasurementMultiplierDivisors(endpoint, readFrequencyAttrs)`: three chunks,
/// "some devices fail to respond when reading too much attributes at once"; the frequency's
/// only when `frequency`.
pub(crate) fn read_electrical_divisors(endpoint: Option<u8>, frequency: bool) -> Vec<Action> {
    let mut chunks = vec![
        &[
            "acVoltageMultiplier",
            "acVoltageDivisor",
            "acCurrentMultiplier",
        ][..],
        &["acCurrentDivisor", "acPowerMultiplier", "acPowerDivisor"],
    ];
    if frequency {
        chunks.push(&["acFrequencyDivisor", "acFrequencyMultiplier"]);
    }
    chunks
        .into_iter()
        .map(|attrs| {
            Action::Zcl(
                ZclAction::read("haElectricalMeasurement", attrs.iter().copied())
                    .endpoint(endpoint),
            )
        })
        .collect()
}

/// `readMeteringMultiplierDivisor(endpoint)`.
pub(crate) fn read_metering_divisor(endpoint: Option<u8>) -> Action {
    Action::Zcl(ZclAction::read("seMetering", ["multiplier", "divisor"]).endpoint(endpoint))
}

const HOUR: u16 = 3600;
const MAX: u16 = 65000;

#[expect(
    clippy::too_many_arguments,
    reason = "one table line per helper, in reporting.ts's order of the payload's arguments"
)]
const fn helper(
    name: &'static str,
    rhai: &'static str,
    cluster: &'static str,
    attribute: &'static str,
    min: u16,
    max: u16,
    change: Option<u32>,
    read: bool,
) -> Helper {
    Helper {
        name,
        rhai,
        cluster,
        attribute,
        min,
        max,
        change,
        read,
    }
}

const READ: bool = true;
const NO_READ: bool = false;

/// The helpers, in reporting.ts's order. rhaiport's tests compare the table with reporting.js.
#[rustfmt::skip]
pub(crate) const HELPERS: &[Helper] = &[
    helper("currentPositionLiftPercentage", "current_position_lift_percentage", "closuresWindowCovering", "currentPositionLiftPercentage", 1, MAX, Some(1), NO_READ),
    helper("currentPositionTiltPercentage", "current_position_tilt_percentage", "closuresWindowCovering", "currentPositionTiltPercentage", 1, MAX, Some(1), NO_READ),
    helper("batteryPercentageRemaining", "battery_percentage_remaining", "genPowerCfg", "batteryPercentageRemaining", HOUR, MAX, Some(0), READ),
    helper("batteryVoltage", "battery_voltage", "genPowerCfg", "batteryVoltage", HOUR, MAX, Some(0), READ),
    helper("batteryAlarmState", "battery_alarm_state", "genPowerCfg", "batteryAlarmState", HOUR, MAX, Some(0), READ),
    helper("onOff", "on_off", "genOnOff", "onOff", 0, HOUR, Some(0), NO_READ),
    helper("onTime", "on_time", "genOnOff", "onTime", 0, HOUR, Some(40), NO_READ),
    helper("lockState", "lock_state", "closuresDoorLock", "lockState", 0, HOUR, Some(0), NO_READ),
    helper("doorState", "door_state", "closuresDoorLock", "doorState", 0, HOUR, Some(0), NO_READ),
    helper("brightness", "brightness", "genLevelCtrl", "currentLevel", 1, HOUR, Some(1), NO_READ),
    helper("colorTemperature", "color_temperature", "lightingColorCtrl", "colorTemperature", 0, HOUR, Some(1), NO_READ),
    helper("occupancy", "occupancy", "msOccupancySensing", "occupancy", 0, HOUR, Some(0), NO_READ),
    helper("temperature", "temperature", "msTemperatureMeasurement", "measuredValue", 10, HOUR, Some(100), NO_READ),
    helper("co2", "co2", "msCO2", "measuredValue", 10, HOUR, Some(1), NO_READ),
    helper("deviceTemperature", "device_temperature", "genDeviceTempCfg", "currentTemperature", 300, HOUR, Some(1), NO_READ),
    helper("pressure", "pressure", "msPressureMeasurement", "measuredValue", 10, HOUR, Some(5), NO_READ),
    helper("pressureExtended", "pressure_extended", "msPressureMeasurement", "scaledValue", 10, HOUR, Some(5), NO_READ),
    helper("illuminance", "illuminance", "msIlluminanceMeasurement", "measuredValue", 10, HOUR, Some(5), NO_READ),
    helper("instantaneousDemand", "instantaneous_demand", "seMetering", "instantaneousDemand", 5, HOUR, Some(1), NO_READ),
    helper("currentSummDelivered", "current_summ_delivered", "seMetering", "currentSummDelivered", 5, HOUR, Some(257), NO_READ),
    helper("currentSummReceived", "current_summ_received", "seMetering", "currentSummReceived", 5, HOUR, Some(257), NO_READ),
    helper("thermostatSystemMode", "thermostat_system_mode", "hvacThermostat", "systemMode", 10, HOUR, None, NO_READ),
    helper("humidity", "humidity", "msRelativeHumidity", "measuredValue", 10, HOUR, Some(100), NO_READ),
    helper("thermostatKeypadLockMode", "thermostat_keypad_lock_mode", "hvacUserInterfaceCfg", "keypadLockout", 10, HOUR, None, NO_READ),
    helper("thermostatTemperature", "thermostat_temperature", "hvacThermostat", "localTemp", 0, HOUR, Some(10), NO_READ),
    helper("thermostatTemperatureCalibration", "thermostat_temperature_calibration", "hvacThermostat", "localTemperatureCalibration", 0, HOUR, Some(0), NO_READ),
    helper("thermostatOccupiedHeatingSetpoint", "thermostat_occupied_heating_setpoint", "hvacThermostat", "occupiedHeatingSetpoint", 0, HOUR, Some(10), NO_READ),
    helper("thermostatUnoccupiedHeatingSetpoint", "thermostat_unoccupied_heating_setpoint", "hvacThermostat", "unoccupiedHeatingSetpoint", 0, HOUR, Some(10), NO_READ),
    helper("thermostatOccupiedCoolingSetpoint", "thermostat_occupied_cooling_setpoint", "hvacThermostat", "occupiedCoolingSetpoint", 0, HOUR, Some(10), NO_READ),
    helper("thermostatUnoccupiedCoolingSetpoint", "thermostat_unoccupied_cooling_setpoint", "hvacThermostat", "unoccupiedCoolingSetpoint", 0, HOUR, Some(10), NO_READ),
    helper("thermostatPIHeatingDemand", "thermostat_pi_heating_demand", "hvacThermostat", "pIHeatingDemand", 0, HOUR, Some(10), NO_READ),
    helper("thermostatPICoolingDemand", "thermostat_pi_cooling_demand", "hvacThermostat", "pICoolingDemand", 0, HOUR, Some(10), NO_READ),
    helper("thermostatRunningState", "thermostat_running_state", "hvacThermostat", "runningState", 0, HOUR, Some(0), NO_READ),
    helper("thermostatRunningMode", "thermostat_running_mode", "hvacThermostat", "runningMode", 10, HOUR, None, NO_READ),
    helper("thermostatOccupancy", "thermostat_occupancy", "hvacThermostat", "occupancy", 0, HOUR, Some(0), NO_READ),
    helper("thermostatSetpointChangeSource", "thermostat_setpoint_change_source", "hvacThermostat", "setpointChangeSource", 10, HOUR, None, NO_READ),
    helper("thermostatTemperatureSetpointHold", "thermostat_temperature_setpoint_hold", "hvacThermostat", "tempSetpointHold", 0, HOUR, Some(0), NO_READ),
    helper("thermostatTemperatureSetpointHoldDuration", "thermostat_temperature_setpoint_hold_duration", "hvacThermostat", "tempSetpointHoldDuration", 0, HOUR, Some(10), NO_READ),
    helper("thermostatAcLouverPosition", "thermostat_ac_louver_position", "hvacThermostat", "acLouverPosition", 0, HOUR, None, NO_READ),
    helper("presentValue", "present_value", "genBinaryInput", "presentValue", 10, 60, Some(1), NO_READ),
    helper("activePower", "active_power", "haElectricalMeasurement", "activePower", 5, HOUR, Some(1), NO_READ),
    helper("reactivePower", "reactive_power", "haElectricalMeasurement", "reactivePower", 5, HOUR, Some(1), NO_READ),
    helper("apparentPower", "apparent_power", "haElectricalMeasurement", "apparentPower", 5, HOUR, Some(1), NO_READ),
    helper("rmsCurrent", "rms_current", "haElectricalMeasurement", "rmsCurrent", 5, HOUR, Some(1), NO_READ),
    helper("rmsVoltage", "rms_voltage", "haElectricalMeasurement", "rmsVoltage", 5, HOUR, Some(1), NO_READ),
    helper("powerFactor", "power_factor", "haElectricalMeasurement", "powerFactor", 0, MAX, Some(1), NO_READ),
    helper("fanMode", "fan_mode", "hvacFanCtrl", "fanMode", 0, HOUR, Some(0), NO_READ),
    helper("soil_moisture", "soil_moisture", "msSoilMoisture", "measuredValue", 10, HOUR, Some(100), NO_READ),
    helper("acFrequency", "ac_frequency", "haElectricalMeasurement", "acFrequency", 5, 300, Some(10), NO_READ),
];

/// The helper herdsman names `name`.
#[cfg(test)]
pub(crate) fn by_name(name: &str) -> Option<&'static Helper> {
    HELPERS.iter().find(|h| h.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_script_names_are_the_snake_case_of_herdsman_s() {
        for h in HELPERS {
            // `PIHeating` is `pi_heating`: a capital starts a word after a small letter, or
            // before one
            let c: Vec<char> = h.name.chars().collect();
            let mut snake = String::new();
            for (i, &ch) in c.iter().enumerate() {
                let next_lower = c.get(i + 1).is_some_and(char::is_ascii_lowercase);
                let after = i > 0 && (c[i - 1].is_ascii_lowercase() || next_lower);
                if ch.is_ascii_uppercase() && after {
                    snake.push('_');
                }
                snake.push(ch.to_ascii_lowercase());
            }
            assert_eq!(snake, h.rhai, "{}", h.name);
        }
    }

    #[test]
    fn every_helper_names_an_attribute_of_the_cluster_table() {
        let table = protocol::zcl::Clusters::new(&[]);
        for h in HELPERS {
            let cluster = table.resolve_cluster(h.cluster).expect(h.cluster);
            let (_, data_type, _) = table
                .resolve_attribute(cluster, h.attribute)
                .expect(h.attribute);
            assert!(data_type.is_some(), "{}.{}", h.cluster, h.attribute);
        }
    }

    #[test]
    fn a_battery_helper_reads_after_configuring_and_overrides_replace_its_values() {
        let h = by_name("batteryVoltage").expect("in the table");
        let overrides = Overrides {
            max: Some(14400),
            change: Some(Json::Null),
            ..Overrides::default()
        };
        let actions = h.actions(Some(2), overrides);
        let Action::Zcl(ZclAction::ConfigureReporting {
            endpoint, items, ..
        }) = &actions[0]
        else {
            panic!("{actions:?}");
        };
        assert_eq!(*endpoint, Some(2));
        assert_eq!((items[0].min, items[0].max), (3600, 14400));
        assert_eq!(items[0].change, Json::Null);
        assert_eq!(actions.len(), 2);
    }
}
