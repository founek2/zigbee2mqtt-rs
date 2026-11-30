// Namron 4512704 — Zigbee switch 400W
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "4512704").

device(#{
    zigbee_model: ["4512704"],
    model: "4512704",
    vendor: "Namron",
    description: "Zigbee switch 400W",
    ota: true,

    extend: [
        on_off(),
    ],
});
