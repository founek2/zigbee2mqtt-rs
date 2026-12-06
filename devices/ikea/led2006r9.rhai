// IKEA LED2006R9 — TRADFRI bulb E26, white spectrum, PAR38 downlight, clear, 900 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED2006R9").

device(#{
    zigbee_model: ["TRADFRIbulbPAR38WS900lm"],
    model: "LED2006R9",
    vendor: "IKEA",
    description: "TRADFRI bulb E26, white spectrum, PAR38 downlight, clear, 900 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ range: [250, 454] }, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
