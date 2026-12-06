// IKEA LED1835C6 — TRADFRI bulb E12/E14/E17, white spectrum, candle, opal, 450/470/440 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED1835C6").

device(#{
    zigbee_model: ["TRADFRI bulb E14 WS 470lm", "TRADFRI bulb E12 WS 450lm", "TRADFRI bulb E17 WS 440lm", "TRADFRI bulb E17 WS candle 440lm"],
    model: "LED1835C6",
    vendor: "IKEA",
    description: "TRADFRI bulb E12/E14/E17, white spectrum, candle, opal, 450/470/440 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ range: [250, 454] }, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
