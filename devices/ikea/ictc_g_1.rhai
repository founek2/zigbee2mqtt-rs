// IKEA ICTC-G-1 — TRADFRI wireless dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "ICTC-G-1").

device(#{
    zigbee_model: ["TRADFRI wireless dimmer"],
    model: "ICTC-G-1",
    vendor: "IKEA",
    description: "TRADFRI wireless dimmer",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        identify(#{ is_sleepy: true }),
        commands_level_ctrl(#{ commands: ["brightness_move_up", "brightness_move_down", "brightness_stop", "brightness_move_to_level"] }),
        battery(#{ dont_divide_percentage: true }),
    ],
});
