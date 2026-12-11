// OWON (owon.ts)

// fzLocal.PC321_metering: the three phase meter's manufacturer specific attributes
fn fz_pc321_metering() {
    #{ cluster: "seMetering", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let factor = 0.001;
           let d = msg.data;
           let payload = #{};
           for f in [["owonL1Energy", "energy_l1"], ["owonL2Energy", "energy_l2"], ["owonL3Energy", "energy_l3"],
                     ["owonL1ReactiveEnergy", "reactive_energy_l1"], ["owonL2ReactiveEnergy", "reactive_energy_l2"],
                     ["owonL3ReactiveEnergy", "reactive_energy_l3"],
                     ["owonL1PhaseCurrent", "current_l1"], ["owonL2PhaseCurrent", "current_l2"], ["owonL3PhaseCurrent", "current_l3"]] {
               if d[f[0]] != () { payload[f[1]] = d[f[0]] * factor; }
           }
           for f in [["owonL1PhasePower", "power_l1"], ["owonL2PhasePower", "power_l2"], ["owonL3PhasePower", "power_l3"],
                     ["owonL1PhaseReactivePower", "reactive_power_l1"], ["owonL2PhaseReactivePower", "reactive_power_l2"],
                     ["owonL3PhaseReactivePower", "reactive_power_l3"], ["owonFrequency", "frequency"]] {
               if d[f[0]] != () { payload[f[1]] = d[f[0]]; }
           }
           for f in [["owonL1PhaseVoltage", "voltage_l1"], ["owonL2PhaseVoltage", "voltage_l2"], ["owonL3PhaseVoltage", "voltage_l3"]] {
               if d[f[0]] != () { payload[f[1]] = d[f[0]] / 10.0; }
           }
           // summations of attributes herdsman doesn't parse well (#20719), JavaScript's || included
           if d.owonReactivePowerSum != () || d["8451"] != () {
               payload.power_reactive = if js_truthy(d.owonReactiveEnergySum) { d.owonReactiveEnergySum } else { d["8451"] };
           }
           if d.owonCurrentSum != () || d["12547"] != () {
               payload.current = if js_truthy(d.owonCurrentSum) { d.owonCurrentSum } else { js_number(d["12547"]) * factor };
           }
           if d.owonReactiveEnergySum != () || d["16643"] != () {
               let value = if js_truthy(d.owonReactiveEnergySum) { d.owonReactiveEnergySum } else { d["16643"] };
               payload.reactive_energy = js_number(value) * factor;
           }
           for f in [["owonL1PowerFactor", "power_factor_l1"], ["owonL2PowerFactor", "power_factor_l2"], ["owonL3PowerFactor", "power_factor_l3"]] {
               if d[f[0]] != () { payload[f[1]] = d[f[0]] / 100.0; }
           }
           payload
       } }
}
