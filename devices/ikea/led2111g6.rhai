// IKEA LED2111G6 — TRADFRI bulb E12/E14/E17, color/white spectrum, globe, opal, 800/806/810 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED2111G6").

device(#{
    zigbee_model: ["TRADFRI bulb E14 CWS globe 806lm", "TRADFRI bulb E12 CWS globe 800lm", "TRADFRI bulb E17 CWS globe 810lm"],
    model: "LED2111G6",
    vendor: "IKEA",
    description: "TRADFRI bulb E12/E14/E17, color/white spectrum, globe, opal, 800/806/810 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ range: [250, 454] }, color: #{ modes: ["xy", "hs"] }, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
