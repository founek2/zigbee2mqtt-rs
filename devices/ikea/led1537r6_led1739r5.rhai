// IKEA LED1537R6/LED1739R5 — TRADFRI bulb GU10, white spectrum, 400 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED1537R6/LED1739R5").

device(#{
    zigbee_model: ["TRADFRI bulb GU10 WS 400lm"],
    model: "LED1537R6/LED1739R5",
    vendor: "IKEA",
    description: "TRADFRI bulb GU10, white spectrum, 400 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ range: [250, 454] }, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
