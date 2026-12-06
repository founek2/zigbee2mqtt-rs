// IKEA LED1733G7 — TRADFRI bulb E14, white spectrum, globe, opal, 600 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED1733G7").

device(#{
    zigbee_model: ["TRADFRI bulb E14 WS opal 600lm"],
    model: "LED1733G7",
    vendor: "IKEA",
    description: "TRADFRI bulb E14, white spectrum, globe, opal, 600 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ range: [250, 454] }, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
