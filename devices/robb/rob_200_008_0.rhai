// ROBB ROB_200-008-0 — Zigbee 4 button wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/robb.ts, "ROB_200-008-0").

device(#{
    zigbee_model: ["ZG2833K4_EU06", "ROB_200-008", "ROB_200-008-0"],
    model: "ROB_200-008-0",
    vendor: "ROBB",
    description: "Zigbee 4 button wall switch",
    white_label: [
        #{ vendor: "Sunricher", model: "SR-ZG9001K4-DIM2" },
    ],
    multi_endpoint: true,

    exposes: [
        e::battery(),
        e::action(["on_1", "off_1", "stop_1", "brightness_move_up_1", "brightness_move_down_1", "brightness_stop_1", "on_2", "off_2", "stop_2", "brightness_move_up_2", "brightness_move_down_2", "brightness_stop_2"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_move(), fz::command_stop(), fz::battery()],
});
