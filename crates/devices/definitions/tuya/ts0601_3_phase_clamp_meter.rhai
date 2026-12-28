// Tuya TS0601_3_phase_clamp_meter — 3-phase clamp power meter
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_3_phase_clamp_meter").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_nslr42tt" },
    ],
    model: "TS0601_3_phase_clamp_meter",
    vendor: "Tuya",
    description: "3-phase clamp power meter",
    white_label: [
        #{ vendor: "MatSee Plus", model: "PC321-Z-TY" },
        #{ vendor: "OWON", model: "PC321-Z-TY" },
    ],
    multi_endpoint_skip: ["power_factor", "power_factor_phase_b", "power_factor_phase_c", "energy"],

    exposes: |device, options| {
        let exposes = [
            e::ac_frequency(),
            e::temperature(),
            e::current(),
            e::power(),
            e::energy(),
            tuya::exposes::energy_with_phase("a"),
            tuya::exposes::energy_with_phase("b"),
            tuya::exposes::energy_with_phase("c"),
            tuya::exposes::voltage_with_phase("a"),
            tuya::exposes::voltage_with_phase("b"),
            tuya::exposes::voltage_with_phase("c"),
            tuya::exposes::power_with_phase("a"),
            tuya::exposes::power_with_phase("b"),
            tuya::exposes::power_with_phase("c"),
            tuya::exposes::current_with_phase("a"),
            tuya::exposes::current_with_phase("b"),
            tuya::exposes::current_with_phase("c"),
            tuya::exposes::power_factor_with_phase("a"),
            tuya::exposes::power_factor_with_phase("b"),
            tuya::exposes::power_factor_with_phase("c"),
        ];
        if device.app_version >= 132 {
            exposes += [
                e::numeric("ac_frequency_high_precision", access::STATE).with_unit("Hz").with_value_min(0).with_value_max(100),
            ];
        }
        exposes
    },

    extend: [
        tuya::base(),
        tuya::datapoints([
            [132, "ac_frequency", "raw"],
            [133, "temperature", "divideBy10"],
            [1, "energy", "divideBy100"],
            [101, "energy_a", "divideBy1000"],
            [111, "energy_b", "divideBy1000"],
            [121, "energy_c", "divideBy1000"],
            [131, "current", "divideBy1000"],
            [9, "power", "power"],
            [102, "power_factor_a", "raw"],
            [112, "power_factor_b", "raw"],
            [122, "power_factor_c", "raw"],
            [6, (), #{ phase_variant2_with_phase: "a" }],
            [7, (), #{ phase_variant2_with_phase: "b" }],
            [8, (), #{ phase_variant2_with_phase: "c" }],
            [134, "device_status", "raw"],
            [135, "ac_frequency_high_precision", "divideBy100"],
        ]),
    ],
});
