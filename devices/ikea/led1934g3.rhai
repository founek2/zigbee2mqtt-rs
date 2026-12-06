// IKEA LED1934G3 — TRADFRI bulb E26/E27, warm white, globe, clear, 250 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED1934G3").

device(#{
    zigbee_model: ["TRADFRIbulbE27WWclear250lm", "TRADFRIbulbE26WWclear250lm"],
    model: "LED1934G3",
    vendor: "IKEA",
    description: "TRADFRI bulb E26/E27, warm white, globe, clear, 250 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ turns_off_at_brightness1: true, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
