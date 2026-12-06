// IKEA LED1624G9 — TRADFRI bulb E12/E14/E17/E26/E27, color/white spectrum, globe, opal, 600 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED1624G9").

device(#{
    zigbee_model: ["TRADFRI bulb E27 CWS opal 600lm", "TRADFRI bulb E26 CWS opal 600lm", "TRADFRI bulb E14 CWS opal 600lm", "TRADFRI bulb E12 CWS opal 600lm", "TRADFRI bulb E27 C/WS opal 600", "TRADFRI bulb E17 CWS opal 600lm"],
    model: "LED1624G9",
    vendor: "IKEA",
    description: "TRADFRI bulb E12/E14/E17/E26/E27, color/white spectrum, globe, opal, 600 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ via_color: true, range: [153, 500] }, color: true, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
