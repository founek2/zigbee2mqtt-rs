// OSRAM 4058075816459 — Smart+ switch
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "4058075816459").

device(#{
    zigbee_model: ["Switch 4x EU-LIGHTIFY", "Switch 4x-LIGHTIFY", "Switch-LIGHTIFY"],
    model: "4058075816459",
    vendor: "OSRAM",
    description: "Smart+ switch",
    ota: true,
    multi_endpoint: true,

    exposes: [
        e::battery(),
        e::action(["on", "off", "color_temperature_step_up", "color_temperature_step_down", "brightness_move_up", "brightness_move_down", "brightness_stop", "move_to_saturation", "hue_move", "hue_stop"]),
    ],

    from_zigbee: [fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } }), fz::command_on(), fz::command_off(), fz::command_step_color_temperature(), fz::command_move(), fz::command_stop(), fz::command_move_hue(), fz::command_move_to_saturation()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 2 }),
        zcl::bind("lightingColorCtrl", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 3 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 4 }),
        zcl::bind("lightingColorCtrl", #{ endpoint: 4 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
    ],
});
