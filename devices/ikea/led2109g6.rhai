// IKEA LED2109G6 — TRADFRI bulb E26/E27, color/white spectrum, globe, opal, 800/806/810 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED2109G6").

device(#{
    zigbee_model: ["TRADFRI bulb E26 CWS globe 800lm", "TRADFRI bulb E26 CWS globe 806lm", "TRADFRI bulb E26 CWS globe 810lm", "TRADFRI bulb E27 CWS globe 806lm"],
    model: "LED2109G6",
    vendor: "IKEA",
    description: "TRADFRI bulb E26/E27, color/white spectrum, globe, opal, 800/806/810 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ range: [250, 454] }, color: #{ modes: ["xy", "hs"] }, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
