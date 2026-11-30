// Innr RC 210 — Remote control
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RC 210").

device(#{
    zigbee_model: ["RC 210"],
    model: "RC 210",
    vendor: "Innr",
    description: "Remote control",
    ota: true,

    exposes: [
        e::action(["on", "off", "brightness_move_up", "brightness_move_down", "brightness_stop", "brightness_move_to_level", "color_temperature_move"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_move(), fz::command_stop(), fz::command_move_to_level(), fz::command_move_to_color_temp()],

    extend: [
        battery(),
    ],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::bind("lightingColorCtrl", #{ endpoint: 1 }),
    ],
});
