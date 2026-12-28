// Tuya SPM02V2 — Smart energy monitor for 3P+N system
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "SPM02V2").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_v9hkz2yn" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_v9hkz2yn" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_v9hkz2yn" },
    ],
    model: "SPM02V2",
    vendor: "Tuya",
    description: "Smart energy monitor for 3P+N system",

    exposes: [
        tuya::exposes::voltage_with_phase("a"),
        tuya::exposes::voltage_with_phase("b"),
        tuya::exposes::voltage_with_phase("c"),
        tuya::exposes::power_with_phase("a"),
        tuya::exposes::power_with_phase("b"),
        tuya::exposes::power_with_phase("c"),
        tuya::exposes::current_with_phase("a"),
        tuya::exposes::current_with_phase("b"),
        tuya::exposes::current_with_phase("c"),
        e::energy().with_description("Total forward active energy"),
        e::produced_energy().with_description("Total reverse active energy"),
        e::numeric("power_factor", access::STATE).with_unit("%").with_description("Instantaneous measured power factor"),
        e::power(),
        e::ac_frequency(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "energy", "divideBy100"],
            [2, "produced_energy", "divideBy100"],
            [15, "power_factor", "raw"],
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
        ]),
    ],
});
