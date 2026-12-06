// EssentielB EB-SB-1B — Smart button
// Port of the zigbee-herdsman-converters definition (src/devices/essentialb.ts, "EB-SB-1B").

device(#{
    zigbee_model: ["EB-SB-1B"],
    model: "EB-SB-1B",
    vendor: "EssentielB",
    description: "Smart button",

    exposes: [
        e::battery(),
        e::action(["on", "off", "color_temperature_step_up", "color_temperature_step_down", "brightness_step_up", "brightness_step_down", "brightness_stop"]),
    ],

    from_zigbee: [fz::battery(), fz::command_on(), fz::command_off(), fz::command_step(), fz::command_stop(), fz::command_step_color_temperature()],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("lightingColorCtrl", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
