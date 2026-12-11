// Stelpro thermostats (stelpro.ts)

// fzLocal.stelpro_thermostat: Eco mode (stelproSystemMode 5) is "auto"; running while the
// heating demand is 10 % or more
fn fz_thermostat() {
    #{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let result = fz::thermostat().convert(msg, meta);
           if result != () && msg.data.stelproSystemMode == 5 { result.system_mode = "auto"; }
           if result != () && msg.data.pIHeatingDemand != () { result.running_state = if msg.data.pIHeatingDemand >= 10 { "heat" } else { "idle" }; }
           result
       } }
}

fn tz_peak_demand_icon() {
    #{ key: ["peak_demand_icon"],
       convert_set: |key, value, meta| {
           let hours = js_number(value);
           let seconds = hours * 3600;
           if seconds < 0 || seconds > 65535 { throw "Peak demand duration must be between 0 and 18 hours"; }
           let state = #{};
           state[key] = hours;
           #{ actions: [zcl::write("hvacThermostat", "peakDemandIcon", "uint16", seconds)], state: state }
       } }
}

fn tz_outdoor_temperature_display() {
    #{ key: ["outdoor_temperature_display"],
       convert_set: |key, value, meta| {
           assert_number(value, key);
           if value < -32 || value > 119 { throw "Outdoor temperature must be between -32 and 119 degrees Celsius"; }
           #{ actions: [zcl::write("hvacThermostat", "stelproOutdoorTemp", "int16", value * 100)] }
       } }
}
