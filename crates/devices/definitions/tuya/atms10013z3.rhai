// Ourtop ATMS10013Z3 — Zigbee 3 Phase Meter
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ATMS10013Z3").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_a14rjslz" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_73llxjvf" },
    ],
    model: "ATMS10013Z3",
    vendor: "Ourtop",
    description: "Zigbee 3 Phase Meter",
    white_label: [
        #{ vendor: "Ourtop", model: "ATMS100133Z" },
    ],

    exposes: [
        e::energy(),
        tuya::exposes::voltage_with_phase("a"),
        tuya::exposes::voltage_with_phase("b"),
        tuya::exposes::voltage_with_phase("c"),
        tuya::exposes::power_with_phase("a"),
        tuya::exposes::power_with_phase("b"),
        tuya::exposes::power_with_phase("c"),
        tuya::exposes::current_with_phase("a"),
        tuya::exposes::current_with_phase("b"),
        tuya::exposes::current_with_phase("c"),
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
