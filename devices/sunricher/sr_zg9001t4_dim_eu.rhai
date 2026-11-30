// Sunricher SR-ZG9001T4-DIM-EU — Zigbee wireless touch dimmer switch
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG9001T4-DIM-EU").

device(#{
    zigbee_model: ["ZGRC-TEUR-005"],
    model: "SR-ZG9001T4-DIM-EU",
    vendor: "Sunricher",
    description: "Zigbee wireless touch dimmer switch",

    exposes: [
        e::action(["recall_*", "on", "off", "brightness_stop", "brightness_move_down", "brightness_move_up", "brightness_step_down", "brightness_step_up"]),
    ],

    from_zigbee: [fz::command_recall(), fz::command_on(), fz::command_off(), fz::command_step(), fz::command_move(), fz::command_stop()],
});
