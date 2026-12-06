// IKEA LED1622G12 — TRADFRI bulb E26, white, globe, opal, 1000 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED1622G12").

device(#{
    zigbee_model: ["TRADFRI bulb E26 opal 1000lm", "TRADFRI bulb E26 W opal 1000lm"],
    model: "LED1622G12",
    vendor: "IKEA",
    description: "TRADFRI bulb E26, white, globe, opal, 1000 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
