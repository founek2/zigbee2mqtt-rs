// IKEA LED2104R3 — TRADFRI bulb GU10, warm white, 345/380 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED2104R3").

device(#{
    zigbee_model: ["\u001aTRADFRI bulb GU10 WW 345lm", "TRADFRI bulb GU10 WW 345lm", "\\u001TRADFRI bulb GU10 WW 345lm", "\u001aTRADFRI bulb GU10 WW 345lm8", "TRADFRI bulb GU10 WW 380lm"],
    model: "LED2104R3",
    vendor: "IKEA",
    description: "TRADFRI bulb GU10, warm white, 345/380 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
