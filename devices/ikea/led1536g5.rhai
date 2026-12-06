// IKEA LED1536G5 — TRADFRI bulb E12/E14, white spectrum, globe, opal, 400 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED1536G5").

device(#{
    zigbee_model: ["TRADFRI bulb E14 WS opal 400lm", "TRADFRI bulb E12 WS opal 400lm"],
    model: "LED1536G5",
    vendor: "IKEA",
    description: "TRADFRI bulb E12/E14, white spectrum, globe, opal, 400 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ range: [250, 454] }, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
