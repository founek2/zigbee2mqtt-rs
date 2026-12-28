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
        tuya::exposes::switch_(),
        e::power(),
        e::energy(),
        e::produced_energy(),
        tuya::exposes::voltage_with_phase("a"),
        tuya::exposes::voltage_with_phase("b"),
        tuya::exposes::voltage_with_phase("c"),
        tuya::exposes::power_with_phase("a"),
        tuya::exposes::power_with_phase("b"),
        tuya::exposes::power_with_phase("c"),
        tuya::exposes::current_with_phase("a"),
        tuya::exposes::current_with_phase("b"),
        tuya::exposes::current_with_phase("c"),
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
