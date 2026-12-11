// Smart9 S9ZGBRC01 — Smart remote controller
// Port of the zigbee-herdsman-converters definition (src/devices/smart9.ts, "S9ZGBRC01").

device(#{
    zigbee_model: ["TS0215"],
    model: "S9ZGBRC01",
    vendor: "Smart9",
    description: "Smart remote controller",

    exposes: [
        e::battery(),
        e::action(["disarm", "arm_day_zones", "arm_night_zones", "arm_all_zones", "exit_delay", "emergency"]),
    ],

    from_zigbee: [fz::command_arm(), fz::command_emergency(), fz::battery()],

    extend: [
        ias_arm_command_default_response(),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
    ],
});
