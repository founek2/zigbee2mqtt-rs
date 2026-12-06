// IKEA LED1545G12 — TRADFRI bulb E26/E27, white spectrum, globe, opal, 980 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED1545G12").

device(#{
    zigbee_model: ["TRADFRI bulb E27 WS opal 980lm", "TRADFRI bulb E26 WS opal 980lm", "TRADFRI bulb E27 WS�opal 980lm"],
    model: "LED1545G12",
    vendor: "IKEA",
    description: "TRADFRI bulb E26/E27, white spectrum, globe, opal, 980 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ range: [250, 454] }, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
