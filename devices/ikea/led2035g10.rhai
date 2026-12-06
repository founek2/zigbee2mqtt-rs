// IKEA LED2035G10 — TRADFRI bulb B22, white spectrum, globe, opal, 1055 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED2035G10").

device(#{
    zigbee_model: ["TRADFRIbulbB22WSglobeopal1055lm"],
    model: "LED2035G10",
    vendor: "IKEA",
    description: "TRADFRI bulb B22, white spectrum, globe, opal, 1055 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ range: [250, 454] }, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
