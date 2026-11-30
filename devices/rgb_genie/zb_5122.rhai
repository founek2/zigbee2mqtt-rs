// RGB Genie ZB-5122 — Micro remote and color dimmer with single scene recall
// Port of the zigbee-herdsman-converters definition (src/devices/rgb_genie.ts, "ZB-5122").

device(#{
    zigbee_model: ["RGBgenie ZB-5122"],
    model: "ZB-5122",
    vendor: "RGB Genie",
    description: "Micro remote and color dimmer with single scene recall",

    exposes: [
        e::battery(),
        e::action(["on", "off", "brightness_step_up", "brightness_step_down", "brightness_move_up", "brightness_move_down", "brightness_stop", "recall_*", "color_temperature_move_up", "color_temperature_move_down", "hue_move", "hue_stop"]),
    ],

    from_zigbee: [fz::battery(), fz::command_on(), fz::command_off(), fz::command_step(), fz::command_move(), fz::command_stop(), fz::command_recall(), fz::command_move_to_color(), fz::command_move_to_color_temp(), fz::command_move_hue(), fz::command_move_color_temperature()],
});
