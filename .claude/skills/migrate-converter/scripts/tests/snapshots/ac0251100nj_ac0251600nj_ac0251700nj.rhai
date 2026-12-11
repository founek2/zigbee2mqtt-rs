// OSRAM AC0251100NJ/AC0251600NJ/AC0251700NJ — Smart+ switch mini
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "AC0251100NJ/AC0251600NJ/AC0251700NJ").

device(#{
    zigbee_model: ["Lightify Switch Mini", "Lightify Switch Mini blue"],
    model: "AC0251100NJ/AC0251600NJ/AC0251700NJ",
    vendor: "OSRAM",
    description: "Smart+ switch mini",
    ota: true,

    exposes: [
        e::battery(),
        e::action(["on", "brightness_move_up", "brightness_move_down", "brightness_stop", "color_temperature_move", "hue_move", "hue_stop", "move_to_saturation", "off", "brightness_move_to_level"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_move(), fz::command_stop(), fz::command_move_to_color_temp(), fz::command_move_to_hue(), fz::command_move_to_saturation(), fz::command_off(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } }), fz::command_move_to_level(), fz::command_move_hue()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 2 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 3 }),
        zcl::bind("lightingColorCtrl", #{ endpoint: 3 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
    ],
});
