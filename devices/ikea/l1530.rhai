// IKEA L1530 — JORMLIEN door light panel, white spectrum, 40x80 cm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "L1530").

device(#{
    zigbee_model: ["JORMLIEN door WS 40x80"],
    model: "L1530",
    vendor: "IKEA",
    description: "JORMLIEN door light panel, white spectrum, 40x80 cm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ range: [250, 454] }, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
