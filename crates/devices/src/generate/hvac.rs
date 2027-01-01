//! `extenderThermostat`, `extenderFanControl`, `extenderThermostatUi`.

use serde_json::json;

use super::{Endpoint, Generated, Inputs, call};

/// The `hvacThermostat` properties a thermostat on one endpoint of several keeps unsuffixed
const THERMOSTAT_SKIP: [&str; 8] = [
    "local_temperature",
    "occupied_heating_setpoint",
    "occupied_cooling_setpoint",
    "system_mode",
    "running_state",
    "keypad_lockout",
    "temperature_display_mode",
    "programming_operation_mode",
];

/// `endpoint_names: [ID]` unless the extender has only the first endpoint
fn endpoint_names(d: &Inputs, eps: &[&Endpoint], ep: &Endpoint) -> serde_json::Value {
    if d.only_first(eps) {
        json!({})
    } else {
        json!({"endpoint_names": [ep.ep_id.to_string()]})
    }
}

/// A thermostat per endpoint, by its `ctrlSeqeOfOper` (the one kept in the device's meta, else
/// the attribute, else heating only).
pub(super) fn thermostat(d: &Inputs, eps: &[&Endpoint]) -> Vec<Generated> {
    let mut generated: Vec<Generated> = eps
        .iter()
        .map(|ep| {
            let sequence = (ep.stored_ctrl_seqe_of_oper)
                .or_else(|| ep.attribute("hvacThermostat", "ctrlSeqeOfOper")?.as_f64())
                .unwrap_or(2.0);
            let cooling_only = sequence == 0.0 || sequence == 1.0;
            let heating_and_cooling = sequence == 4.0 || sequence == 5.0;
            let range = json!({"min": 7, "max": 30, "step": 0.5});
            let (setpoints, modes, states) = if cooling_only {
                (
                    json!([["occupiedCoolingSetpoint", range]]),
                    json!(["off", "cool"]),
                    json!(["idle", "cool"]),
                )
            } else if heating_and_cooling {
                (
                    json!([
                        ["occupiedHeatingSetpoint", range],
                        ["occupiedCoolingSetpoint", range]
                    ]),
                    json!(["off", "heat", "cool", "auto"]),
                    json!(["idle", "heat", "cool"]),
                )
            } else {
                (
                    json!([["occupiedHeatingSetpoint", range]]),
                    json!(["off", "heat"]),
                    json!(["idle", "heat"]),
                )
            };
            let mut args = json!({
                "local_temperature": {},
                "running_state": {"values": states},
                "setpoints": {"values": setpoints},
                "system_mode": {"values": modes},
            });
            if !d.only_first(eps) {
                args["endpoint"] = json!(ep.ep_id.to_string());
            }
            if ep.supports("hvacFanCtrl") {
                args["fan_mode"] = json!(["off", "low", "medium", "high", "auto"]);
            }
            Generated::new(call("thermostat", &args))
        })
        .collect();
    // a thermostat on one endpoint of several: its properties without the endpoint suffix
    if let [only] = generated.as_mut_slice()
        && eps.len() == 1
        && d.without_green_power().count() > 1
    {
        only.skip = THERMOSTAT_SKIP.map(String::from).to_vec();
    }
    generated
}

/// A fan per endpoint that has no thermostat (whose `fan_mode` covers it).
pub(super) fn fan_control(d: &Inputs, eps: &[&Endpoint]) -> Vec<Generated> {
    eps.iter()
        .filter(|ep| !ep.supports("hvacThermostat"))
        .map(|ep| Generated::new(call("fan_control", &endpoint_names(d, eps, ep))))
        .collect()
}

pub(super) fn thermostat_ui(d: &Inputs, eps: &[&Endpoint]) -> Vec<Generated> {
    eps.iter()
        .map(|ep| Generated::new(call("thermostat_ui", &endpoint_names(d, eps, ep))))
        .collect()
}
