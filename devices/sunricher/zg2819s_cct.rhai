// Sunricher ZG2819S-CCT — Zigbee handheld remote CCT 4 channels
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "ZG2819S-CCT").

device(#{
    zigbee_model: ["ZG2819S-CCT"],
    model: "ZG2819S-CCT",
    vendor: "Sunricher",
    description: "Zigbee handheld remote CCT 4 channels",

    extend: [
        device_endpoints(#{ endpoints: [["ep1", 1], ["ep2", 2], ["ep3", 3], ["ep4", 4]] }),
        battery(#{ voltage: true, voltage_reporting: true }),
        identify(#{ is_sleepy: true }),
        commands_on_off(#{ commands: ["on", "off"] }),
        commands_level_ctrl(#{ commands: ["brightness_step_up", "brightness_step_down", "brightness_move_up", "brightness_move_down", "brightness_stop"] }),
        commands_color_ctrl(#{ commands: ["hue_move", "hue_stop", "color_move", "color_temperature_move", "color_loop_set", "enhanced_move_to_hue_and_saturation"] }),
        commands_scenes(#{ commands: ["recall", "store"], bind: false }),
    ],
});
