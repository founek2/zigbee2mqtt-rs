// Converters local to herdsman's src/devices/bituo_technik.ts (`bituo_fz`). Scripts use them with
// `import "local";` as `local::fz_electrical_measurement()`.

// bituo_fz.electrical_measurement: the power attributes (not powerFactor) multiplied by the cached
// acPowerDivisor (`|| 1`) before fz.electrical_measurement divides them by it
fn fz_electrical_measurement() {
    #{
        cluster: "haElectricalMeasurement",
        types: ["attributeReport", "readResponse"],
        convert: |msg, meta| {
            let divisor = cluster_attribute_value(msg, "haElectricalMeasurement", "acPowerDivisor");
            if divisor == () || divisor == 0 {
                divisor = 1;
            }
            for field in msg.data.keys() {
                let lower = field.to_lower();
                if lower.contains("power") && !lower.contains("powerfactor") {
                    msg.data[field] = msg.data[field] * divisor;
                }
            }
            fz::electrical_measurement().convert(msg, meta)
        }
    }
}

// bituo_fz: the total powers, postfixed with the endpoint name
fn fz_total_power() {
    #{ cluster: "haElectricalMeasurement", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let result = #{};
           for f in [["totalActivePower", "total_power"], ["totalReactivePower", "total_power_reactive"],
                     ["totalApparentPower", "total_power_apparent"]] {
               if msg.data[f[0]] != () { result[postfix_with_endpoint_name(f[1], msg, meta)] = msg.data[f[0]]; }
           }
           result
       } }
}

// bituo_fz: delivered and received energy per phase (tiers 1 to 3) times multiplier / divisor
// (`null` without both, which makes the values 0 as in JavaScript)
fn fz_energy_phases() {
    #{ cluster: "seMetering", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let multiplier = cluster_attribute_value(msg, "seMetering", "multiplier");
           let divisor = cluster_attribute_value(msg, "seMetering", "divisor");
           let factor = if js_truthy(multiplier) && js_truthy(divisor) { multiplier * 1.0 / divisor } else { 0.0 };
           let result = #{};
           for p in [["1", "a"], ["2", "b"], ["3", "c"]] {
               let delivered = msg.data[`currentTier${p[0]}SummDelivered`];
               if delivered != () { result[postfix_with_endpoint_name(`energy_phase_${p[1]}`, msg, meta)] = delivered * factor; }
               let received = msg.data[`currentTier${p[0]}SummReceived`];
               if received != () { result[postfix_with_endpoint_name(`produced_energy_phase_${p[1]}`, msg, meta)] = received * factor; }
           }
           result
       } }
}
