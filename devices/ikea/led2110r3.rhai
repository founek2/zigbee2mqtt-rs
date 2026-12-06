// IKEA LED2110R3 — TRADFRI bulb GU10, color/white spectrum, 345 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED2110R3").

device(#{
    zigbee_model: ["TRADFRI bulb GU10 CWS 345lm"],
    model: "LED2110R3",
    vendor: "IKEA",
    description: "TRADFRI bulb GU10, color/white spectrum, 345 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ via_color: true, range: [250, 454] }, color: true, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
