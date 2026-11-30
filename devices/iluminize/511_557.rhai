// Iluminize 511.557 — Zigbee 3.0 wall dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/iluminize.ts, "511.557").

device(#{
    zigbee_model: ["ZG2801K2-G1-RGB-CCT-LEAD"],
    model: "511.557",
    vendor: "Iluminize",
    description: "Zigbee 3.0 wall dimmer",

    exposes: [
        e::action(["off", "on", "color_temperature_move", "color_move"]),
    ],

    from_zigbee: [fz::command_off(), fz::command_on(), fz::command_move_to_color_temp(), fz::command_move_to_color()],
});
