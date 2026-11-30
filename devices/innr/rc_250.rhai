// Innr RC 250 — Remote control
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RC 250").

device(#{
    zigbee_model: ["RC 250"],
    model: "RC 250",
    vendor: "Innr",
    description: "Remote control",
    ota: true,

    exposes: [
        e::action(["on", "off", "brightness_step_up", "brightness_step_down", "brightness_move_to_level", "color_temperature_move"]),
    ],

    from_zigbee: [fz::command_step(), fz::command_on(), fz::command_off(), fz::command_move_to_level(), fz::command_move_to_color_temp()],

    extend: [
        battery(),
    ],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("genGroups", #{ endpoint: 1 }),
        zcl::bind("genScenes", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::bind("lightingColorCtrl", #{ endpoint: 1 }),
    ],
});
