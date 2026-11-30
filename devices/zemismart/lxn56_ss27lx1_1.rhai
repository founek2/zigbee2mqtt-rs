// Zemismart LXN56-SS27LX1.1 — Smart light switch - 2 gang with neutral wire
// Port of the zigbee-herdsman-converters definition (src/devices/zemismart.ts, "LXN56-SS27LX1.1").

device(#{
    zigbee_model: ["LXN56-SS27LX1.1"],
    model: "LXN56-SS27LX1.1",
    vendor: "Zemismart",
    description: "Smart light switch - 2 gang with neutral wire",

    extend: [
        on_off(),
    ],
});
