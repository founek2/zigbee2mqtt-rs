// IKEA E1841 — KNYCKLAN open/close water valve remote
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "E1841").

device(#{
    zigbee_model: ["KNYCKLAN Open/Close remote"],
    model: "E1841",
    vendor: "IKEA",
    description: "KNYCKLAN open/close water valve remote",
    disable_action_group: true,
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea::configure_remote(),
        identify(#{ is_sleepy: true }),
        commands_on_off(#{ commands: ["on", "off"] }),
        ikea::battery(),
    ],
});
