// Gledopto GL-SD-003P — Zigbee DIN Rail triac AC dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-SD-003P").

device(#{
    zigbee_model: ["GL-SD-003P"],
    model: "GL-SD-003P",
    vendor: "Gledopto",
    description: "Zigbee DIN Rail triac AC dimmer",
    disable_default_response: true,

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
