// Namron 4512702 — Zigbee 1 channel switch K4
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "4512702").

device(#{
    zigbee_model: ["4512702"],
    model: "4512702",
    vendor: "Namron",
    description: "Zigbee 1 channel switch K4",

    exposes: [
        e::battery(),
        e::action(["on", "off", "brightness_move_up", "brightness_move_down", "brightness_stop", "brightness_step_up", "brightness_step_down"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::battery(), fz::command_move(), fz::command_stop(), fz::command_step()],
});
