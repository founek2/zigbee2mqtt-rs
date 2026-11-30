// Gledopto GL-SD-001 — Zigbee triac AC dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-SD-001").

device(#{
    zigbee_model: ["GL-SD-001"],
    model: "GL-SD-001",
    vendor: "Gledopto",
    description: "Zigbee triac AC dimmer",
    disable_default_response: true,

    extend: [
        gledopto_light(#{ power_on_behavior: false, configure_reporting: true }),
    ],
});
