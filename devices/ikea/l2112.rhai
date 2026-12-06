// IKEA L2112 — ORMANAS LED strip
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "L2112").

device(#{
    zigbee_model: ["ORMANAS LED Strip"],
    model: "L2112",
    vendor: "IKEA",
    description: "ORMANAS LED strip",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ range: [250, 454] }, color: true, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
