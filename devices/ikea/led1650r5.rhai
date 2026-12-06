// IKEA LED1650R5 — TRADFRI bulb GU10, white, 400 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED1650R5").

device(#{
    zigbee_model: ["TRADFRI bulb GU10 W 400lm"],
    model: "LED1650R5",
    vendor: "IKEA",
    description: "TRADFRI bulb GU10, white, 400 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
