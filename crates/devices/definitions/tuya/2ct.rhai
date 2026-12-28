// Tuya 2CT — Bidirectional energy meter with 80A current clamp
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "2CT").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_dhotiauw" },
    ],
    model: "2CT",
    vendor: "Tuya",
    description: "Bidirectional energy meter with 80A current clamp",
    multi_endpoint_skip: ["power_factor", "power_factor_phase_a", "power_factor_phase_b", "energy"],

    exposes: [
        e::ac_frequency(),
        e::voltage(),
        e::power(),
        tuya::exposes::power_with_phase("a"),
        tuya::exposes::power_with_phase("b"),
        tuya::exposes::current_with_phase("a"),
        tuya::exposes::current_with_phase("b"),
        tuya::exposes::power_factor_with_phase("a"),
        tuya::exposes::power_factor_with_phase("b"),
        tuya::exposes::energy_with_phase("a"),
        tuya::exposes::energy_with_phase("b"),
        e::numeric("update_frequency", access::STATE_SET).with_unit("s").with_description("Update frequency").with_value_min(3).with_value_max(60).with_preset("default", 10, "Default value"),
        e::numeric("timestamp_a", access::STATE).with_description("Timestamp at power measure (phase a)"),
        e::numeric("timestamp_b", access::STATE).with_description("Timestamp at power measure (phase b)"),
        e::numeric("calibration_ac_frequency", access::STATE_SET).with_description("Calibration AC frequency").with_value_min(0.5).with_value_max(1.5).with_value_step(0.01).with_preset("default", 1, "Default value"),
        e::numeric("calibration_voltage", access::STATE_SET).with_description("Calibration voltage").with_value_min(0.5).with_value_max(1.5).with_value_step(0.01).with_preset("default", 1, "Default value"),
        e::numeric("calibration_power_a", access::STATE_SET).with_description("Calibration power A").with_value_min(0.5).with_value_max(1.5).with_value_step(0.01).with_preset("default", 1, "Default value"),
        e::numeric("calibration_current_a", access::STATE_SET).with_description("Calibration current A").with_value_min(0.5).with_value_max(1.5).with_value_step(0.01).with_preset("default", 1, "Default value"),
        e::numeric("calibration_power_b", access::STATE_SET).with_description("Calibration power B").with_value_min(0.5).with_value_max(1.5).with_value_step(0.01).with_preset("default", 1, "Default value"),
        e::numeric("calibration_current_b", access::STATE_SET).with_description("Calibration current B").with_value_min(0.5).with_value_max(1.5).with_value_step(0.01).with_preset("default", 1, "Default value"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [105, "ac_frequency", "divideBy100"],
            [103, "power_a", "divideBy10"],
            [104, "power_b", "divideBy10"],
            [19, "power", "divideBy10"],
            [20, "voltage", "divideBy10"],
            [101, "current_a", "divideBy1000"],
            [102, "current_b", "divideBy1000"],
            [120, "power_factor_a", "raw"],
            [121, "power_factor_b", "raw"],
            [115, "energy_a", "divideBy100"],
            [117, "energy_b", "divideBy100"],
            [122, "update_frequency", "raw"],
            [123, "calibration_voltage", "divideBy1000"],
            [125, "calibration_current_a", "divideBy1000"],
            [126, "calibration_power_a", "divideBy1000"],
            [130, "calibration_current_b", "divideBy1000"],
            [131, "calibration_power_b", "divideBy1000"],
            [124, "calibration_ac_frequency", "divideBy1000"],
        ]),
    ],
});
