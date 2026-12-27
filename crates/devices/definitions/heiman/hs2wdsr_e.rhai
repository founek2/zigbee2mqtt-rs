// Heiman HS2WDSR-E — Remote dimmer and color control
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS2WDSR-E").

device(#{
    fingerprint: [
        #{ model_id: "ColorDimmerSw-EM-3.0", manufacturer_name: "HEIMAN" },
    ],
    model: "HS2WDSR-E",
    vendor: "Heiman",
    description: "Remote dimmer and color control",

    exposes: [
        e::battery(),
        e::action(["on", "off", "move", "stop", "color_move"]),
    ],

    from_zigbee: [fz::battery(), fz::command_on(), fz::command_off(), fz::command_move(), fz::command_stop(), fz::command_move_to_color()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::bind("lightingColorCtrl", #{ endpoint: 1 }),
        reporting::battery_percentage_remaining(#{ endpoint: 1, min: 300, max: 3600 }),
    ],
});
