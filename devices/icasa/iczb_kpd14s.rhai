// iCasa ICZB-KPD14S — Zigbee 3.0 Keypad Pulse 4S
// Port of the zigbee-herdsman-converters definition (src/devices/icasa.ts, "ICZB-KPD14S").

device(#{
    zigbee_model: ["ICZB-KPD14S"],
    model: "ICZB-KPD14S",
    vendor: "iCasa",
    description: "Zigbee 3.0 Keypad Pulse 4S",

    exposes: [
        e::battery(),
        e::action(["on", "off", "brightness_stop", "brightness_move_up", "brightness_move_down", "recall_1", "recall_2", "recall_3", "recall_4", "store_1", "store_2", "store_3", "store_4"]),
    ],

    from_zigbee: [fz::command_recall(), fz::command_on(), fz::command_off(), fz::battery(#{ dont_divide_percentage: true }), fz::command_move(), fz::command_stop(), fz::command_store()],
});
