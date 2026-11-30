// Iluminize 511.541 — Zigbee 3.0 wall dimmer RGBW 1 zone
// Port of the zigbee-herdsman-converters definition (src/devices/iluminize.ts, "511.541").

device(#{
    zigbee_model: ["ZGRC-TEUR-002"],
    model: "511.541",
    vendor: "Iluminize",
    description: "Zigbee 3.0 wall dimmer RGBW 1 zone",

    exposes: [
        e::action(["recall_*", "on", "off", "color_move", "color_temperature_move", "hue_move", "brightness_step_down", "brightness_step_up", "brightness_move_down", "brightness_move_up", "brightness_stop"]),
    ],

    from_zigbee: [fz::command_recall(), fz::command_on(), fz::command_off(), fz::command_move_to_color(), fz::command_move_to_color_temp(), fz::command_move_hue(), fz::command_step(), fz::command_move(), fz::command_stop()],
});
