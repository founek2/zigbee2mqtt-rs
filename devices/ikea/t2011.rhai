// IKEA T2011 — OSVALLA panel round
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "T2011").

device(#{
    zigbee_model: ["TRADFRI Light Engine"],
    model: "T2011",
    vendor: "IKEA",
    description: "OSVALLA panel round",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ range: [250, 454] }, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
