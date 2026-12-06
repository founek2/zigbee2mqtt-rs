// IKEA T2030 — PILSKOTT pendant lamp, warm white
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "T2030").

device(#{
    zigbee_model: ["Pendant lamp WW"],
    model: "T2030",
    vendor: "IKEA",
    description: "PILSKOTT pendant lamp, warm white",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ turns_off_at_brightness1: true, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
