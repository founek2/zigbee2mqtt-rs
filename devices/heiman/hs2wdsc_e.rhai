// Heiman HS2WDSC-E — Remote dimmer and temperature control
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS2WDSC-E").

device(#{
    zigbee_model: ["TempDimmerSw-EM-3.0"],
    model: "HS2WDSC-E",
    vendor: "Heiman",
    description: "Remote dimmer and temperature control",

    exposes: [
        e::battery(),
        e::action(["on", "off", "move", "stop", "color_move", "color_temperature_move"]),
    ],

    from_zigbee: [fz::battery(), fz::command_on(), fz::command_off(), fz::command_move(), fz::command_stop(), fz::command_move_to_color(), fz::command_move_to_color_temp()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::bind("lightingColorCtrl", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 300, 3600, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
