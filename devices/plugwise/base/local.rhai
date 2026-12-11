// Plugwise radiator valves (plugwise.ts), manufacturer specific attributes of hvacThermostat

const MANUFACTURER_CODE = 4466;

fn is_number(v) { type_of(v) == "i64" || type_of(v) == "f64" }

// fzLocal.plugwise_thermostat: fz.thermostat, plus the valve's own attributes
fn fz_thermostat() {
    #{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let result = fz::thermostat().convert(msg, meta);
           if result == () { result = #{}; }
           let d = msg.data;
           // reported between 0 and 100 already
           if is_number(d.pIHeatingDemand) { result.pi_heating_demand = precision_round(d.pIHeatingDemand, 0); }
           if is_number(d.plugwiseCurrentHeatingSetpoint) { result.current_heating_setpoint = precision_round(d.plugwiseCurrentHeatingSetpoint, 2) / 100.0; }
           if is_number(d.plugwiseTDiff) { result.plugwise_t_diff = d.plugwiseTDiff; }
           if is_number(d["16386"]) { result.error_status = d["16386"]; }
           if is_number(d.plugwiseValvePosition) { result.valve_position = d.plugwiseValvePosition; }
           result
       } }
}

fn tz_valve_position() {
    #{ key: ["plugwise_valve_position", "valve_position"],
       convert_set: |key, value, meta| {
           let options = #{ manufacturer_code: global::MANUFACTURER_CODE };
           // the valve doesn't send the new value back: read it
           #{ actions: [zcl::write("hvacThermostat", "plugwiseValvePosition", "uint8", value, options),
                        zcl::read("hvacThermostat", ["plugwiseValvePosition"], options)] }
       },
       convert_get: |key, meta| [zcl::read("hvacThermostat", ["plugwiseValvePosition"], #{ manufacturer_code: global::MANUFACTURER_CODE })] }
}

// a write of a lookup's number (utils.getKey with the value as fallback)
fn tz_setting(keys, attribute, data_type, lookup) {
    #{ key: keys,
       convert_set: |key, value, meta| {
           let v = value;
           for pair in lookup { if pair[0] == value { v = pair[1]; } }
           #{ actions: [zcl::write("hvacThermostat", attribute, data_type, v, #{ manufacturer_code: global::MANUFACTURER_CODE })] }
       },
       convert_get: |key, meta| [zcl::read("hvacThermostat", [attribute], #{ manufacturer_code: global::MANUFACTURER_CODE })] }
}

fn tz_push_force() {
    tz_setting(["plugwise_push_force", "force"], "plugwisePushForce", "uint32",
               [["standard", 0], ["high", 393216], ["very_high", 458752]])
}

fn tz_radio_strength() {
    tz_setting(["plugwise_radio_strength", "radio_strength"], "plugwiseRadioStrength", "bool", [["normal", 0], ["high", 1]])
}
