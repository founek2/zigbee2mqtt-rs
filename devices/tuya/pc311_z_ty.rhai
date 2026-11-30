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
        e::numeric("power_a", access::STATE).with_unit("W").with_description("Instantaneous measured power (phase A)"),
        e::numeric("power_b", access::STATE).with_unit("W").with_description("Instantaneous measured power (phase B)"),
        e::numeric("current_a", access::STATE).with_unit("A").with_description("Instantaneous measured electrical current (phase A)"),
        e::numeric("current_b", access::STATE).with_unit("A").with_description("Instantaneous measured electrical current (phase B)"),
        e::numeric("power_factor_a", access::STATE).with_unit("%").with_description("Instantaneous measured power factor (phase A)"),
        e::numeric("power_factor_b", access::STATE).with_unit("%").with_description("Instantaneous measured power factor (phase B)"),
        e::numeric("energy_a", access::STATE).with_unit("kWh").with_description("Sum of consumed energy (phase A)"),
        e::numeric("energy_b", access::STATE).with_unit("kWh").with_description("Sum of consumed energy (phase B)"),
        e::numeric("energy_produced_a", access::STATE).with_unit("kWh").with_description("Sum of produced energy (phase A)"),
        e::numeric("energy_produced_b", access::STATE).with_unit("kWh").with_description("Sum of produced energy (phase B)"),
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
