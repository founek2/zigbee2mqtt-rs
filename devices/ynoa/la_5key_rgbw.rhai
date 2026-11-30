// Ynoa LA-5KEY-RGBW — 5 key control for RGBW light
// Port of the zigbee-herdsman-converters definition (src/devices/ynoa.ts, "LA-5KEY-RGBW").

device(#{
    zigbee_model: ["ZBT-RGBWSwitch-D0800"],
    model: "LA-5KEY-RGBW",
    vendor: "Ynoa",
    description: "5 key control for RGBW light",

    exposes: [
        e::battery(),
        e::battery_low(),
        e::action(["on", "off", "brightness_move_to_level", "color_temperature_move", "color_move"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_move_to_color_temp(), fz::command_move_to_color(), fz::command_move_to_level(), fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
