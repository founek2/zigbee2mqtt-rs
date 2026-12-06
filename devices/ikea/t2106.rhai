// IKEA T2106 — STOFTMOLN ceiling/wall lamp, warm white, 15 cm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "T2106").

device(#{
    zigbee_model: ["STOFTMOLN ceiling/wall lamp WW15"],
    model: "T2106",
    vendor: "IKEA",
    description: "STOFTMOLN ceiling/wall lamp, warm white, 15 cm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
