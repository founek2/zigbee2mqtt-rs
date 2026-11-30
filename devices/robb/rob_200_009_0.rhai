// ROBB ROB_200-009-0 — Zigbee 2 button wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/robb.ts, "ROB_200-009-0").

device(#{
    zigbee_model: ["ROB_200-009-0"],
    model: "ROB_200-009-0",
    vendor: "ROBB",
    description: "Zigbee 2 button wall switch",
    white_label: [
        #{ vendor: "Sunricher", model: "SR-ZG9001K2-DIM" },
    ],
    multi_endpoint: true,

    exposes: [
        e::battery(),
        e::action(["on_1", "off_1", "stop_1", "brightness_move_up_1", "brightness_move_down_1", "brightness_stop_1"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_move(), fz::command_stop(), fz::battery()],
});
