// IKEA LED1836G9 — TRADFRI bulb E26/E27, warm white, globe, opal, 806 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED1836G9").

device(#{
    zigbee_model: ["TRADFRI bulb E27 WW 806lm", "TRADFRI bulb E26 WW 806lm"],
    model: "LED1836G9",
    vendor: "IKEA",
    description: "TRADFRI bulb E26/E27, warm white, globe, opal, 806 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ turns_off_at_brightness1: true, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
