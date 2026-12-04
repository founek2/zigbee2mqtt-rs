// Sunricher SR-ZG9001K2-DIM — Zigbee wall remote control for single color, 1 zone
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG9001K2-DIM").

device(#{
    zigbee_model: ["ZGRC-KEY-004"],
    model: "SR-ZG9001K2-DIM",
    vendor: "Sunricher",
    description: "Zigbee wall remote control for single color, 1 zone",

    exposes: [
        e::battery(),
        e::action(["on", "off", "brightness_move_up", "brightness_move_down", "brightness_move_stop"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_move(), fz::command_stop(), fz::battery()],
});
