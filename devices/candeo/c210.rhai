// Candeo C210 — Zigbee dimming smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/candeo.ts, "C210").

device(#{
    fingerprint: [
        #{ model_id: "Dimmer-Switch-ZB3.0", manufacturer_id: 4098 },
        #{ model_id: "C210", manufacturer_name: "Candeo" },
        #{ model_id: "Dimmer-Switch-ZB3.0", manufacturer_name: "Smart Dim" },
    ],
    model: "C210",
    vendor: "Candeo",
    description: "Zigbee dimming smart plug",

    extend: [
        light(#{ configure_reporting: true, level_config: #{ features: ["current_level_startup"] }, power_on_behavior: true }),
    ],
});
