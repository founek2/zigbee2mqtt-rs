// Candeo C-ZB-LC20-RGBW — Smart LED controller (RGBW mode)
// Port of the zigbee-herdsman-converters definition (src/devices/candeo.ts, "C-ZB-LC20-RGBW").

device(#{
    fingerprint: [
        #{ model_id: "C-ZB-LC20-RGBW", manufacturer_name: "Candeo" },
        #{ model_id: "C-ZB-LC20v2-RGBW", manufacturer_name: "Candeo" },
    ],
    model: "C-ZB-LC20-RGBW",
    vendor: "Candeo",
    description: "Smart LED controller (RGBW mode)",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [158, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, configure_reporting: true, level_reporting_config: #{ min: 1, max: 3600, change: 1 }, level_config: #{ features: ["current_level_startup"] }, power_on_behavior: true, effect: false }),
        identify(),
    ],
});
