// Candeo C-ZB-LC20-Dim — Smart LED controller (dimmer mode)
// Port of the zigbee-herdsman-converters definition (src/devices/candeo.ts, "C-ZB-LC20-Dim").

device(#{
    fingerprint: [
        #{ model_id: "C-ZB-LC20-Dim", manufacturer_name: "Candeo" },
        #{ model_id: "C-ZB-LC20v2-Dim", manufacturer_name: "Candeo" },
    ],
    model: "C-ZB-LC20-Dim",
    vendor: "Candeo",
    description: "Smart LED controller (dimmer mode)",
    ota: true,

    extend: [
        light(#{ configure_reporting: true, level_reporting_config: #{ min: 1, max: 3600, change: 1 }, level_config: #{ features: ["current_level_startup"] }, power_on_behavior: true, effect: false }),
        identify(),
    ],
});
