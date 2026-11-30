// Iluminize 511.324 — Zigbee handheld remote CCT 4 channels
// Port of the zigbee-herdsman-converters definition (src/devices/iluminize.ts, "511.324").

device(#{
    zigbee_model: ["511.324"],
    model: "511.324",
    vendor: "Iluminize",
    description: "Zigbee handheld remote CCT 4 channels",
    endpoints: #{ ep1: 1, ep2: 2, ep3: 3, ep4: 4 },
    multi_endpoint: true,

    exposes: [
        e::battery(),
        e::action(["color_move", "color_temperature_move", "hue_move", "brightness_step_up", "brightness_step_down", "recall_*", "on", "off", "toggle", "brightness_stop", "brightness_move_up", "brightness_move_down", "color_loop_set", "enhanced_move_to_hue_and_saturation", "hue_stop"]),
        e::numeric("action_group", access::STATE).with_description("Shows the zigbee2mqtt group bound to the active data point EP(1-4)."),
        e::numeric("action_transition_time", access::STATE),
        e::numeric("action_step_size", access::STATE),
        e::numeric("action_rate", access::STATE),
    ],

    from_zigbee: [fz::battery(), fz::command_move_to_color(), fz::command_move_to_color_temp(), fz::command_move_hue(), fz::command_step(), fz::command_recall(), fz::command_on(), fz::command_off(), fz::command_toggle(), fz::command_stop(), fz::command_move(), fz::command_color_loop_set(), fz::command_enhanced_move_to_hue_and_saturation()],
});
