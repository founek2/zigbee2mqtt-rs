// Iluminize 511.544 — Zigbee 3.0 wall dimmer RGBW 4 zones
// Port of the zigbee-herdsman-converters definition (src/devices/iluminize.ts, "511.544").

device(#{
    zigbee_model: ["ZGRC-TEUR-001"],
    model: "511.544",
    vendor: "Iluminize",
    description: "Zigbee 3.0 wall dimmer RGBW 4 zones",

    exposes: [
        e::action(["recall_*", "on", "off", "color_move", "color_temperature_move", "hue_move", "brightness_step_down", "brightness_step_up", "brightness_move_down", "brightness_move_up", "brightness_stop"]),
    ],

    from_zigbee: [fz::command_move_to_color(), fz::command_move_hue(), fz::command_on(), fz::command_off(), fz::command_move()],
});
