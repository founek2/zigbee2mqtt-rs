// IKEA LED2103G5 — TRADFRI bulb E26/E27, warm white, globe, 806/810 lumen
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED2103G5").

device(#{
    zigbee_model: ["TRADFRI bulb E26 WW globe 800lm", "TRADFRI bulb E26 WW globe 806lm", "TRADFRI bulb E26 WW globe 810lm", "TRADFRI bulb E27 WW globe 806lm"],
    model: "LED2103G5",
    vendor: "IKEA",
    description: "TRADFRI bulb E26/E27, warm white, globe, 806/810 lumen",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
