// IKEA E1743 — TRADFRI on/off switch
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "E1743").

device(#{
    zigbee_model: ["TRADFRI on/off switch"],
    model: "E1743",
    vendor: "IKEA",
    description: "TRADFRI on/off switch",
    disable_action_group: true,
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea::configure_remote(),
        identify(#{ is_sleepy: true }),
        commands_on_off(#{ commands: ["on", "off"] }),
        commands_level_ctrl(#{ commands: ["brightness_move_up", "brightness_move_down", "brightness_stop"] }),
        ikea::battery(),
    ],
});
