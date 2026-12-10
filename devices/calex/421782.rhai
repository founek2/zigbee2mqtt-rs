// Calex 421782 — Smart Wall Switch, wall mounted RGB controller
// Port of the zigbee-herdsman-converters definition (src/devices/calex.ts, "421782").

device(#{
    zigbee_model: ["Smart Wall Switch "],
    model: "421782",
    vendor: "Calex",
    description: "Smart Wall Switch, wall mounted RGB controller",
    disable_action_group: true,

    exposes: [
        e::action(["on", "off", "color_temperature_move", "brightness_step_up", "brightness_step_down", "brightness_move_up", "brightness_move_down", "brightness_stop", "enhanced_move_to_hue_and_saturation"]),
    ],

    from_zigbee: [fz::command_off(), fz::command_on(), fz::command_step(), fz::command_move_to_color_temp(), fz::command_move(), fz::command_stop(), fz::command_enhanced_move_to_hue_and_saturation()],
});
