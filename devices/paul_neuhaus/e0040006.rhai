// Paul Neuhaus E0040006 — Q RGBW remote controller
// Port of the zigbee-herdsman-converters definition (src/devices/paul_neuhaus.ts, "E0040006").

device(#{
    zigbee_model: ["JZ-RC-J4R"],
    model: "E0040006",
    vendor: "Paul Neuhaus",
    description: "Q RGBW remote controller",

    exposes: [
        e::action(["on", "off", "brightness_step_up", "brightness_step_down", "color_move", "color_temperature_move", "brightness_stop", "brightness_move_up", "brightness_move_down", "color_loop_set", "enhanced_move_to_hue_and_saturation"]),
        e::numeric("action_group", access::STATE).with_description("Group where the action was triggered on"),
    ],

    from_zigbee: [fz::command_step(), fz::command_enhanced_move_to_hue_and_saturation(), fz::command_move_to_color_temp(), fz::command_on(), fz::command_off(), fz::command_color_loop_set()],
});
