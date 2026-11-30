// Trust ZYCT-202 — Remote control
// Port of the zigbee-herdsman-converters definition (src/devices/trust.ts, "ZYCT-202").

device(#{
    zigbee_model: ["\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000", "ZLL-NonColorController"],
    model: "ZYCT-202",
    vendor: "Trust",
    description: "Remote control",

    exposes: [
        e::action(["on", "off", "stop", "brightness_stop", "brightness_move_up", "brightness_move_down"]),
        e::numeric("action_group", access::STATE).with_description("Group where the action was triggered on"),
    ],

    from_zigbee: [fz::command_on(), fz::command_off_with_effect(), fz::command_stop(), fz::command_move()],
});
