// IKEA LED1736G9 — TRADFRI bulb E26/E27, white spectrum, globe, clear, 806 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED1736G9").

device(#{
    zigbee_model: ["TRADFRI bulb E27 WS clear 806lm", "TRADFRI bulb E26 WS clear 806lm"],
    model: "LED1736G9",
    vendor: "IKEA",
    description: "TRADFRI bulb E26/E27, white spectrum, globe, clear, 806 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ range: [250, 454] }, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
