// IKEA E1744 — SYMFONISK sound remote, gen 1
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "E1744").

device(#{
    zigbee_model: ["SYMFONISK Sound Controller"],
    model: "E1744",
    vendor: "IKEA",
    description: "SYMFONISK sound remote, gen 1",
    ota: true,

    extend: [
        identify(#{ is_sleepy: true }),
        commands_on_off(#{ commands: ["toggle"] }),
        commands_level_ctrl(#{ commands: ["brightness_move_up", "brightness_move_down", "brightness_stop", "brightness_step_up", "brightness_step_down"] }),
        ikea::battery(),
    ],
});
