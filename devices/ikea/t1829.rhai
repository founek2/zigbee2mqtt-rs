// IKEA T1829 — GUNNARP light panel, 40x40 cm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "T1829").

device(#{
    zigbee_model: ["GUNNARP panel 40*40"],
    model: "T1829",
    vendor: "IKEA",
    description: "GUNNARP light panel, 40x40 cm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ range: [250, 454] }, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
