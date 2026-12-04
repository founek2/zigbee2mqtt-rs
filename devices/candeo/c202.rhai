// Candeo C202 — Smart rotary dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/candeo.ts, "C202").

device(#{
    zigbee_model: ["C202"],
    fingerprint: [
        #{ model_id: "Candeo Zigbee Dimmer", sw_build_id: "1.04", date_code: "20230828" },
        #{ model_id: "Candeo Zigbee Dimmer", sw_build_id: "1.20", date_code: "20240813" },
    ],
    model: "C202",
    vendor: "Candeo",
    description: "Smart rotary dimmer",

    extend: [
        light(#{ configure_reporting: true, level_reporting_config: #{ min: 1, max: 3600, change: 1 }, level_config: #{ features: ["on_level", "current_level_startup"] }, power_on_behavior: true }),
    ],
});
