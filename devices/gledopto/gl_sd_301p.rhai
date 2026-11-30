// Gledopto GL-SD-301P — Zigbee triac AC dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-SD-301P").

device(#{
    zigbee_model: ["GL-SD-301P"],
    model: "GL-SD-301P",
    vendor: "Gledopto",
    description: "Zigbee triac AC dimmer",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
