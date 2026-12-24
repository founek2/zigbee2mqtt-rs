// Sunricher ZG2858A — Zigbee handheld remote RGBCCT 3 channels
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts).
import "local";

device(#{
    zigbee_model: ["ZG2858A"],
    model: "ZG2858A",
    vendor: "Sunricher",
    description: "Zigbee handheld remote RGBCCT 3 channels",

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3]] }),
        battery(#{ voltage: true, voltage_reporting: true }),
        identify(#{ is_sleepy: true }),
        commands_on_off(#{ commands: ["on", "off"] }),
        commands_level_ctrl(#{ commands: ["brightness_step_up", "brightness_step_down", "brightness_move_up", "brightness_move_down", "brightness_stop", "brightness_move_to_level"] }),
        commands_color_ctrl(#{ commands: ["color_temperature_move", "move_to_hue_and_saturation"] }),
        commands_scenes(#{ commands: ["recall", "store"] }),
        local::zg2858a(),
    ],
});
