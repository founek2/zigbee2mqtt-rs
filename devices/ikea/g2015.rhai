// IKEA G2015 — PILSKOTT floor lamp, warm white
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "G2015").

device(#{
    zigbee_model: ["Floor lamp WW"],
    model: "G2015",
    vendor: "IKEA",
    description: "PILSKOTT floor lamp, warm white",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
