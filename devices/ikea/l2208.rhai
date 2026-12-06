// IKEA L2208 — JETSTROM ceiling light panel, white spectrum, 100x40 cm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "L2208").

device(#{
    zigbee_model: ["JETSTROM 40100", "JETSTROM 40100 NA"],
    model: "L2208",
    vendor: "IKEA",
    description: "JETSTROM ceiling light panel, white spectrum, 100x40 cm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ range: [250, 454] }, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
