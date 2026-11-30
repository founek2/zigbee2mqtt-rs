// ROBB ROB_200-024-0 — Zigbee 3.0 4 channel remote control
// Port of the zigbee-herdsman-converters definition (src/devices/robb.ts, "ROB_200-024-0").

device(#{
    zigbee_model: ["ROB_200-024-0"],
    model: "ROB_200-024-0",
    vendor: "ROBB",
    description: "Zigbee 3.0 4 channel remote control",
    white_label: [
        #{ vendor: "RGB Genie", model: "ZGRC-KEY-013" },
    ],
    multi_endpoint: true,

    exposes: [
        e::battery(),
        e::action(["brightness_move_up", "brightness_move_down", "brightness_stop", "on", "off", "recall_*"]),
    ],

    from_zigbee: [fz::battery(), fz::command_move(), fz::command_stop(), fz::command_on(), fz::command_off(), fz::command_recall()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genScenes", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::bind("genOnOff", #{ endpoint: 4 }),
    ],
});
