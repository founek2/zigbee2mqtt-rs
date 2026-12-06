// IKEA L2207 — JETSTROM ceiling light panel, white spectrum, 60x60 cm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "L2207").

device(#{
    zigbee_model: ["JETSTROM 6060", "JETSTROM 6060 JP", "JETSTROM 6060 NA"],
    model: "L2207",
    vendor: "IKEA",
    description: "JETSTROM ceiling light panel, white spectrum, 60x60 cm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ range: [250, 454] }, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
