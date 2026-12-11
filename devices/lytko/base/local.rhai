// Lytko thermostats (lytko.ts fzLocal / tzLocal thermostat): sensor type, target first and the
// setpoint dead band (manufacturer specific attributes 30464 / 30465)

const MANUFACTURER_CODE = 30583;
const SENSOR_TYPES = ["3.3", "5", "6.8", "10", "12", "14.8", "15", "20", "33", "47"];

fn fz_thermostat() {
    #{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let result = #{};
           if msg.data.minSetpointDeadBand != () {
               result[postfix_with_endpoint_name("min_setpoint_deadband", msg, meta)] = precision_round(msg.data.minSetpointDeadBand, 2) / 10.0;
           }
           if msg.data["30464"] != () {
               let i = to_number(msg.data["30464"], "30464");
               // getKey(model.endpoint(device), msg.endpoint.ID): the endpoint's name, "undefined" if none
               let ep = ();
               for name in meta.endpoints.keys() { if ep == () && meta.endpoints[name] == msg.endpoint { ep = name; } }
               ep = js_string(ep);
               if i >= 0 && i < global::SENSOR_TYPES.len() && i == math_round(i) { result[`sensor_type_${ep}`] = global::SENSOR_TYPES[i.to_int()]; }
           }
           if msg.data["30465"] != () {
               result[postfix_with_endpoint_name("target_temp_first", msg, meta)] = msg.data["30465"] == 1;
           }
           result
       } }
}

fn tz_thermostat() {
    #{ key: ["sensor_type", "target_temp_first", "min_setpoint_deadband"],
       convert_set: |key, value, meta| {
           let options = #{ manufacturer_code: global::MANUFACTURER_CODE };
           let action = switch key {
               "sensor_type" => zcl::write("hvacThermostat", 30464, "enum8", global::SENSOR_TYPES.index_of(value), options),
               "target_temp_first" => zcl::write("hvacThermostat", 30465, "bool", value, options),
               "min_setpoint_deadband" => zcl::write("hvacThermostat", "minSetpointDeadBand", "int8", math_round(to_number(value, key) * 10)),
           };
           let state = #{};
           state[key] = value;
           #{ actions: [action], state: state }
       },
       convert_get: |key, meta| switch key {
           "sensor_type" => [zcl::read("hvacThermostat", [30464], #{ manufacturer_code: global::MANUFACTURER_CODE })],
           "target_temp_first" => [zcl::read("hvacThermostat", [30465], #{ manufacturer_code: global::MANUFACTURER_CODE })],
           "min_setpoint_deadband" => [zcl::read("hvacThermostat", ["minSetpointDeadBand"])],
           _ => [],
       } }
}
