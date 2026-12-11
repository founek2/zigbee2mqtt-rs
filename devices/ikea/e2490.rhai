// IKEA E2490 — BILRESA remote control with scroll wheel (Matter)
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "E2490").

import "local";

device(#{
    zigbee_model: ["09BA"],
    model: "E2490",
    vendor: "IKEA",
    description: "BILRESA remote control with scroll wheel (Matter)",

    extend: [
        local::gen_scenes_cluster(),
        battery(#{ voltage: true }),
        identify(#{ is_sleepy: true }),
        commands_on_off(#{ commands: ["on", "off"] }),
        commands_level_ctrl(#{ commands: ["brightness_move_to_level"] }),
        local::bilresa_double(),
    ],
});
