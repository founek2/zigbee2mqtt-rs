// IKEA LED1936G5 — TRADFRI bulb E26/E27, white spectrum, globe, opal, 440/450/470 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED1936G5").

device(#{
    zigbee_model: ["TRADFRIbulbG125E27WSopal470lm", "TRADFRIbulbG125E26WSopal450lm", "TRADFRIbulbG125E26WSopal470lm", "TRADFRIbulbG125E26WSopal440lm"],
    model: "LED1936G5",
    vendor: "IKEA",
    description: "TRADFRI bulb E26/E27, white spectrum, globe, opal, 440/450/470 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ range: [250, 454] }, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
