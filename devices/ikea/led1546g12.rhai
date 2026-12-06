// IKEA LED1546G12 — TRADFRI bulb E26/E27, white spectrum, globe, clear, 950 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED1546G12").

device(#{
    zigbee_model: ["TRADFRI bulb E27 WS clear 950lm", "TRADFRI bulb E26 WS clear 950lm", "TRADFRI bulb E27 WS�clear 950lm"],
    model: "LED1546G12",
    vendor: "IKEA",
    description: "TRADFRI bulb E26/E27, white spectrum, globe, clear, 950 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ range: [250, 454] }, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
