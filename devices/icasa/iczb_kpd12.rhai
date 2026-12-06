// iCasa ICZB-KPD12 — Zigbee 3.0 Keypad Pulse 2
// Port of the zigbee-herdsman-converters definition (src/devices/icasa.ts, "ICZB-KPD12").

device(#{
    zigbee_model: ["ICZB-KPD12"],
    model: "ICZB-KPD12",
    vendor: "iCasa",
    description: "Zigbee 3.0 Keypad Pulse 2",
    white_label: [
        #{ vendor: "Sunricher", model: "SR-ZG9001K2-DIM" },
    ],

    exposes: [
        e::battery(),
        e::action(["on", "off", "brightness_move_up", "brightenss_move_down", "brightness_stop"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_move(), fz::command_stop(), fz::battery(#{ dont_divide_percentage: true })],
});
