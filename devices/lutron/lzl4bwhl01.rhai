// Lutron LZL4BWHL01 — Connected bulb remote control
// Port of the zigbee-herdsman-converters definition (src/devices/lutron.ts, "LZL4BWHL01").

import "local";

device(#{
    zigbee_model: ["LZL4BWHL01 Remote"],
    model: "LZL4BWHL01",
    vendor: "Lutron",
    description: "Connected bulb remote control",

    exposes: [
        e::action(["brightness_step_down", "brightness_step_up", "brightness_stop", "brightness_move_to_level"]),
    ],

    from_zigbee: [fz::command_step(), fz::command_step(), local::fz_custom_command_move_to_level(), fz::command_stop()],
});
