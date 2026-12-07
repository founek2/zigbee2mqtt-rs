// Tuya SPM02V2.5 — Smart energy monitor for 3P+N system
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "SPM02V2.5").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_ny94onlb" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ny94onlb" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_ny94onlb" },
    ],
    model: "SPM02V2.5",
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
        e::power(),
        e::ac_frequency(),
        e::numeric("data_report_duration", access::SET).with_value_min(30).with_value_max(3600),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "energy", "divideBy100"],
            [18, "data_report_duration", #{ to: |v, meta| {
                let n = max(30.0, min(3600.0, math_round(v))).to_int();
                [0x01, 0x01, 0x00, 0x3c, 0x02, 0x00, 0x00, 0x0a, 0x03, 0x01, 0x00, 0xfd, 0x04, 0x00, 0x00, 0xb4,
                 0x05, 0x01, 0x00, 0x00, 0x07, 0x01, 0x00, 0x00, 0x08, 0x01, (n >> 8) & 0xff, n & 0xff, 0x09, 0x00, 0x00, 0x00]
            } }],
            [23, "produced_energy", "divideBy100"],
            [29, "power", "raw"],
            [32, "ac_frequency", "divideBy100"],
            [50, "power_factor", "raw"],
            [102, "voltage_a", "divideBy10"],
            [103, "current_a", "divideBy1000"],
            [104, "power_a", "raw"],
            [105, "voltage_b", "divideBy10"],
            [106, "current_b", "divideBy1000"],
            [107, "power_b", "raw"],
            [108, "voltage_c", "divideBy10"],
            [109, "current_c", "divideBy1000"],
            [110, "power_c", "raw"],
        ]),
    ],
});
