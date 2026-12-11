// IKEA E2489 — BILRESA remote control with buttons (Matter)
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "E2489").

import "local";

device(#{
    zigbee_model: ["09B9"],
    model: "E2489",
    vendor: "IKEA",
    description: "BILRESA remote control with buttons (Matter)",

    extend: [
        local::gen_scenes_cluster(),
        battery(#{ voltage: true }),
        identify(#{ is_sleepy: true }),
        commands_on_off(#{ commands: ["on", "off"] }),
        commands_level_ctrl(#{ commands: ["brightness_move_up", "brightness_move_down", "brightness_stop"] }),
        local::bilresa_double(),
    ],
});
