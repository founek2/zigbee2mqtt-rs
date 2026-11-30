// Tuya TS0601_3_phase_clamp_meter_relay — 3-phase clamp power meter with relay
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_3_phase_clamp_meter_relay").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_x8fp01wi" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_x8fp01wi" },
    ],
    model: "TS0601_3_phase_clamp_meter_relay",
    vendor: "Tuya",
    description: "3-phase clamp power meter with relay",
    white_label: [
        #{ vendor: "Wenzhou Taiye Electric", model: "TAC7361C BI" },
    ],

    exposes: [
        e::switch_().set_access("state", access::STATE_SET),
        e::power(),
        e::energy(),
        e::produced_energy(),
        e::numeric("voltage_a", access::STATE).with_unit("V").with_description("Measured electrical potential value (phase A)"),
        e::numeric("voltage_b", access::STATE).with_unit("V").with_description("Measured electrical potential value (phase B)"),
        e::numeric("voltage_c", access::STATE).with_unit("V").with_description("Measured electrical potential value (phase C)"),
        e::numeric("power_a", access::STATE).with_unit("W").with_description("Instantaneous measured power (phase A)"),
        e::numeric("power_b", access::STATE).with_unit("W").with_description("Instantaneous measured power (phase B)"),
        e::numeric("power_c", access::STATE).with_unit("W").with_description("Instantaneous measured power (phase C)"),
        e::numeric("current_a", access::STATE).with_unit("A").with_description("Instantaneous measured electrical current (phase A)"),
        e::numeric("current_b", access::STATE).with_unit("A").with_description("Instantaneous measured electrical current (phase B)"),
        e::numeric("current_c", access::STATE).with_unit("A").with_description("Instantaneous measured electrical current (phase C)"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [16, "state", "onOff"],
            [1, "energy", "divideBy100"],
            [2, "produced_energy", "divideBy100"],
            [9, "power", "power"],
            [6, (), #{ phase_variant2_with_phase: "a" }],
            [7, (), #{ phase_variant2_with_phase: "b" }],
            [8, (), #{ phase_variant2_with_phase: "c" }],
        ]),
    ],
});
