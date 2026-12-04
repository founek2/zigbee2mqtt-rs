// Sunricher SR-ZG9001K8-CCT — CCT wireless wall switch with 2 scene buttons
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG9001K8-CCT").

device(#{
    zigbee_model: ["ZGRC-KEY-008"],
    model: "SR-ZG9001K8-CCT",
    vendor: "Sunricher",
    description: "CCT wireless wall switch with 2 scene buttons",

    extend: [
        battery(),
        commands_on_off(),
        commands_level_ctrl(#{ commands: ["brightness_step_up", "brightness_step_down"] }),
        commands_color_ctrl(#{ commands: ["color_temperature_step_up", "color_temperature_step_down"] }),
        commands_scenes(#{ commands: ["recall", "store"] }),
    ],
});
