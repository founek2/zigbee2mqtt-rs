// Gledopto GL-C-310P — Zigbee relay switch
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-C-310P").

device(#{
    zigbee_model: ["GL-C-310P"],
    model: "GL-C-310P",
    vendor: "Gledopto",
    description: "Zigbee relay switch",

    extend: [
        on_off(),
    ],
});
