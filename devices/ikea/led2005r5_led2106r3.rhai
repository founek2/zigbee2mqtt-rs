// IKEA LED2005R5/LED2106R3 — TRADFRI bulb GU10, white spectrum, 345/380 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED2005R5/LED2106R3").

device(#{
    zigbee_model: ["TRADFRI_bulb_GU10_WS_345lm", "TRADFRIbulbGU10WS345lm", "TRADFRI bulb GU10 WS 345lm", "TRADFRIbulbGU10WS380lm", "TRADFRI bulb GU10 WS 380lm"],
    model: "LED2005R5/LED2106R3",
    vendor: "IKEA",
    description: "TRADFRI bulb GU10, white spectrum, 345/380 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ range: [250, 454] }, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
