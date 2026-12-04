// Sunricher SR-ZG2868EK7-DIM —  ZigBee handheld diming remote, 4 scenes
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG2868EK7-DIM").

device(#{
    zigbee_model: ["ZGRC-KEY-044"],
    model: "SR-ZG2868EK7-DIM",
    vendor: "Sunricher",
    description: " ZigBee handheld diming remote, 4 scenes",

    extend: [
        battery(),
        commands_on_off(#{ commands: ["on", "off"] }),
        commands_level_ctrl(#{ commands: ["brightness_step_up", "brightness_step_down", "brightness_move_up", "brightness_move_down", "brightness_stop"] }),
        commands_scenes(#{ commands: ["recall", "store"] }),
    ],
});
