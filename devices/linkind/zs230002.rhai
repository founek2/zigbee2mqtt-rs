// Linkind ZS230002 — 5-key smart bulb dimmer switch light remote control
// Port of the zigbee-herdsman-converters definition (src/devices/linkind.ts, "ZS230002").

device(#{
    zigbee_model: ["ZBT-RGBWSwitch-D0801"],
    model: "ZS230002",
    vendor: "Linkind",
    description: "5-key smart bulb dimmer switch light remote control",

    exposes: [
        e::battery(),
        e::battery_low(),
        e::action(["on", "off", "brightness_step_up", "brightness_step_down", "color_temperature_move", "color_move", "brightness_move_up", "brightness_move_down", "brightness_stop", "brightness_move_to_level", "color_temperature_move_up", "color_temperature_move_down"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_step(), fz::command_move(), fz::command_stop(), fz::command_move_to_color_temp(), fz::command_move_to_color(), fz::command_move_to_level(), fz::command_move_color_temperature(), fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
