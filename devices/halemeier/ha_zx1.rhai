// Halemeier HA-ZX1 — X-Mitter smart remote control
// Port of the zigbee-herdsman-converters definition (src/devices/halemeier.ts, "HA-ZX1").

device(#{
    zigbee_model: ["HA-ZX1"],
    model: "HA-ZX1",
    vendor: "Halemeier",
    description: "X-Mitter smart remote control",

    exposes: [
        e::action(["recall_*", "on", "off", "brightness_move_up", "brightness_move_down"]),
    ],

    from_zigbee: [fz::command_off(), fz::command_on(), fz::command_stop(), fz::command_move()],

    extend: [
        battery(),
        identify(),
    ],
});
