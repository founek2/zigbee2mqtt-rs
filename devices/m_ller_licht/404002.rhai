// Müller Licht 404002 — Tint dim remote control
// Port of the zigbee-herdsman-converters definition (src/devices/muller_licht.ts, "404002").

device(#{
    zigbee_model: ["ZBT-DIMController-D0800"],
    model: "404002",
    vendor: "Müller Licht",
    description: "Tint dim remote control",

    exposes: [
        e::action(["on", "off", "brightness_step_up", "brightness_step_down", "brightness_move_up", "brightness_move_down", "brightness_stop", "recall_1", "store_1"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_step(), fz::command_move(), fz::command_stop(), fz::command_recall(), fz::command_store()],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::bind("genScenes", #{ endpoint: 1 }),
    ],
});
