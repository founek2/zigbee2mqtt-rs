// IKEA LED2004G8 — TRADFRI bulb E26/E27, white spectrum, globe, clear, 800/806/810 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED2004G8").

device(#{
    zigbee_model: ["TRADFRIbulbE26WSglobeclear800lm", "TRADFRIbulbE27WSglobeclear806lm", "TRADFRIbulbE26WSglobeclear806lm", "TRADFRIbulbE26WSglobeclear810lm"],
    model: "LED2004G8",
    vendor: "IKEA",
    description: "TRADFRI bulb E26/E27, white spectrum, globe, clear, 800/806/810 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ range: [250, 454] }, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
