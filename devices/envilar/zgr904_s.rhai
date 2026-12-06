// Envilar ZGR904-S — Touchlink remote
// Port of the zigbee-herdsman-converters definition (src/devices/envilar.ts, "ZGR904-S").

device(#{
    zigbee_model: ["ZGR904-S"],
    model: "ZGR904-S",
    vendor: "Envilar",
    description: "Touchlink remote",

    exposes: [
        e::battery(),
        e::action(["recall_1", "recall_2", "on", "off", "brightness_stop", "brightness_move_up", "brightness_move_down"]),
    ],

    from_zigbee: [fz::command_recall(), fz::command_on(), fz::command_off(), fz::command_move(), fz::command_stop(), fz::battery(#{ dont_divide_percentage: true })],
});
