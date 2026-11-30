// Sunricher ZG2835 — Zigbee knob smart dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "ZG2835").

device(#{
    zigbee_model: ["ZG2835"],
    model: "ZG2835",
    vendor: "Sunricher",
    description: "Zigbee knob smart dimmer",

    exposes: [
        e::action(["on", "off", "brightness_move_to_level"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_move_to_level()],
});
