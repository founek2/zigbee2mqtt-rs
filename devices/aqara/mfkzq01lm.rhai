// Aqara MFKZQ01LM — Cube
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.sensor_cube").

device(#{
    zigbee_model: ["lumi.sensor_cube", "lumi.sensor_cube.aqgl01"],
    model: "MFKZQ01LM",
    vendor: "Aqara",
    description: "Cube",
    white_label: [#{ vendor: "Xiaomi", model: "MFKZQ01LM" }],

    exposes: [
        e::battery(),
        e::battery_voltage(),
        e::angle("action_angle"),
        e::device_temperature(),
        e::power_outage_count(false),
        e::cube_side("action_from_side"),
        e::cube_side("action_side"),
        e::cube_side("action_to_side"),
        e::cube_side("side"),
        e::action(["shake", "throw", "wakeup", "fall", "tap", "slide", "flip180", "flip90", "rotate_left", "rotate_right"]),
    ],

    from_zigbee: [lumi::fz_basic(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }), lumi::action_multistate(), lumi::fz_action_analog()],

    extend: [quirk_checkin_interval("1_HOUR")],
});
