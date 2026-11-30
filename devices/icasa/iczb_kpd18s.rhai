// iCasa ICZB-KPD18S — Zigbee 3.0 Keypad Pulse 8S
// Port of the zigbee-herdsman-converters definition (src/devices/icasa.ts, "ICZB-KPD18S").

device(#{
    zigbee_model: ["ICZB-KPD18S"],
    model: "ICZB-KPD18S",
    vendor: "iCasa",
    description: "Zigbee 3.0 Keypad Pulse 8S",

    exposes: [
        e::battery(),
        e::action(["on", "off", "brightness_stop", "brightness_move_up", "brightness_move_down", "recall_1", "recall_2", "recall_3", "recall_4", "recall_5", "recall_6", "store_1", "store_2", "store_3", "store_4", "store_5", "store_6"]),
    ],

    from_zigbee: [fz::command_recall(), fz::command_on(), fz::command_off(), fz::battery(), fz::command_move(), fz::command_stop(), fz::command_store()],
});
