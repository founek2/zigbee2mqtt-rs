// RGB Genie ZB-5028 — RGB remote with 4 endpoints and 3 scene recalls
// Port of the zigbee-herdsman-converters definition (src/devices/rgb_genie.ts, "ZB-5028").

device(#{
    zigbee_model: ["RGBgenie ZB-5028"],
    model: "ZB-5028",
    vendor: "RGB Genie",
    description: "RGB remote with 4 endpoints and 3 scene recalls",
    multi_endpoint: true,

    exposes: [
        e::battery(),
        e::action(["on", "off", "brightness_step_up", "brightness_step_down", "brightness_move_up", "brightness_move_down", "brightness_stop", "recall_1", "recall_2", "recall_3", "hue_move", "color_temperature_move", "color_move", "hue_stop"]),
    ],

    from_zigbee: [fz::battery(#{ dont_divide_percentage: true }), fz::command_on(), fz::command_off(), fz::command_step(), fz::command_move(), fz::command_stop(), fz::command_recall(), fz::command_move_hue(), fz::command_move_to_color(), fz::command_move_to_color_temp()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
