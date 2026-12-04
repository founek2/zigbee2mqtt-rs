// Candeo C-ZB-RD1 — Zigbee rotary dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/candeo.ts, "C-ZB-RD1").

device(#{
    fingerprint: [
        #{ model_id: "C-ZB-RD1", manufacturer_name: "Candeo" },
    ],
    model: "C-ZB-RD1",
    vendor: "Candeo",
    description: "Zigbee rotary dimmer",

    extend: [
        light(#{ level_config: #{ features: ["on_level", "current_level_startup", "on_transition_time", "off_transition_time"] }, configure_reporting: true, level_reporting_config: #{ min: 1, max: 3600, change: 1 }, power_on_behavior: true, effect: false }),
        electricity_meter(#{ power: #{ min: 5, max: 300, change: 10 }, voltage: #{ min: 5, max: 600, change: 500 }, current: #{ min: 5, max: 900, change: 10 }, energy: #{ min: 5, max: 1800, change: 50 } }),
    ],
});
