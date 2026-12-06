// IKEA T2035 — STOFTMOLN ceiling/wall lamp, warm white, 24 cm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "T2035").

device(#{
    zigbee_model: ["STOFTMOLN ceiling/wall lamp WW24"],
    model: "T2035",
    vendor: "IKEA",
    description: "STOFTMOLN ceiling/wall lamp, warm white, 24 cm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
