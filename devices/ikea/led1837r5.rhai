// IKEA LED1837R5 — TRADFRI bulb GU10, warm white, 400 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED1837R5").

device(#{
    zigbee_model: ["TRADFRI bulb GU10 WW 400lm"],
    model: "LED1837R5",
    vendor: "IKEA",
    description: "TRADFRI bulb GU10, warm white, 400 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
