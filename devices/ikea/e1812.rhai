// IKEA E1812 — TRADFRI shortcut button
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "E1812").

device(#{
    zigbee_model: ["TRADFRI SHORTCUT Button"],
    model: "E1812",
    vendor: "IKEA",
    description: "TRADFRI shortcut button",
    disable_action_group: true,
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        identify(#{ is_sleepy: true }),
        commands_on_off(#{ commands: ["on", "off"] }),
        commands_level_ctrl(#{ commands: ["brightness_move_up", "brightness_stop"] }),
        ikea::battery(),
    ],
});
