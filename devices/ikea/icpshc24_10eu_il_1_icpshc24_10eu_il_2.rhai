// IKEA ICPSHC24-10EU-IL-1/ICPSHC24-10EU-IL-2 — TRADFRI LED driver, 10 w
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "ICPSHC24-10EU-IL-1/ICPSHC24-10EU-IL-2").

device(#{
    zigbee_model: ["TRADFRI transformer 10W", "TRADFRI Driver 10W"],
    model: "ICPSHC24-10EU-IL-1/ICPSHC24-10EU-IL-2",
    vendor: "IKEA",
    description: "TRADFRI LED driver, 10 w",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea_light(#{ turns_off_at_brightness1: true, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
