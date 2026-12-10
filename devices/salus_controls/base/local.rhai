// Converters local to herdsman's src/devices/salus_controls.ts (`fzLocal`). Scripts use them with
// `import "local";` as `local::fz_sp600_power()`.

// fzLocal.SP600_power: devices with date code 20160120 report power in W and energy in Wh without
// a ZCL divisor / multiplier; the others use fz.metering
fn fz_sp600_power() {
    #{
        cluster: "seMetering",
        types: ["attributeReport", "readResponse"],
        convert: |msg, meta| {
            if meta.device.date_code == "20160120" {
                let result = #{};
                if "instantaneousDemand" in msg.data {
                    result.power = msg.data.instantaneousDemand;
                }
                if "currentSummDelivered" in msg.data {
                    result.energy = msg.data.currentSummDelivered / 1000.0;
                }
                return result;
            }
            fz::metering().convert(msg, meta)
        }
    }
}
