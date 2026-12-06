// IKEA LED1937T5 — TRADFRI bulb E26/E27, white spectrum, T120 cylinder, opal, 440/450/470 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED1937T5").

device(#{
    zigbee_model: ["TRADFRI bulb E27 opal 470lm", "TRADFRI bulb E27 W opal 470lm", "TRADFRIbulbT120E27WSopal470lm", "TRADFRIbulbT120E26WSopal450lm", "TRADFRIbulbT120E26WSopal470lm", "TRADFRI bulb E26 WS opal 440lm", "TRADFRIbulbT120E26WSopal440lm"],
    model: "LED1937T5",
    vendor: "IKEA",
    description: "TRADFRI bulb E26/E27, white spectrum, T120 cylinder, opal, 440/450/470 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ range: [250, 454] }, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
