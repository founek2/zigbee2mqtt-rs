// IKEA L1531 — SURTE door light panel, white spectrum, 38x64 cm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "L1531").

device(#{
    zigbee_model: ["SURTE door WS 38x64"],
    model: "L1531",
    vendor: "IKEA",
    description: "SURTE door light panel, white spectrum, 38x64 cm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ range: [250, 454] }, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
