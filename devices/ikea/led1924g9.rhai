// IKEA LED1924G9 — TRADFRI bulb E26/E27, color/white spectrum, globe, opal, 800/806/810 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED1924G9").

device(#{
    zigbee_model: ["TRADFRI bulb E26 CWS 800lm", "TRADFRI bulb E27 CWS 806lm", "TRADFRI bulb E26 CWS 806lm", "TRADFRI bulb E26 CWS 810lm"],
    model: "LED1924G9",
    vendor: "IKEA",
    description: "TRADFRI bulb E26/E27, color/white spectrum, globe, opal, 800/806/810 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ range: [250, 454] }, color: true, turns_off_at_brightness1: true, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
