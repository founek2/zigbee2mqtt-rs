// IKEA LED2102G3 — TRADFRI bulb E26/E27, warm white, globe, clear, 440/450/470 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED2102G3").

device(#{
    zigbee_model: ["TRADFRI bulb E27 WW G95 CL 470lm", "TRADFRI bulb E26 WW G95 CL 450lm", "TRADFRI bulb E26 WW G95 CL 440lm", "TRADFRI bulb E26 WW G95 CL 470lm"],
    model: "LED2102G3",
    vendor: "IKEA",
    description: "TRADFRI bulb E26/E27, warm white, globe, clear, 440/450/470 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
