// ROBB ROB_200-016-0 — RGB CCT DIM 3 in 1 Zigbee Remote
// Port of the zigbee-herdsman-converters definition (src/devices/robb.ts, "ROB_200-016-0").

device(#{
    zigbee_model: ["ROB_200-016-0"],
    model: "ROB_200-016-0",
    vendor: "ROBB",
    description: "RGB CCT DIM 3 in 1 Zigbee Remote",

    exposes: [
        e::battery(),
        e::action(["color_move", "color_temperature_move", "hue_move", "brightness_step_up", "brightness_step_down", "recall_*", "on", "off", "toggle", "brightness_stop", "brightness_move_up", "brightness_move_down", "color_loop_set", "enhanced_move_to_hue_and_saturation", "move_to_hue_and_saturation", "hue_stop"]),
    ],

    from_zigbee: [fz::battery(), fz::command_move_to_color(), fz::command_move_to_color_temp(), fz::command_move_hue(), fz::command_step(), fz::command_recall(), fz::command_on(), fz::command_off(), fz::command_toggle(), fz::command_stop(), fz::command_move(), fz::command_color_loop_set(), fz::command_enhanced_move_to_hue_and_saturation(), fz::command_move_to_hue_and_saturation()],
});
