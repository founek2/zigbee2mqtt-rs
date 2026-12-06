// IKEA LED2101G4 — TRADFRI bulb E12/E14, white spectrum, globe, opal, 450/470 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED2101G4").

device(#{
    zigbee_model: ["TRADFRI bulb E14 WS globe 470lm", "TRADFRI bulb E12 WS globe 450lm"],
    model: "LED2101G4",
    vendor: "IKEA",
    description: "TRADFRI bulb E12/E14, white spectrum, globe, opal, 450/470 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ range: [250, 454] }, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
