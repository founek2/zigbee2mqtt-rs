// IKEA LED2201G8 — TRADFRI bulb E26/27, white spectrum, globe, opal, 1055/1100/1160 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED2201G8").

device(#{
    zigbee_model: ["TRADFRI bulb E27 WS globe 1055lm", "TRADFRI bulb E26 WS globe 1055lm", "TRADFRI bulb E26 WS globe 1100lm", "TRADFRI bulb E26 WS globe 1160lm"],
    model: "LED2201G8",
    vendor: "IKEA",
    description: "TRADFRI bulb E26/27, white spectrum, globe, opal, 1055/1100/1160 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ range: [250, 454] }, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
