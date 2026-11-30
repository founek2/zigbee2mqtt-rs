// Candeo C201 — Smart dimmer module
// Port of the zigbee-herdsman-converters definition (src/devices/candeo.ts, "C201").

device(#{
    zigbee_model: ["C201"],
    model: "C201",
    vendor: "Candeo",
    description: "Smart dimmer module",

    extend: [
        light(#{ configure_reporting: true, level_config: #{ features: ["on_level", "current_level_startup"] }, power_on_behavior: true }),
    ],
});
