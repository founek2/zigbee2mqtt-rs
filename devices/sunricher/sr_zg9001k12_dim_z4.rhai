// Sunricher SR-ZG9001K12-DIM-Z4 — 4 zone remote and dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG9001K12-DIM-Z4").

device(#{
    zigbee_model: ["ZGRC-KEY-013"],
    model: "SR-ZG9001K12-DIM-Z4",
    vendor: "Sunricher",
    description: "4 zone remote and dimmer",
    white_label: [
        #{ vendor: "RGB Genie", model: "ZGRC-KEY-013" },
    ],
    multi_endpoint: true,

    exposes: [
        e::battery(),
        e::action(["brightness_move_up", "brightness_move_down", "brightness_stop", "on", "off", "recall_*"]),
    ],

    from_zigbee: [fz::battery(#{ dont_divide_percentage: true }), fz::command_move(), fz::command_stop(), fz::command_on(), fz::command_off(), fz::command_recall()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genScenes", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::bind("genOnOff", #{ endpoint: 4 }),
    ],
});
