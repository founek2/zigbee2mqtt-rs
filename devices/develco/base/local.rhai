// Converters local to herdsman's src/devices/develco.ts (`develco.fz.*_emizb132` of lib/develco.ts
// used by one definition). Scripts use them with `import "local";` as
// `local::fz_metering_emizb132()`.

// develco.fz.metering_emizb132: energy and produced energy with the fixed factor 1 / 1000; a
// currentSummDelivered of 0 or 0xffffffffffff drops the message
fn fz_metering_emizb132() {
    #{
        cluster: "seMetering",
        types: ["attributeReport", "readResponse"],
        convert: |msg, meta| {
            if already_processed(msg, meta) {
                return ();
            }
            let factor = 1.0 / 1000.0;
            let payload = #{};
            if "currentSummDelivered" in msg.data {
                let value = msg.data.currentSummDelivered;
                if value == 0 || value == 0xffffffffffff {
                    return ();
                }
                payload[postfix_with_endpoint_name("energy", msg, meta)] = value * factor;
            }
            if "currentSummReceived" in msg.data {
                let value = msg.data.currentSummReceived;
                payload[postfix_with_endpoint_name("produced_energy", msg, meta)] = value * factor;
            }
            payload
        }
    }
}

// develco.fz.electrical_measurement_emizb132: fz.electrical_measurement with the currents scaled
// by the cached acCurrentDivisor over the divisor of the `interface_mode` state
fn fz_electrical_measurement_emizb132() {
    #{
        cluster: "haElectricalMeasurement",
        types: ["attributeReport", "readResponse"],
        convert: |msg, meta| {
            let result = fz::electrical_measurement().convert(msg, meta);
            if type_of(result) != "map" {
                return result;
            }
            // `interfaceModeLookup[meta.state?.interface_mode || "norwegian_han"]?.acCurrentDivisor || 10`
            let divisors = #{ norwegian_han: 10, norwegian_han_extra_load: 10, aidon_meter: 10,
                              kaifa_and_kamstrup: 1000 };
            let mode = meta.state.interface_mode;
            let divisor = if type_of(mode) == "string" { divisors[mode] ?? 10 } else { 10 };
            let cluster_divisor = cluster_attribute_value(msg, "haElectricalMeasurement", "acCurrentDivisor");
            for key in ["current", "current_phase_b", "current_phase_c"] {
                if key in result {
                    // NaN (published as null) without a cached divisor
                    result[key] = if cluster_divisor == () { () } else { result[key] * cluster_divisor / divisor.to_float() };
                }
            }
            result
        }
    }
}
