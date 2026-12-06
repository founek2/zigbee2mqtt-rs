// IKEA LED2009C3 — TRADFRI bulb E12, warm white, candle, clear, 250 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED2009C3").

device(#{
    zigbee_model: ["TRADFRIbulbE12WWcandleclear250lm"],
    model: "LED2009C3",
    vendor: "IKEA",
    description: "TRADFRI bulb E12, warm white, candle, clear, 250 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
