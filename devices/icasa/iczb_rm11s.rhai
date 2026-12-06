// iCasa ICZB-RM11S — Zigbee 3.0 remote control
// Port of the zigbee-herdsman-converters definition (src/devices/icasa.ts, "ICZB-RM11S").

device(#{
    zigbee_model: ["ICZB-RM11S"],
    model: "ICZB-RM11S",
    vendor: "iCasa",
    description: "Zigbee 3.0 remote control",

    exposes: [
        e::battery(),
        e::action(["recall_*", "on", "off", "brightness_stop", "brightness_move_up", "brightness_move_down"]),
        e::numeric("action_group", access::STATE).with_description("Group where the action was triggered on"),
    ],

    from_zigbee: [fz::command_recall(), fz::command_on(), fz::command_off(), fz::command_move(), fz::command_stop(), fz::battery(#{ dont_divide_percentage: true })],
});
