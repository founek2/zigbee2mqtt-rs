// IKEA LED2008G3 — TRADFRI bulb E26, warm white, globe, clear, 250 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED2008G3").

device(#{
    zigbee_model: ["TRADFRIbulbE26WWglobeclear250lm"],
    model: "LED2008G3",
    vendor: "IKEA",
    description: "TRADFRI bulb E26, warm white, globe, clear, 250 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
