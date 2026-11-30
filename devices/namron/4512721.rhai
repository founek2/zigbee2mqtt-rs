// Namron 4512721 — Zigbee 4 channel switch K8 (black)
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "4512721").

device(#{
    zigbee_model: ["4512721"],
    model: "4512721",
    vendor: "Namron",
    description: "Zigbee 4 channel switch K8 (black)",
    ota: true,
    endpoints: #{ l1: 1, l2: 2, l3: 3, l4: 4 },
    multi_endpoint: true,

    exposes: [
        e::battery(),
        e::action(["on_l1", "off_l1", "brightness_move_up_l1", "brightness_move_down_l1", "brightness_stop_l1", "on_l2", "off_l2", "brightness_move_up_l2", "brightness_move_down_l2", "brightness_stop_l2", "on_l3", "off_l3", "brightness_move_up_l3", "brightness_move_down_l3", "brightness_stop_l3", "on_l4", "off_l4", "brightness_move_up_l4", "brightness_move_down_l4", "brightness_stop_l4"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::battery(), fz::command_move(), fz::command_stop()],
});
