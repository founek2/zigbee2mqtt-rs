// IKEA T2037 — STOFTMOLN ceiling/wall lamp, warm white, 37 cm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "T2037").

device(#{
    zigbee_model: ["STOFTMOLN ceiling/wall lamp WW37"],
    model: "T2037",
    vendor: "IKEA",
    description: "STOFTMOLN ceiling/wall lamp, warm white, 37 cm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
