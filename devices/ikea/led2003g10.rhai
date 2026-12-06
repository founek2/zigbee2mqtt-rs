// IKEA LED2003G10 — TRADFRI bulb E26/27, white spectrum, globe, opal, 1055/1100/1160 lm
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "LED2003G10").

device(#{
    zigbee_model: ["TRADFRIbulbE27WSglobeopal1055lm", "TRADFRIbulbE26WSglobeopal1100lm", "TRADFRIbulbE26WSglobeopal1160lm", "TRADFRIbulbE26WSglobeopal1055lm"],
    model: "LED2003G10",
    vendor: "IKEA",
    description: "TRADFRI bulb E26/27, white spectrum, globe, opal, 1055/1100/1160 lm",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ color_temp: #{ range: [250, 454] }, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
