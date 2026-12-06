// IKEA LED1732G11 — TRADFRI bulb E26/E27, white spectrum, globe, opal, 1000 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED1732G11").

device(#{
    zigbee_model: ["TRADFRI bulb E27 WS opal 1000lm", "TRADFRI bulb E26 WS opal 1000lm"],
    model: "LED1732G11",
    vendor: "IKEA",
    description: "TRADFRI bulb E26/E27, white spectrum, globe, opal, 1000 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ range: [250, 454] }, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
