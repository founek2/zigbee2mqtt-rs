// Iluminize 511.524 — Zigbee 3.0 wall dimmer CCT 4 zones
// Port of the zigbee-herdsman-converters definition (src/devices/iluminize.ts, "511.524").

device(#{
    zigbee_model: ["ZGRC-TEUR-003"],
    model: "511.524",
    vendor: "Iluminize",
    description: "Zigbee 3.0 wall dimmer CCT 4 zones",
    multi_endpoint: true,

    exposes: [
        e::action(["recall_*", "on", "off", "brightness_step_down", "brightness_step_up", "brightness_move_down", "brightness_move_up", "brightness_stop", "color_move", "color_temperature_move", "hue_move", "color_loop_set", "enhanced_move_to_hue_and_saturation", "hue_stop"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_recall(), fz::command_move_to_color_temp(), fz::command_step(), fz::command_move(), fz::command_stop()],
});
