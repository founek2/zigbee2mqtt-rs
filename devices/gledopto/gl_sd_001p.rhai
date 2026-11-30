// Gledopto GL-SD-001P — Triac-dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-SD-001P").

device(#{
    zigbee_model: ["GL-SD-001P"],
    model: "GL-SD-001P",
    vendor: "Gledopto",
    description: "Triac-dimmer",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
