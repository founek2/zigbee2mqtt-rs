// IKEA L2205 — JETSTROM wall light panel, color/white spectrum, 30x30 cm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "L2205").

device(#{
    zigbee_model: ["JETSTROM 3030 wall", "JETSTROM 3030 NA wall"],
    model: "L2205",
    vendor: "IKEA",
    description: "JETSTROM wall light panel, color/white spectrum, 30x30 cm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ range: [250, 454] }, color: true, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
