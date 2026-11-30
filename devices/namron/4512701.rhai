// Namron 4512701 — Zigbee 1 channel switch K2 (White)
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "4512701").

device(#{
    zigbee_model: ["4512701"],
    model: "4512701",
    vendor: "Namron",
    description: "Zigbee 1 channel switch K2 (White)",

    exposes: [
        e::battery(),
        e::action(["on", "off", "brightness_move_up", "brightness_move_down", "brightness_stop"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::battery(), fz::command_move(), fz::command_stop()],
});
