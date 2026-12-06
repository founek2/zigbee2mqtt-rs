// IKEA 90504044 — NYMANE pendant lamp
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "90504044").

device(#{
    zigbee_model: ["NYMANE PENDANT"],
    model: "90504044",
    vendor: "IKEA",
    description: "NYMANE pendant lamp",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ range: [250, 454] }, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
