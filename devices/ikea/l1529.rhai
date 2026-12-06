// IKEA L1529 — FLOALT light panel, white spectrum, 60x60 cm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "L1529").

device(#{
    zigbee_model: ["FLOALT panel WS 60x60"],
    model: "L1529",
    vendor: "IKEA",
    description: "FLOALT light panel, white spectrum, 60x60 cm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ range: [250, 454] }, turns_off_at_brightness1: true, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
