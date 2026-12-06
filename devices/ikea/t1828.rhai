// IKEA T1828 — GUNNARP light panel, round
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "T1828").

device(#{
    zigbee_model: ["GUNNARP panel round"],
    model: "T1828",
    vendor: "IKEA",
    description: "GUNNARP light panel, round",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ range: [250, 454] }, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
