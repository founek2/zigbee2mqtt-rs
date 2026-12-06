// IKEA LED1949C5 — TRADFRI bulb E12/E14/E17, white spectrum, candle, opal, 450/470/440 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED1949C5").

device(#{
    zigbee_model: ["TRADFRIbulbE14WScandleopal470lm", "TRADFRIbulbE12WScandleopal450lm", "TRADFRIbulbE17WScandleopal440lm"],
    model: "LED1949C5",
    vendor: "IKEA",
    description: "TRADFRI bulb E12/E14/E17, white spectrum, candle, opal, 450/470/440 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ range: [250, 454] }, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
