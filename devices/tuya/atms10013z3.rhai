// Ourtop ATMS10013Z3 — Zigbee 3 Phase Meter
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ATMS10013Z3").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_a14rjslz" },
    ],
    model: "ATMS10013Z3",
    vendor: "Ourtop",
    description: "Zigbee 3 Phase Meter",
    white_label: [
        #{ vendor: "Ourtop", model: "ATMS100133Z" },
    ],

    exposes: [
        e::energy(),
        e::numeric("voltage_a", access::STATE).with_unit("V").with_description("Measured electrical potential value (phase A)"),
        e::numeric("voltage_b", access::STATE).with_unit("V").with_description("Measured electrical potential value (phase B)"),
        e::numeric("voltage_c", access::STATE).with_unit("V").with_description("Measured electrical potential value (phase C)"),
        e::numeric("power_a", access::STATE).with_unit("W").with_description("Instantaneous measured power (phase A)"),
        e::numeric("power_b", access::STATE).with_unit("W").with_description("Instantaneous measured power (phase B)"),
        e::numeric("power_c", access::STATE).with_unit("W").with_description("Instantaneous measured power (phase C)"),
        e::numeric("current_a", access::STATE).with_unit("A").with_description("Instantaneous measured electrical current (phase A)"),
        e::numeric("current_b", access::STATE).with_unit("A").with_description("Instantaneous measured electrical current (phase B)"),
        e::numeric("current_c", access::STATE).with_unit("A").with_description("Instantaneous measured electrical current (phase C)"),
        e::produced_energy(),
        e::numeric("total_energy", access::STATE).with_unit("kWh").with_description("Total consumed and produced energy"),
        e::power(),
        e::numeric("power_reactive", access::STATE).with_unit("VAR").with_description("Instantaneous measured reactive power"),
        e::numeric("power_factor", access::STATE).with_unit("%").with_description("Instantaneous measured power factor"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "energy", "divideBy100"],
            [6, (), #{ phase_variant2_with_phase: "a" }],
            [7, (), #{ phase_variant2_with_phase: "b" }],
            [8, (), #{ phase_variant2_with_phase: "c" }],
            [23, "produced_energy", "divideBy100"],
            [24, "total_energy", "divideBy100"],
            [29, "power", "power"],
            [30, "power_reactive", "power"],
            [50, "power_factor", "raw"],
        ]),
    ],
});
