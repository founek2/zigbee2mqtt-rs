// RGB Genie ZB-3008 — 3 scene remote and dimmer 
// Port of the zigbee-herdsman-converters definition (src/devices/rgb_genie.ts, "ZB-3008").

device(#{
    zigbee_model: ["RGBgenie ZB-3008"],
    model: "ZB-3008",
    vendor: "RGB Genie",
    description: "3 scene remote and dimmer ",
    multi_endpoint: true,

    exposes: [
        e::action(["on", "off", "brightness_step_up", "brightness_step_down", "brightness_move_up", "brightness_move_down", "brightness_stop", "recall_*", "hue_move", "color_temperature_move", "color_move", "color_temperature_move_up", "color_temperature_move_down", "hue_stop"]),
    ],

    from_zigbee: [fz::command_recall(), fz::command_move_hue(), fz::command_move(), fz::command_stop(), fz::command_on(), fz::command_off(), fz::command_move_to_color_temp(), fz::command_move_to_color(), fz::command_move_color_temperature()],
});
