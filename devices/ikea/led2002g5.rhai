// IKEA LED2002G5 — TRADFRI bulb E14/E12/E17, white spectrum, globe, clear, 440/470 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED2002G5").

device(#{
    zigbee_model: ["TRADFRIbulbE14WSglobeopal470lm", "TRADFRIbulbE12WSglobeopal470lm", "TRADFRI bulb E17 WS globe 440lm", "TRADFRIbulbE17WSglobeopal470lm"],
    model: "LED2002G5",
    vendor: "IKEA",
    description: "TRADFRI bulb E14/E12/E17, white spectrum, globe, clear, 440/470 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ range: [250, 454] }, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
