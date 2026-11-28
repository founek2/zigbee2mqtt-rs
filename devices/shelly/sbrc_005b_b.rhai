// Shelly SBRC-005B-B — BLU Remote Control ZB
// Port of the zigbee-herdsman-converters definition (src/devices/shelly.ts).
// `action_group` stays empty: messages do not carry the group a command was sent to.

device(#{
    fingerprint: [#{ model_id: "BLU Remote Control ZB", manufacturer_name: "Shelly" }],
    model: "SBRC-005B-B",
    vendor: "Shelly",
    description: "BLU Remote Control ZB",
    exposes: [
        e::action(["on", "off", "brightness_step_up", "brightness_step_down"]),
        e::numeric("action_group", access::STATE).with_description("Group ID associated with the action command."),
        e::numeric("action_step_size", access::STATE).with_description("Step size value used for brightness step actions."),
        e::numeric("action_transition_time", access::STATE).with_description("Transition time in seconds for the action."),
    ],
    extend: [
        battery(),
        commands_on_off(#{ commands: ["on", "off"] }),
        commands_level_ctrl(#{ commands: ["brightness_step_up", "brightness_step_down"] }),
        identify(),
    ],
});
