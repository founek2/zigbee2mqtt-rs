// IKEA ICPSHC24-30-IL44-1 — SILVERGLANS LED driver, 30 w, IP44
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "ICPSHC24-30-IL44-1").

device(#{
    zigbee_model: ["SILVERGLANS IP44 LED driver"],
    model: "ICPSHC24-30-IL44-1",
    vendor: "IKEA",
    description: "SILVERGLANS LED driver, 30 w, IP44",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ turns_off_at_brightness1: true, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
