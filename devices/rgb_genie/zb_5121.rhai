// RGB Genie ZB-5121 — Micro remote and dimmer with single scene recall
// Port of the zigbee-herdsman-converters definition (src/devices/rgb_genie.ts, "ZB-5121").

device(#{
    zigbee_model: ["RGBgenie ZB-5121"],
    model: "ZB-5121",
    vendor: "RGB Genie",
    description: "Micro remote and dimmer with single scene recall",

    exposes: [
        e::battery(),
        e::action(["on", "off", "brightness_step_up", "brightness_step_down", "brightness_move_up", "brightness_move_down", "brightness_stop", "recall_*"]),
    ],

    from_zigbee: [fz::battery(#{ dont_divide_percentage: true }), fz::command_on(), fz::command_off(), fz::command_step(), fz::command_move(), fz::command_stop(), fz::command_recall()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
