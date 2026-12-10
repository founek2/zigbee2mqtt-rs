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
