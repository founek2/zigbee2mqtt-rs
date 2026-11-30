// Namron 4512706 — Remote control
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "4512706").

device(#{
    zigbee_model: ["4512706"],
    model: "4512706",
    vendor: "Namron",
    description: "Remote control",
    endpoints: #{ l1: 1, l2: 2, l3: 3, l4: 4 },
    multi_endpoint: true,

    exposes: [
        e::battery(),
        e::action(["on", "off", "brightness_step_up", "brightness_step_down", "color_temperature_step_up", "color_temperature_step_down", "recall_*", "color_temperature_move", "move_to_hue_l1", "move_to_hue_l2", "move_to_hue_l3", "move_to_hue_l4"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_step(), fz::command_step_color_temperature(), fz::command_recall(), fz::command_move_to_color_temp(), fz::battery(), fz::command_move_to_hue()],
});
