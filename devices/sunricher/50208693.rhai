// Sunricher 50208693 — Zigbee wall remote control for RGBW, 1 zone with 2 scenes
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "50208693").

device(#{
    zigbee_model: ["ZGRC-KEY-009"],
    model: "50208693",
    vendor: "Sunricher",
    description: "Zigbee wall remote control for RGBW, 1 zone with 2 scenes",

    exposes: [
        e::battery(),
        e::action(["on", "off", "brightness_move_up", "brightness_move_down", "brightness_move_stop", "brightness_step_up", "brightness_step_down", "recall_1", "recall_2"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_move(), fz::command_stop(), fz::battery(), fz::command_recall(), fz::command_step(), fz::command_move_to_color(), fz::command_move_to_color_temp()],
});
