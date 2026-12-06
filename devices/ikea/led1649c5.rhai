// IKEA LED1649C5 — TRADFRI bulb E12/E14/E17, white, candle, opal, 400 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED1649C5").

device(#{
    zigbee_model: ["TRADFRI bulb E14 W op/ch 400lm", "TRADFRI bulb E12 W op/ch 400lm", "TRADFRI bulb E17 W op/ch 400lm"],
    model: "LED1649C5",
    vendor: "IKEA",
    description: "TRADFRI bulb E12/E14/E17, white, candle, opal, 400 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
