// IKEA LED1925G6 — TRADFRI bulb E12/E14/E17, color/white spectrum, globe, opal, 440/450/470 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED1925G6").

device(#{
    zigbee_model: ["TRADFRI bulb E14 CWS 470lm", "TRADFRI bulb E12 CWS 450lm", "TRADFRI bulb E17 CWS 440lm"],
    model: "LED1925G6",
    vendor: "IKEA",
    description: "TRADFRI bulb E12/E14/E17, color/white spectrum, globe, opal, 440/450/470 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ range: [250, 454] }, color: true, turns_off_at_brightness1: true, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
