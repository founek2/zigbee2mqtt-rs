// Candeo C-ZB-LC20-RGBCCT — Smart LED controller (RGBCCT mode)
// Port of the zigbee-herdsman-converters definition (src/devices/candeo.ts, "C-ZB-LC20-RGBCCT").

device(#{
    fingerprint: [
        #{ model_id: "C-ZB-LC20-RGBCCT", manufacturer_name: "Candeo" },
        #{ model_id: "C-ZB-LC20v2-RGBCCT", manufacturer_name: "Candeo" },
    ],
    model: "C-ZB-LC20-RGBCCT",
    vendor: "Candeo",
    description: "Smart LED controller (RGBCCT mode)",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [158, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, configure_reporting: true, level_reporting_config: #{ min: 1, max: 3600, change: 1 }, level_config: #{ features: ["current_level_startup"] }, power_on_behavior: true, effect: false }),
        identify(),
    ],
});
