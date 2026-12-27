// Namron 4512726 — Zigbee 4 in 1 dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "4512726").

device(#{
    zigbee_model: ["4512726"],
    model: "4512726",
    vendor: "Namron",
    description: "Zigbee 4 in 1 dimmer",
    ota: true,

    exposes: [
        e::battery(),
        e::battery_voltage(),
        e::action(["on", "off", "brightness_move_to_level", "color_temperature_move", "move_to_hue"]),
    ],

    from_zigbee: [fz::battery(#{ dont_divide_percentage: true }), fz::command_on(), fz::command_off(), fz::command_move_to_level(), fz::command_move_to_color_temp(), fz::command_move_to_hue()],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genIdentify", #{ endpoint: 1 }),
        zcl::bind("haDiagnostic", #{ endpoint: 1 }),
        zcl::bind("genOta", #{ endpoint: 1 }),
        reporting::battery_percentage_remaining(#{ endpoint: 1 }),
        reporting::battery_voltage(#{ endpoint: 1 }),
    ],
});
