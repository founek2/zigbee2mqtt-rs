// Candeo C-ZB-LC20-CCT — Smart LED controller (CCT mode)
// Port of the zigbee-herdsman-converters definition (src/devices/candeo.ts, "C-ZB-LC20-CCT").

device(#{
    fingerprint: [
        #{ model_id: "C-ZB-LC20-CCT", manufacturer_name: "Candeo" },
        #{ model_id: "C-ZB-LC20v2-CCT", manufacturer_name: "Candeo" },
    ],
    model: "C-ZB-LC20-CCT",
    vendor: "Candeo",
    description: "Smart LED controller (CCT mode)",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [158, 500] }, configure_reporting: true, level_reporting_config: #{ min: 1, max: 3600, change: 1 }, level_config: #{ features: ["current_level_startup"] }, power_on_behavior: true, effect: false }),
        identify(),
    ],
});
