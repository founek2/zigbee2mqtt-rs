// Tuya PC311-Z-TY — Bidirectional energy meter with 80A current clamp
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "PC311-Z-TY").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_rks0sgb7" },
    ],
    model: "PC311-Z-TY",
    vendor: "Tuya",
    description: "Bidirectional energy meter with 80A current clamp",
    multi_endpoint_skip: ["power_factor", "power_factor_phase_b", "power_factor_phase_c", "energy"],

    exposes: [
        e::ac_frequency(),
        e::voltage(),
        e::power(),
        e::current(),
        e::energy(),
        e::energy_produced(),
        tuya::exposes::power_with_phase("a"),
        tuya::exposes::power_with_phase("b"),
        tuya::exposes::current_with_phase("a"),
        tuya::exposes::current_with_phase("b"),
        tuya::exposes::power_factor_with_phase("a"),
        tuya::exposes::power_factor_with_phase("b"),
        tuya::exposes::energy_with_phase("a"),
        tuya::exposes::energy_with_phase("b"),
        tuya::exposes::energy_produced_with_phase("a"),
        tuya::exposes::energy_produced_with_phase("b"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [113, "ac_frequency", "raw"],
            [108, "power_a", "raw"],
            [111, "power_b", "raw"],
            [9, "power", "raw"],
            [106, "voltage", "divideBy10"],
            [107, "current_a", "divideBy1000"],
            [110, "current_b", "divideBy1000"],
            [105, "current", "divideBy1000"],
            [109, "power_factor_a", "raw"],
            [112, "power_factor_b", "raw"],
            [1, "energy", "divideBy100"],
            [101, "energy_a", "divideBy100"],
            [103, "energy_b", "divideBy100"],
            [102, "energy_produced_a", "divideBy100"],
            [104, "energy_produced_b", "divideBy100"],
            [2, "energy_produced", "divideBy100"],
        ]),
    ],
});
