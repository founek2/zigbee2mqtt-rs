// IKEA LED1923R5 — TRADFRI bulb GU10, color/white spectrum, 380 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED1923R5").

device(#{
    zigbee_model: ["TRADFRI bulb GU10 CWS 380lm"],
    model: "LED1923R5",
    vendor: "IKEA",
    description: "TRADFRI bulb GU10, color/white spectrum, 380 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ via_color: true, range: [153, 500] }, color: true, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
