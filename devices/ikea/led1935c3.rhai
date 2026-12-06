// IKEA LED1935C3 — TRADFRI bulb E12/E14/E17, warm white, candle, clear, 250 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED1935C3").

device(#{
    zigbee_model: ["TRADFRIbulbE14WWclear250lm", "TRADFRIbulbE12WWclear250lm", "TRADFRIbulbE17WWclear250lm"],
    model: "LED1935C3",
    vendor: "IKEA",
    description: "TRADFRI bulb E12/E14/E17, warm white, candle, clear, 250 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
