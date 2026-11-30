// Namron 4512729 — Zigbee 2 channel switch K4 (black)
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "4512729").

device(#{
    zigbee_model: ["4512729"],
    model: "4512729",
    vendor: "Namron",
    description: "Zigbee 2 channel switch K4 (black)",
    ota: true,
    endpoints: #{ l1: 1, l2: 2 },
    multi_endpoint: true,

    exposes: [
        e::battery(),
        e::action(["on_l1", "off_l1", "brightness_move_up_l1", "brightness_move_down_l1", "brightness_stop_l1", "on_l2", "off_l2", "brightness_move_up_l2", "brightness_move_down_l2", "brightness_stop_l2"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::battery(), fz::command_move(), fz::command_stop()],
});
