// Tuya SDM01 — Smart energy monitor for 3P+N system
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "SDM01").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_ugekduaj" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ugekduaj" },
    ],
    model: "SDM01",
    vendor: "Tuya",
    description: "Smart energy monitor for 3P+N system",

    exposes: [
        e::numeric("voltage_a", access::STATE).with_unit("V").with_description("Measured electrical potential value (phase A)"),
        e::numeric("voltage_b", access::STATE).with_unit("V").with_description("Measured electrical potential value (phase B)"),
        e::numeric("voltage_c", access::STATE).with_unit("V").with_description("Measured electrical potential value (phase C)"),
        e::numeric("power_a", access::STATE).with_unit("W").with_description("Instantaneous measured power (phase A)"),
        e::numeric("power_b", access::STATE).with_unit("W").with_description("Instantaneous measured power (phase B)"),
        e::numeric("power_c", access::STATE).with_unit("W").with_description("Instantaneous measured power (phase C)"),
        e::numeric("current_a", access::STATE).with_unit("A").with_description("Instantaneous measured electrical current (phase A)"),
        e::numeric("current_b", access::STATE).with_unit("A").with_description("Instantaneous measured electrical current (phase B)"),
        e::numeric("current_c", access::STATE).with_unit("A").with_description("Instantaneous measured electrical current (phase C)"),
        e::energy().with_description("Total forward active energy"),
        e::produced_energy().with_description("Total reverse active energy"),
        e::numeric("power_factor", access::STATE).with_unit("%").with_description("Total power factor"),
        e::power().with_description("Total active power"),
        e::ac_frequency(),
        e::numeric("data_report_duration", access::SET).with_value_min(5).with_value_max(3600),
        e::numeric("energy_a", access::STATE).with_unit("kWh").with_description("Sum of consumed energy (phase A)"),
        e::numeric("energy_b", access::STATE).with_unit("kWh").with_description("Sum of consumed energy (phase B)"),
        e::numeric("energy_c", access::STATE).with_unit("kWh").with_description("Sum of consumed energy (phase C)"),
        e::numeric("energy_produced_a", access::STATE).with_unit("kWh").with_description("Sum of produced energy (phase A)"),
        e::numeric("energy_produced_b", access::STATE).with_unit("kWh").with_description("Sum of produced energy (phase B)"),
        e::numeric("energy_produced_c", access::STATE).with_unit("kWh").with_description("Sum of produced energy (phase C)"),
        e::numeric("power_factor_a", access::STATE).with_unit("%").with_description("Instantaneous measured power factor (phase A)"),
        e::numeric("power_factor_b", access::STATE).with_unit("%").with_description("Instantaneous measured power factor (phase B)"),
        e::numeric("power_factor_c", access::STATE).with_unit("%").with_description("Instantaneous measured power factor (phase C)"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "energy", "divideBy100"],
            [2, "produced_energy", "divideBy100"],
            [15, "power_factor", "raw"],
            [18, "data_report_duration", #{ to: |v, meta| {
                let n = max(5.0, min(3600.0, math_round(v))) * 2.0;
                let n = n.to_int();
                // the device reports twice per period: the period is doubled
                [0x01, 0x01, 0x00, 0x3c, 0x02, 0x00, 0x00, 0x0a, 0x03, 0x01, 0x00, 0xfd, 0x04, 0x00, 0x00, 0xb4,
                 0x05, 0x01, 0x00, 0x00, 0x07, 0x01, 0x00, 0x00, 0x08, 0x01, (n >> 8) & 0xff, n & 0xff, 0x09, 0x00, 0x00, 0x00]
            } }],
            [101, "ac_frequency", "divideBy100"],
            [102, "voltage_a", "divideBy10"],
            [103, "current_a", "divideBy1000"],
            [104, "power_a", "raw"],
            [105, "voltage_b", "divideBy10"],
            [106, "current_b", "divideBy1000"],
            [107, "power_b", "raw"],
            [108, "voltage_c", "divideBy10"],
            [109, "current_c", "divideBy1000"],
            [110, "power_c", "raw"],
            [111, "power", "raw"],
            [112, "energy_a", "divideBy100"],
            [114, "energy_b", "divideBy100"],
            [116, "energy_c", "divideBy100"],
            [113, "energy_produced_a", "divideBy100"],
            [115, "energy_produced_b", "divideBy100"],
            [117, "energy_produced_c", "divideBy100"],
            [118, "power_factor_a", "raw"],
            [119, "power_factor_b", "raw"],
            [120, "power_factor_c", "raw"],
        ]),
    ],
});
